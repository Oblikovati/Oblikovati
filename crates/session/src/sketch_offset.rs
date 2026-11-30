// SPDX-License-Identifier: GPL-2.0-only
//! 2D Sketch Offset preview and atomic history commit.
use crate::{
    CommandError, DocumentSession, SketchTransformPreview, TransactionObserver,
    sketch_offset_math::{OffsetLineSegment, SketchOffsetPlan, plan_sketch_offset},
};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    history::{DocumentSnapshot, RecipeReservations},
    quantity::Dimension,
    sketch::{
        LineContactSide, LineRelation, PlanarConstraint, Sketch2D, SketchConstraintId,
        SketchEllipse2D, SketchEntityId, SketchError,
    },
};

/// Options controlling whether offset constraints and dimensions are created.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SketchOffsetOptions {
    pub constrain_offset: bool,
}

impl Default for SketchOffsetOptions {
    fn default() -> Self {
        Self {
            constrain_offset: true,
        }
    }
}

/// Entities and constraints created by committing one 2D Sketch Offset.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SketchOffsetOutcome {
    pub created_entities: Vec<SketchEntityId>,
    pub created_constraints: Vec<SketchConstraintId>,
    pub distance_cm: f64,
}

impl<O: TransactionObserver> DocumentSession<O> {
    /// Preview a 2D Sketch Offset without mutating document history.
    /// Returns `Ok(None)` when the requested offset is invalid or collapses geometry.
    pub fn preview_sketch_offset(
        &self,
        sketch: DocumentSketchId,
        curves: &[SketchEntityId],
        distance_cm: f64,
        side_point: [f64; 2],
    ) -> Result<Option<SketchTransformPreview>, CommandError<SketchError>> {
        let options = SketchOffsetOptions {
            constrain_offset: false,
        };
        self.preview_projected(
            |snapshot, reservations| {
                apply_sketch_offset(
                    snapshot,
                    sketch,
                    curves,
                    distance_cm,
                    side_point,
                    options,
                    reservations,
                )
            },
            |snapshot, outcome| {
                let Some(outcome) = outcome else {
                    return Ok(None);
                };
                Ok(Some(SketchTransformPreview {
                    geometry: snapshot.sketches.get(sketch)?.geometry().clone(),
                    members: outcome.created_entities,
                }))
            },
        )
    }

    /// Commit a 2D Sketch Offset in one atomic undoable transaction.
    /// Returns `Ok(None)` without mutating history when the offset is invalid or collapses.
    pub fn offset_sketch_curves(
        &mut self,
        sketch: DocumentSketchId,
        curves: &[SketchEntityId],
        distance_cm: f64,
        side_point: [f64; 2],
        options: SketchOffsetOptions,
    ) -> Result<Option<SketchOffsetOutcome>, CommandError<SketchError>> {
        if let Ok(placed) = self.snapshot().sketches.get(sketch)
            && plan_sketch_offset(placed.geometry(), curves, distance_cm, side_point).is_none()
        {
            return Ok(None);
        }
        self.run("Offset sketch geometry", |snapshot, reservations| {
            apply_sketch_offset(
                snapshot,
                sketch,
                curves,
                distance_cm,
                side_point,
                options,
                reservations,
            )
        })
    }
}

fn apply_sketch_offset(
    snapshot: &mut DocumentSnapshot,
    sketch: DocumentSketchId,
    curves: &[SketchEntityId],
    distance_cm: f64,
    side_point: [f64; 2],
    options: SketchOffsetOptions,
    ids: &mut RecipeReservations<'_>,
) -> Result<Option<SketchOffsetOutcome>, SketchError> {
    let mut geometry = snapshot.sketches.get(sketch)?.geometry().clone();
    let Some(plan) = plan_sketch_offset(&geometry, curves, distance_cm, side_point) else {
        return Ok(None);
    };
    let outcome = match plan {
        SketchOffsetPlan::Circle {
            source,
            center,
            radius,
            inward,
            distance,
        } => commit_circle_offset(
            snapshot,
            &mut geometry,
            sketch,
            source,
            center,
            radius,
            inward,
            distance,
            options,
            ids,
        )?,
        SketchOffsetPlan::Ellipse {
            source,
            center,
            major_axis,
            radii,
            distance,
            ..
        } => commit_ellipse_offset(
            &mut geometry,
            sketch,
            source,
            center,
            major_axis,
            radii,
            distance,
            options,
            ids,
        )?,
        SketchOffsetPlan::Lines {
            segments,
            closed,
            distance,
            ..
        } => commit_lines_offset(
            snapshot,
            &mut geometry,
            sketch,
            &segments,
            closed,
            distance,
            options,
            ids,
        )?,
    };
    snapshot.sketches.replace_geometry(sketch, geometry)?;
    Ok(Some(outcome))
}

