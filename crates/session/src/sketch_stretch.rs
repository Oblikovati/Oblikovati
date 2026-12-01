// SPDX-License-Identifier: GPL-2.0-only
//! 2D Sketch Stretch preview and commit with optional constraint removal and dimension relaxation.
use crate::{CommandError, DocumentSession, SketchTransformPreview, TransactionObserver};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    history::{DocumentSnapshot, RecipeReservations},
    quantity::{Dimension, Quantity},
    sketch::{
        DistanceMeasure, PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId,
        SketchError, SketchPoint2D, SketchSelectionTransform,
    },
};
use oblikovati_solve::nonlinear::{SolveOptions, SolveTermination};
use std::collections::BTreeSet;

/// Policy options applied when previewing or committing a 2D Sketch Stretch.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SketchStretchOptions {
    pub remove_constraints: Vec<SketchConstraintId>,
    pub detach_shared_points: bool,
    pub relax_dimensions: bool,
    pub relax_non_equation_only: bool,
}

impl<O: TransactionObserver> DocumentSession<O> {
    /// Preview a 2D Sketch Stretch with the same recompute as commit, without changing history.
    /// Example: `session.preview_sketch_stretch(sketch, &[line], [0.5, 0.0], &SketchStretchOptions::default())?`.
    pub fn preview_sketch_stretch(
        &self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
        vector: [f64; 2],
        stretch_options: &SketchStretchOptions,
    ) -> Result<SketchTransformPreview, CommandError<SketchError>> {
        let solve_options = self.sketch_options;
        self.preview_projected(
            |snapshot, reservations| {
                apply_sketch_stretch(
                    snapshot,
                    sketch,
                    entities,
                    vector,
                    stretch_options,
                    solve_options,
                    Some(reservations),
                )
            },
            |snapshot, _| {
                Ok(SketchTransformPreview {
                    geometry: snapshot.sketches.get(sketch)?.geometry().clone(),
                    members: entities.to_vec(),
                })
            },
        )
    }

    /// Commit a 2D Sketch Stretch in one atomic history step.
    /// Example: `session.stretch_sketch_entities(sketch, &[line], [0.5, 0.0], &SketchStretchOptions::default())?`.
    pub fn stretch_sketch_entities(
        &mut self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
        vector: [f64; 2],
        stretch_options: &SketchStretchOptions,
    ) -> Result<Vec<SketchEntityId>, CommandError<SketchError>> {
        let solve_options = self.sketch_options;
        self.run("Stretch sketch entities", |snapshot, reservations| {
            apply_sketch_stretch(
                snapshot,
                sketch,
                entities,
                vector,
                stretch_options,
                solve_options,
                Some(reservations),
            )
        })
    }

    /// Commit a 2D Sketch Move with optional constraint removal and dimension relaxation in one atomic history step.
    /// Example: `session.move_sketch_entities_with_options(sketch, &[line], [0.5, 0.0], &SketchStretchOptions::default())?`.
    pub fn move_sketch_entities_with_options(
        &mut self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
        vector: [f64; 2],
        move_options: &SketchStretchOptions,
    ) -> Result<Vec<SketchEntityId>, CommandError<SketchError>> {
        let solve_options = self.sketch_options;
        self.run("Move sketch entities", |snapshot, reservations| {
            apply_sketch_stretch(
                snapshot,
                sketch,
                entities,
                vector,
                move_options,
                solve_options,
                Some(reservations),
            )
        })
    }
}

fn apply_sketch_stretch(
    snapshot: &mut DocumentSnapshot,
    sketch: DocumentSketchId,
    entities: &[SketchEntityId],
    vector: [f64; 2],
    stretch_options: &SketchStretchOptions,
    solve_options: SolveOptions,
    reservations: Option<&mut RecipeReservations<'_>>,
) -> Result<Vec<SketchEntityId>, SketchError> {
    if !vector[0].is_finite() || !vector[1].is_finite() {
        return Err(SketchError::Definition(format!(
            "stretch vector {vector:?}: expected a finite displacement"
        )));
    }
    let mut geometry = snapshot.sketches.get(sketch)?.geometry().clone();
    for id in &stretch_options.remove_constraints {
        if geometry.constraints().iter().any(|c| c.id == *id) {
            let _ = geometry.remove_geometric_constraint(*id);
        }
    }
    if stretch_options.detach_shared_points
        && let Some(ids) = reservations
    {
        geometry.detach_shared_points(entities, &mut || ids.allocate_sketch_entity())?;
    }
    let transform = SketchSelectionTransform::Move(vector);
    let selected = geometry.transform_entities(entities, transform)?;
    if stretch_options.relax_dimensions {
        relax_affected_dimensions(
            snapshot,
            &geometry,
            &selected,
            stretch_options.relax_non_equation_only,
        )?;
    }
    let solved = solve_stretched_geometry(
        snapshot,
        sketch,
        &geometry,
        &selected,
        transform,
        solve_options,
    )?;
    snapshot.sketches.replace_geometry(sketch, solved)?;
    Ok(selected)
}

