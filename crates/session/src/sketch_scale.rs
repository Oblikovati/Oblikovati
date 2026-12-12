// SPDX-License-Identifier: GPL-2.0-only
//! 2D Sketch Scale preview and commit with optional constraint removal and dimension relaxation.
use crate::{CommandError, DocumentSession, SketchTransformPreview, TransactionObserver};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    history::{DocumentSnapshot, RecipeReservations},
    quantity::Dimension,
    sketch::{
        PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId, SketchError, SketchPoint2D,
        SketchSelectionTransform,
    },
};
use oblikovati_solve::nonlinear::{SolveOptions, SolveTermination};
use std::collections::BTreeSet;

const ZERO_COLLAPSE_FACTOR: f64 = 1e-4; // tol:geom non-zero collapse scale factor to keep degenerate geometry finite

/// Policy options applied when previewing or committing a 2D Sketch Scale.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SketchScaleOptions {
    pub remove_constraints: Vec<SketchConstraintId>,
    pub detach_shared_points: bool,
    pub relax_dimensions: bool,
    pub relax_non_equation_only: bool,
}

impl<O: TransactionObserver> DocumentSession<O> {
    /// Preview a 2D Sketch Scale with the same recompute as commit, without changing history.
    /// Example: `session.preview_sketch_scale(sketch, &[circle], [0.0, 0.0], 2.0, &SketchScaleOptions::default())?`.
    pub fn preview_sketch_scale(
        &self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
        base: [f64; 2],
        factor: f64,
        scale_options: &SketchScaleOptions,
    ) -> Result<SketchTransformPreview, CommandError<SketchError>> {
        let solve_options = self.sketch_options;
        self.preview_projected(
            |snapshot, reservations| {
                let req = ScaleRequest {
                    base,
                    factor,
                    options: scale_options,
                    solve_options,
                };
                apply_sketch_scale(snapshot, sketch, entities, req, Some(reservations))
            },
            |snapshot, _| sketch_transform_preview(snapshot, sketch, entities),
        )
    }

    /// Commit a 2D Sketch Scale in one atomic history step.
    /// Example: `session.scale_sketch_entities(sketch, &[circle], [0.0, 0.0], 2.0, &SketchScaleOptions::default())?`.
    pub fn scale_sketch_entities(
        &mut self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
        base: [f64; 2],
        factor: f64,
        scale_options: &SketchScaleOptions,
    ) -> Result<Vec<SketchEntityId>, CommandError<SketchError>> {
        let solve_options = self.sketch_options;
        self.run("Scale sketch entities", |snapshot, reservations| {
            let req = ScaleRequest {
                base,
                factor,
                options: scale_options,
                solve_options,
            };
            apply_sketch_scale(snapshot, sketch, entities, req, Some(reservations))
        })
    }
}

#[derive(Clone, Copy)]
struct ScaleRequest<'a> {
    base: [f64; 2],
    factor: f64,
    options: &'a SketchScaleOptions,
    solve_options: SolveOptions,
}

fn apply_sketch_scale(
    snapshot: &mut DocumentSnapshot,
    sketch: DocumentSketchId,
    entities: &[SketchEntityId],
    req: ScaleRequest<'_>,
    reservations: Option<&mut RecipeReservations<'_>>,
) -> Result<Vec<SketchEntityId>, SketchError> {
    validate_scale_factor(req.factor)?;
    let geometry = prepare_scale_geometry(snapshot, sketch, entities, req.options, reservations)?;
    if req.factor == 0.0 {
        return apply_zero_scale(snapshot, sketch, geometry, entities, req);
    }
    apply_scale_with_factor(snapshot, sketch, geometry, entities, req)
}

fn validate_scale_factor(factor: f64) -> Result<(), SketchError> {
    if !factor.is_finite() || factor < 0.0 {
        return Err(SketchError::Definition(format!(
            "scale factor {factor:?}: expected a finite non-negative scale factor"
        )));
    }
    Ok(())
}