#[allow(clippy::too_many_arguments)]
fn commit_circle_offset(
    snapshot: &mut DocumentSnapshot,
    geometry: &mut Sketch2D,
    sketch: DocumentSketchId,
    source: SketchEntityId,
    center: [f64; 2],
    radius: f64,
    inward: bool,
    distance: f64,
    options: SketchOffsetOptions,
    ids: &mut RecipeReservations<'_>,
) -> Result<SketchOffsetOutcome, SketchError> {
    let center_id = alloc_entity(ids)?;
    let circle_id = alloc_entity(ids)?;
    geometry.add_defining_point(center_id, center)?;
    geometry.add_circle(circle_id, center_id, radius)?;
    let mut created_constraints = Vec::new();
    if options.constrain_offset {
        let concentric = alloc_constraint(ids, sketch)?;
        geometry.add_constraint(
            concentric,
            PlanarConstraint::Concentric {
                curves: [source, circle_id],
            },
        )?;
        created_constraints.push(concentric);
        let src_r = geometry.circle(source)?.radius;
        let dim_id = add_circle_offset_dimension(
            snapshot, geometry, sketch, source, circle_id, inward, distance, center, src_r, radius,
            ids,
        )?;
        created_constraints.push(dim_id);
    }
    Ok(SketchOffsetOutcome {
        created_entities: vec![circle_id],
        created_constraints,
        distance_cm: distance,
    })
}

#[allow(clippy::too_many_arguments)]
fn add_circle_offset_dimension(
    snapshot: &mut DocumentSnapshot,
    geometry: &mut Sketch2D,
    sketch: DocumentSketchId,
    source: SketchEntityId,
    offset: SketchEntityId,
    inward: bool,
    distance: f64,
    center: [f64; 2],
    src_r: f64,
    off_r: f64,
    ids: &mut RecipeReservations<'_>,
) -> Result<SketchConstraintId, SketchError> {
    let (parameter, constraint) = insert_length_parameter(snapshot, sketch, distance, ids)?;
    geometry.add_constraint(
        constraint,
        PlanarConstraint::CircleOffset {
            source,
            offset,
            parameter,
            inward,
        },
    )?;
    let mid_r = 0.5 * (src_r + off_r);
    geometry.set_dimension_text_point(constraint, [center[0] + mid_r, center[1]])?;
    Ok(constraint)
}

#[allow(clippy::too_many_arguments)]
fn commit_ellipse_offset(
    geometry: &mut Sketch2D,
    _sketch: DocumentSketchId,
    source: SketchEntityId,
    center: [f64; 2],
    major_axis: [f64; 2],
    radii: [f64; 2],
    distance: f64,
    options: SketchOffsetOptions,
    ids: &mut RecipeReservations<'_>,
) -> Result<SketchOffsetOutcome, SketchError> {
    let center_id = if options.constrain_offset {
        geometry.ellipse(source)?.center()
    } else {
        let id = alloc_entity(ids)?;
        geometry.add_defining_point(id, center)?;
        id
    };
    let ellipse_id = alloc_entity(ids)?;
    let ellipse = SketchEllipse2D::new(ellipse_id, center_id, major_axis, radii)?;
    geometry.add_ellipse(ellipse)?;
    Ok(SketchOffsetOutcome {
        created_entities: vec![ellipse_id],
        created_constraints: Vec::new(),
        distance_cm: distance,
    })
}