fn solve_stretched_geometry(
    snapshot: &DocumentSnapshot,
    sketch: DocumentSketchId,
    geometry: &Sketch2D,
    selected: &[SketchEntityId],
    transform: SketchSelectionTransform,
    solve_options: SolveOptions,
) -> Result<Sketch2D, SketchError> {
    let projected = snapshot.resolve_sketch_projected_points(sketch)?;
    let pinned = pinned_anchors(&projected, geometry, selected, transform)?;
    let solved =
        geometry.solve_with_grounded_points(&snapshot.parameters, &pinned, solve_options, || false);
    if let Ok(solved) = solved
        && solved.numerical().termination == SolveTermination::Converged
    {
        return Ok(solved.into_candidate());
    }
    Err(SketchError::Definition(format!(
        "stretch transform {transform:?} selection {selected:?}: expected a converged stretch under the current constraints"
    )))
}

fn pinned_anchors(
    projected: &[SketchPoint2D],
    geometry: &Sketch2D,
    selected: &[SketchEntityId],
    transform: SketchSelectionTransform,
) -> Result<Vec<SketchPoint2D>, SketchError> {
    let mut anchors = projected.to_vec();
    for id in selected {
        let target = *geometry.point(*id)?;
        if let Some(reference) = anchors.iter().find(|anchor| anchor.id == *id) {
            if reference.position != target.position {
                return Err(SketchError::Definition(format!(
                    "stretch transform {transform:?} point {id:?}: expected projected position {:?}, received {:?}",
                    reference.position, target.position
                )));
            }
        } else {
            anchors.push(target);
        }
    }
    Ok(anchors)
}

fn relax_affected_dimensions(
    snapshot: &mut DocumentSnapshot,
    geometry: &Sketch2D,
    selected_points: &[SketchEntityId],
    non_equation_only: bool,
) -> Result<(), SketchError> {
    let selected: BTreeSet<SketchEntityId> = selected_points.iter().copied().collect();
    let units = snapshot.parameters.units().clone();
    let suffix = units.preferred_name(Dimension::Length);
    let mut updates: Vec<(u64, String)> = Vec::new();
    for constraint in geometry.constraints() {
        if geometry
            .dimension_is_reference(constraint.id)
            .unwrap_or(false)
        {
            continue;
        }
        let Some((param_id, working_length)) =
            affected_length_measurement(geometry, &constraint.relation, &selected)
        else {
            continue;
        };
        if non_equation_only
            && snapshot
                .parameters
                .drivers(param_id)
                .is_ok_and(|drivers| !drivers.is_empty())
        {
            continue;
        }
        if !working_length.is_finite() || working_length <= 0.0 {
            continue;
        }
        let display = units.to_preferred(Quantity {
            value: working_length,
            dimension: Dimension::Length,
        });
        let formatted = format!("{display:.6}");
        let trimmed = formatted.trim_end_matches('0').trim_end_matches('.');
        let expr = if suffix.is_empty() {
            trimmed.to_string()
        } else {
            format!("{trimmed} {suffix}")
        };
        if !updates.iter().any(|(id, _)| *id == param_id) {
            updates.push((param_id, expr));
        }
    }
    for (id, expression) in updates {
        snapshot
            .parameters
            .set_expression(id, &expression)
            .map_err(|cause| SketchError::Definition(format!("relax parameter {id}: {cause}")))?;
    }
    Ok(())
}

fn affected_length_measurement(
    geometry: &Sketch2D,
    relation: &PlanarConstraint,
    selected: &BTreeSet<SketchEntityId>,
) -> Option<(u64, f64)> {
    match relation {
        PlanarConstraint::Distance {
            points: [a, b],
            measure,
            parameter,
        } if selected.contains(a) ^ selected.contains(b) => {
            let pa = geometry.point(*a).ok()?.position;
            let pb = geometry.point(*b).ok()?.position;
            let length = match measure {
                DistanceMeasure::Aligned => (pb[0] - pa[0]).hypot(pb[1] - pa[1]),
                DistanceMeasure::Horizontal => (pb[0] - pa[0]).abs(),
                DistanceMeasure::Vertical => (pb[1] - pa[1]).abs(),
            };
            Some((*parameter, length))
        }
        PlanarConstraint::Offset {
            point,
            line,
            parameter,
            linear_diameter,
            ..
        } => {
            let seg = geometry.line(*line).ok()?;
            let line_moving =
                selected.contains(&seg.endpoints[0]) && selected.contains(&seg.endpoints[1]);
            let point_moving = selected.contains(point);
            if !(point_moving ^ line_moving) {
                return None;
            }
            let p = geometry.point(*point).ok()?.position;
            let a = geometry.point(seg.endpoints[0]).ok()?.position;
            let b = geometry.point(seg.endpoints[1]).ok()?.position;
            let dx = b[0] - a[0];
            let dy = b[1] - a[1];
            let len = dx.hypot(dy);
            if len <= 1e-12 {
                return None;
            }
            let dist = ((p[0] - a[0]) * dy - (p[1] - a[1]) * dx).abs() / len;
            Some((*parameter, if *linear_diameter { dist * 2.0 } else { dist }))
        }
        _ => None,
    }
}