fn prepare_scale_geometry(
    snapshot: &DocumentSnapshot,
    sketch: DocumentSketchId,
    entities: &[SketchEntityId],
    scale_options: &SketchScaleOptions,
    reservations: Option<&mut RecipeReservations<'_>>,
) -> Result<Sketch2D, SketchError> {
    let mut geometry = snapshot.sketches.get(sketch)?.geometry().clone();
    for id in &scale_options.remove_constraints {
        if geometry.constraints().iter().any(|c| c.id == *id) {
            let _ = geometry.remove_geometric_constraint(*id);
        }
    }
    if scale_options.detach_shared_points
        && let Some(ids) = reservations
    {
        geometry.detach_shared_points(entities, &mut || ids.allocate_sketch_entity())?;
    }
    Ok(geometry)
}

fn apply_scale_with_factor(
    snapshot: &mut DocumentSnapshot,
    sketch: DocumentSketchId,
    mut geometry: Sketch2D,
    entities: &[SketchEntityId],
    req: ScaleRequest<'_>,
) -> Result<Vec<SketchEntityId>, SketchError> {
    let driving_params = driving_length_parameters(&geometry, entities);
    if req.options.relax_dimensions {
        relax_length_parameters(
            snapshot,
            &driving_params,
            req.factor,
            req.options.relax_non_equation_only,
        )?;
    }
    let transform = SketchSelectionTransform::Scale {
        base: req.base,
        factor: req.factor,
    };
    let selected = geometry.transform_entities(entities, transform)?;
    let solved = solve_scaled_geometry(
        snapshot,
        sketch,
        &geometry,
        &selected,
        transform,
        req.solve_options,
        !driving_params.is_empty(),
    )?;
    snapshot.sketches.replace_geometry(sketch, solved)?;
    Ok(selected)
}

fn apply_zero_scale(
    snapshot: &mut DocumentSnapshot,
    sketch: DocumentSketchId,
    mut geometry: Sketch2D,
    entities: &[SketchEntityId],
    req: ScaleRequest<'_>,
) -> Result<Vec<SketchEntityId>, SketchError> {
    let closed_conics: Vec<SketchEntityId> = entities
        .iter()
        .copied()
        .filter(|id| geometry.circle(*id).is_ok() || geometry.ellipse(*id).is_ok())
        .collect();
    let remaining: Vec<SketchEntityId> = entities
        .iter()
        .copied()
        .filter(|id| !closed_conics.contains(id))
        .collect();
    if !closed_conics.is_empty() {
        geometry.delete_entities(&closed_conics)?;
    }
    if remaining.is_empty() {
        snapshot.sketches.replace_geometry(sketch, geometry)?;
        return Ok(Vec::new());
    }
    let collapsed = ScaleRequest {
        factor: ZERO_COLLAPSE_FACTOR,
        ..req
    };
    apply_scale_with_factor(snapshot, sketch, geometry, &remaining, collapsed)
}

fn solve_scaled_geometry(
    snapshot: &DocumentSnapshot,
    sketch: DocumentSketchId,
    geometry: &Sketch2D,
    selected: &[SketchEntityId],
    transform: SketchSelectionTransform,
    solve_options: SolveOptions,
    allow_unpinned_fallback: bool,
) -> Result<Sketch2D, SketchError> {
    let projected = snapshot.resolve_sketch_projected_points(sketch)?;
    let pinned = pinned_anchors(&projected, geometry, selected, transform, "scale transform")?;
    if let Ok(solved) =
        geometry.solve_with_grounded_points(&snapshot.parameters, &pinned, solve_options, || false)
        && solved.numerical().termination == SolveTermination::Converged
    {
        return Ok(solved.into_candidate());
    }
    if allow_unpinned_fallback {
        let solved = geometry.solve_with_grounded_points(
            &snapshot.parameters,
            &projected,
            solve_options,
            || false,
        )?;
        if solved.numerical().termination == SolveTermination::Converged {
            return Ok(solved.into_candidate());
        }
    }
    Err(SketchError::Definition(format!(
        "scale transform {transform:?} selection {selected:?}: expected a converged scale under the current constraints"
    )))
}

pub(crate) fn pinned_anchors(
    projected: &[SketchPoint2D],
    geometry: &Sketch2D,
    selected: &[SketchEntityId],
    transform: SketchSelectionTransform,
    kind: &str,
) -> Result<Vec<SketchPoint2D>, SketchError> {
    let mut anchors = projected.to_vec();
    for id in selected {
        merge_pinned_anchor(&mut anchors, *geometry.point(*id)?, transform, kind)?;
    }
    Ok(anchors)
}