#[allow(clippy::too_many_arguments)]
fn commit_lines_offset(
    snapshot: &mut DocumentSnapshot,
    geometry: &mut Sketch2D,
    sketch: DocumentSketchId,
    segments: &[OffsetLineSegment],
    closed: bool,
    distance: f64,
    options: SketchOffsetOptions,
    ids: &mut RecipeReservations<'_>,
) -> Result<SketchOffsetOutcome, SketchError> {
    let n = segments.len();
    let mut vertices = Vec::with_capacity(if closed { n } else { n + 1 });
    for seg in segments {
        let pid = alloc_entity(ids)?;
        geometry.add_defining_point(pid, seg.start)?;
        vertices.push(pid);
    }
    if !closed && let Some(last) = segments.last() {
        let pid = alloc_entity(ids)?;
        geometry.add_defining_point(pid, last.end)?;
        vertices.push(pid);
    }
    let mut created_entities = Vec::with_capacity(n);
    let mut created_constraints = Vec::new();
    for (i, seg) in segments.iter().enumerate() {
        let a = vertices[i];
        let b = if closed {
            vertices[(i + 1) % n]
        } else {
            vertices[i + 1]
        };
        let line_id = alloc_entity(ids)?;
        geometry.add_line(line_id, [a, b])?;
        created_entities.push(line_id);
        if options.constrain_offset {
            let parallel = alloc_constraint(ids, sketch)?;
            geometry.add_constraint(
                parallel,
                PlanarConstraint::Lines {
                    lines: [seg.source, line_id],
                    relation: LineRelation::Parallel,
                },
            )?;
            created_constraints.push(parallel);
        }
    }
    if options.constrain_offset
        && let Some(first) = segments.first()
    {
        let side = offset_contact_side(first.orig_start, first.orig_end, first.start);
        let (parameter, constraint) = insert_length_parameter(snapshot, sketch, distance, ids)?;
        geometry.add_constraint(
            constraint,
            PlanarConstraint::Offset {
                point: vertices[0],
                line: first.source,
                parameter,
                side,
                linear_diameter: false,
            },
        )?;
        let mid_src = midpoint(first.orig_start, first.orig_end);
        let mid_off = midpoint(first.start, first.end);
        geometry.set_dimension_text_point(constraint, midpoint(mid_src, mid_off))?;
        created_constraints.push(constraint);
    }
    Ok(SketchOffsetOutcome {
        created_entities,
        created_constraints,
        distance_cm: distance,
    })
}

fn offset_contact_side(a: [f64; 2], b: [f64; 2], point: [f64; 2]) -> LineContactSide {
    let cross = (b[0] - a[0]) * (point[1] - a[1]) - (b[1] - a[1]) * (point[0] - a[0]);
    if cross >= 0.0 {
        LineContactSide::Left
    } else {
        LineContactSide::Right
    }
}

fn midpoint(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])]
}

fn insert_length_parameter(
    snapshot: &mut DocumentSnapshot,
    sketch: DocumentSketchId,
    distance_cm: f64,
    ids: &mut RecipeReservations<'_>,
) -> Result<(u64, SketchConstraintId), SketchError> {
    let name = ids
        .allocate_dimension_name(sketch, &snapshot.parameters)
        .map_err(|cause| SketchError::Definition(cause.to_string()))?;
    let parameter = ids
        .allocate()
        .map_err(|cause| SketchError::Definition(cause.to_string()))?;
    let constraint = alloc_constraint(ids, sketch)?;
    let expr = format!("{:.6} mm", distance_cm * 10.0);
    snapshot
        .parameters
        .insert_scalar_expression(parameter, &name, &expr, Dimension::Length)
        .map_err(|cause| SketchError::Definition(cause.to_string()))?;
    Ok((parameter, constraint))
}

fn alloc_entity(ids: &mut RecipeReservations<'_>) -> Result<SketchEntityId, SketchError> {
    ids.allocate_sketch_entity()
        .map_err(|cause| SketchError::Definition(cause.to_string()))
}

fn alloc_constraint(
    ids: &mut RecipeReservations<'_>,
    sketch: DocumentSketchId,
) -> Result<SketchConstraintId, SketchError> {
    ids.allocate_sketch_constraint(sketch)
        .map_err(|cause| SketchError::Definition(cause.to_string()))
}