fn merge_pinned_anchor(
    anchors: &mut Vec<SketchPoint2D>,
    target: SketchPoint2D,
    transform: SketchSelectionTransform,
    kind: &str,
) -> Result<(), SketchError> {
    let Some(reference) = anchors.iter().find(|anchor| anchor.id == target.id) else {
        anchors.push(target);
        return Ok(());
    };
    if reference.position != target.position {
        return Err(SketchError::Definition(format!(
            "{kind} {transform:?} point {:?}: expected its projected position {:?}, received {:?}",
            target.id, reference.position, target.position
        )));
    }
    Ok(())
}

fn driving_length_parameters(geometry: &Sketch2D, entities: &[SketchEntityId]) -> Vec<u64> {
    let entity_set: BTreeSet<SketchEntityId> = entities.iter().copied().collect();
    let mut points = BTreeSet::new();
    let index = geometry.read_index();
    for &entity in entities {
        if geometry.point(entity).is_ok() {
            points.insert(entity);
        }
        if let Ok(entry) = index.entity(entity) {
            points.extend(entry.points());
        }
    }
    let mut params = Vec::new();
    for constraint in geometry.constraints() {
        if geometry
            .dimension_is_reference(constraint.id)
            .unwrap_or(false)
        {
            continue;
        }
        let param = match &constraint.relation {
            PlanarConstraint::Distance {
                points: [a, b],
                parameter,
                ..
            } if points.contains(a) && points.contains(b) => Some(*parameter),
            PlanarConstraint::Radius { curve, parameter }
            | PlanarConstraint::Diameter { curve, parameter }
                if entity_set.contains(curve) =>
            {
                Some(*parameter)
            }
            PlanarConstraint::EllipseRadius { ellipse, parameter }
            | PlanarConstraint::EllipseMinorRadius { ellipse, parameter }
                if entity_set.contains(ellipse) =>
            {
                Some(*parameter)
            }
            PlanarConstraint::ArcLength { arc, parameter } if entity_set.contains(arc) => {
                Some(*parameter)
            }
            PlanarConstraint::OffsetSplineDistance {
                offset, parameter, ..
            } if entity_set.contains(offset) => Some(*parameter),
            PlanarConstraint::TangentDistance {
                line,
                curve,
                parameter,
                ..
            } if entity_set.contains(line) || entity_set.contains(curve) => Some(*parameter),
            _ => None,
        };
        if let Some(id) = param
            && !params.contains(&id)
        {
            params.push(id);
        }
    }
    params
}

fn relax_length_parameters(
    snapshot: &mut DocumentSnapshot,
    params: &[u64],
    factor: f64,
    non_equation_only: bool,
) -> Result<(), SketchError> {
    let units = snapshot.parameters.units().clone();
    let unit_suffix = units.preferred_name(Dimension::Length);
    let mut updates = Vec::new();
    for &id in params {
        let Some(param) = snapshot.parameters.get(id) else {
            continue;
        };
        if non_equation_only && snapshot.parameters.drivers(id).is_ok_and(|d| !d.is_empty()) {
            continue;
        }
        let Some(value) = param.current_value() else {
            continue;
        };
        if value.dimension != Dimension::Length {
            continue;
        }
        let scaled = units.to_preferred(value) * factor;
        if scaled.is_finite() && scaled > 0.0 {
            updates.push((id, format!("{scaled:.6} {unit_suffix}")));
        }
    }
    apply_relaxed_parameters(snapshot, updates)
}

pub(crate) fn sketch_transform_preview(
    snapshot: &DocumentSnapshot,
    sketch: DocumentSketchId,
    entities: &[SketchEntityId],
) -> Result<SketchTransformPreview, SketchError> {
    Ok(SketchTransformPreview {
        geometry: snapshot.sketches.get(sketch)?.geometry().clone(),
        members: entities.to_vec(),
    })
}

pub(crate) fn apply_relaxed_parameters(
    snapshot: &mut DocumentSnapshot,
    updates: Vec<(u64, String)>,
) -> Result<(), SketchError> {
    for (id, expression) in updates {
        snapshot
            .parameters
            .set_expression(id, &expression)
            .map_err(|cause| SketchError::Definition(format!("relax parameter {id}: {cause}")))?;
    }
    Ok(())
}
