// SPDX-License-Identifier: GPL-2.0-only
//! Analytic candidates for a sketch context menu.
use super::*;

/// What a right press landed on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::owner) struct SketchContextTarget {
    pub(in crate::owner) token: u64,
    pub(in crate::owner) pixel: [i32; 2],
    pub(in crate::owner) point: Option<SketchEntityId>,
    pub(in crate::owner) curve: Option<SketchEntityId>,
    pub(in crate::owner) block: Option<SketchEntityId>,
    pub(in crate::owner) text: Option<SketchEntityId>,
    pub(in crate::owner) glyph: Option<oblikovati_model::sketch::SketchConstraintId>,
    pub(in crate::owner) glyph_candidates: Vec<oblikovati_gui::GuiConstraintCandidate>,
    pub(in crate::owner) generation: u64,
    pub(in crate::owner) document: u64,
    pub(in crate::owner) sketch: oblikovati_model::document_sketch::DocumentSketchId,
    pub(in crate::owner) dimension_candidates: Vec<oblikovati_model::sketch::SketchConstraintId>,
    pub(in crate::owner) candidates: Vec<oblikovati_gui::GuiSketchCandidate>,
    pub(in crate::owner) constraint_candidates: Vec<oblikovati_model::sketch::SketchConstraintId>,
    pub(in crate::owner) selection_kind: Option<oblikovati_gui::GuiSketchSelectionContext>,
    pub(in crate::owner) close_loop: bool,
    pub(in crate::owner) spline_point: Option<(SketchEntityId, usize)>,
    pub(in crate::owner) spline_handle_selected: bool,
    pub(in crate::owner) cv_polygon: Option<(SketchEntityId, usize)>,
}
/// A right press acts on a point within this reach, in pixels.
const CONTEXT_POINT_REACH: f64 = 6.;

pub(in crate::owner) fn context_target(
    geometry: &Sketch2D,
    edit: crate::HeadSketchEdit,
    generation: u64,
    pixel: [i32; 2],
    window: &dyn HeadWindow,
) -> Result<SketchContextTarget, String> {
    let dimensions = dimension_hits(geometry, edit.plane, pixel, window)?;
    let points = context_points(geometry, edit.plane, pixel, window)?;
    let curves =
        super::sketch_picking::curve_context_candidates(geometry, edit.plane, pixel, window)?;
    let curve = points
        .is_empty()
        .then(|| curves.first().map(|(hit, _)| hit.entity))
        .flatten();
    let close_loop = curve.is_some_and(|id| is_open_curve(geometry, id));
    let point = points.first().map(|(_, id)| *id);
    let spline_point = point.and_then(|id| {
        super::super::sketch_tools_gui::sketch_spline::fit_point_owner(geometry, id)
    });
    let selection_kind = if point.is_some() {
        Some(oblikovati_gui::GuiSketchSelectionContext::Point)
    } else if curve.is_some_and(|id| geometry.equation_curve(id).is_ok()) {
        Some(oblikovati_gui::GuiSketchSelectionContext::EquationCurve)
    } else if curve.is_some_and(|id| geometry.spline(id).is_ok()) {
        Some(oblikovati_gui::GuiSketchSelectionContext::SplineCurve)
    } else if !dimensions.is_empty() {
        Some(oblikovati_gui::GuiSketchSelectionContext::Dimension)
    } else {
        None
    };
    Ok(SketchContextTarget {
        token: 0,
        pixel,
        point,
        curve,
        block: None,
        text: None,
        glyph: None,
        glyph_candidates: Vec::new(),
        generation,
        document: edit.document,
        sketch: edit.sketch,
        dimension_candidates: dimensions.into_iter().map(|(_, id)| id).collect(),
        candidates: context_items(&points, &curves),
        constraint_candidates: point_constraint_candidates(geometry, &points),
        selection_kind,
        close_loop,
        spline_point,
        spline_handle_selected: false,
        cv_polygon: None,
    })
}

pub(in crate::owner) fn apply_selection_context(
    target: &mut SketchContextTarget,
    geometry: &Sketch2D,
    picks: &[oblikovati_session::selection::SketchPick],
) {
    use oblikovati_gui::GuiSketchSelectionContext;
    use oblikovati_session::selection::SketchPickTarget;
    if target.glyph.is_some()
        || target.block.is_some()
        || target.text.is_some()
        || target.spline_point.is_some()
    {
        return;
    }
    if target.point.is_some() {
        target.selection_kind = Some(GuiSketchSelectionContext::Point);
        return;
    }
    if let Some(id) = target.curve {
        target.selection_kind = Some(if geometry.equation_curve(id).is_ok() {
            GuiSketchSelectionContext::EquationCurve
        } else if geometry.spline(id).is_ok() {
            GuiSketchSelectionContext::SplineCurve
        } else {
            GuiSketchSelectionContext::Curve
        });
        return;
    }
    let empty_hit = target.dimension_candidates.is_empty();
    if !empty_hit {
        return;
    }
    let [pick] = picks else { return };
    match pick.target() {
        SketchPickTarget::Entity(id) if geometry.point(id).is_ok() => {
            target.point = Some(id);
            target.spline_point =
                super::super::sketch_tools_gui::sketch_spline::fit_point_owner(geometry, id);
            target.selection_kind = Some(GuiSketchSelectionContext::Point);
        }
        SketchPickTarget::Entity(id) => {
            target.curve = Some(id);
            target.close_loop = is_open_curve(geometry, id);
            target.selection_kind = Some(if geometry.equation_curve(id).is_ok() {
                GuiSketchSelectionContext::EquationCurve
            } else if geometry.spline(id).is_ok() {
                GuiSketchSelectionContext::SplineCurve
            } else {
                GuiSketchSelectionContext::Curve
            });
        }
        SketchPickTarget::SplineHandle { parent, fit_index } => {
            target.spline_point = Some((parent, fit_index));
            target.spline_handle_selected = true;
            target.selection_kind = Some(GuiSketchSelectionContext::SplineHandle);
        }
        SketchPickTarget::SplineControlPolygon {
            parent,
            segment_index,
        } => {
            target.cv_polygon = Some((parent, segment_index));
            target.selection_kind = Some(GuiSketchSelectionContext::SplineControlPolygon);
        }
        SketchPickTarget::Dimension(_) => {
            target.selection_kind = Some(GuiSketchSelectionContext::Dimension);
        }
        SketchPickTarget::GeometricConstraint(id) => {
            target.glyph = Some(id);
        }
        _ => {}
    }
}

pub(in crate::owner) fn dimension_hits(
    geometry: &Sketch2D,
    plane: SketchPlane,
    pixel: [i32; 2],
    window: &dyn HeadWindow,
) -> Result<Vec<(f64, oblikovati_model::sketch::SketchConstraintId)>, String> {
    let mut hits = Vec::new();
    for (constraint, _) in geometry.dimensional_constraints() {
        let Ok(Some(text_at)) = geometry.dimension_text_point(constraint.id) else {
            continue;
        };
        let Ok(text_px) = window.sketch_pixel(plane, text_at) else {
            continue;
        };
        let mut best = super::sketch_picking::screen_distance(text_px, pixel);
        if let Some(shape) = super::super::dimension_annotations::dimension_line::distance_line(
            geometry,
            constraint.id,
            text_at,
        ) && let (Ok(a), Ok(b)) = (
            window.sketch_pixel(plane, shape.line[0]),
            window.sketch_pixel(plane, shape.line[1]),
        ) {
            best = best.min(segment_distance(pixel, a, b));
            if let Some([w0, w1]) = shape.witnesses {
                if let Ok(wa) = window.sketch_pixel(plane, w0) {
                    best = best.min(segment_distance(pixel, wa, a));
                }
                if let Ok(wb) = window.sketch_pixel(plane, w1) {
                    best = best.min(segment_distance(pixel, wb, b));
                }
            }
        }
        if best <= super::sketch_picking::SKETCH_PICK_REACH {
            hits.push((best, constraint.id));
        }
    }
    hits.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    Ok(hits)
}

fn is_open_curve(geometry: &Sketch2D, id: SketchEntityId) -> bool {
    geometry.arc(id).is_ok() || geometry.line(id).is_ok()
}

fn segment_distance(point: [i32; 2], from: [i32; 2], to: [i32; 2]) -> f64 {
    let [px, py] = [f64::from(point[0]), f64::from(point[1])];
    let [ax, ay] = [f64::from(from[0]), f64::from(from[1])];
    let [dx, dy] = [f64::from(to[0]) - ax, f64::from(to[1]) - ay];
    let len_sq = dx * dx + dy * dy;
    if len_sq == 0. {
        return (px - ax).hypot(py - ay);
    }
    let t = (((px - ax) * dx + (py - ay) * dy) / len_sq).clamp(0., 1.);
    (px - (ax + t * dx)).hypot(py - (ay + t * dy))
}

fn context_points(
    geometry: &Sketch2D,
    plane: SketchPlane,
    pixel: [i32; 2],
    window: &dyn HeadWindow,
) -> Result<Vec<(f64, SketchEntityId)>, String> {
    let points = geometry.points();
    if points.is_empty() {
        return Ok(Vec::new());
    }
    let projected = project_context_points(geometry, plane, window)?;
    let mut within = Vec::new();
    for (point, at) in points.iter().zip(projected) {
        let distance = super::sketch_picking::screen_distance(at, pixel);
        if distance <= CONTEXT_POINT_REACH {
            within.push((distance, point.id));
        }
    }
    within.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    Ok(within)
}

fn project_context_points(
    geometry: &Sketch2D,
    plane: SketchPlane,
    window: &dyn HeadWindow,
) -> Result<Vec<[i32; 2]>, String> {
    let positions: Vec<_> = geometry
        .points()
        .iter()
        .map(|point| point.position)
        .collect();
    let projected = window.sketch_pixels(plane, &positions)?;
    if projected.len() != positions.len() {
        return Err(format!(
            "projected {} context points: expected {} pixels",
            projected.len(),
            positions.len()
        ));
    }
    Ok(projected)
}

fn context_items(
    points: &[(f64, SketchEntityId)],
    curves: &[super::super::sketch_picking::ContextCurve],
) -> Vec<oblikovati_gui::GuiSketchCandidate> {
    let mut candidates: Vec<_> = points
        .iter()
        .map(|(_, id)| oblikovati_gui::GuiSketchCandidate {
            entity: *id,
            label: "Point".to_owned(),
        })
        .collect();
    candidates.extend(
        curves
            .iter()
            .map(|(hit, kind)| oblikovati_gui::GuiSketchCandidate {
                entity: hit.entity,
                label: context_kind_label(kind),
            }),
    );
    candidates
}

fn point_constraint_candidates(
    geometry: &Sketch2D,
    points: &[(f64, SketchEntityId)],
) -> Vec<oblikovati_model::sketch::SketchConstraintId> {
    use oblikovati_model::sketch::{LineRelation, PlanarConstraint};
    let mut out = Vec::new();
    for &(_, pt) in points {
        let mut incident_lines = Vec::new();
        for line in geometry.lines() {
            if line.endpoints.contains(&pt) {
                incident_lines.push(line.id);
            }
        }
        for constraint in geometry.constraints() {
            let matches = match constraint.relation {
                PlanarConstraint::EllipseAxisAlignment { ellipse, .. } => {
                    geometry.ellipse(ellipse).is_ok_and(|s| s.center() == pt)
                }
                PlanarConstraint::Coincident { points } => points.contains(&pt),
                PlanarConstraint::PointOnLine { point, .. } => point == pt,
                PlanarConstraint::Lines {
                    lines,
                    relation: LineRelation::Perpendicular,
                } => incident_lines.contains(&lines[0]) && incident_lines.contains(&lines[1]),
                _ => false,
            };
            if matches && !out.contains(&constraint.id) {
                out.push(constraint.id);
            }
        }
        if out.is_empty()
            && incident_lines.len() >= 2
            && let Some(c) = geometry.constraints().iter().find(|c| {
                matches!(
                    c.relation,
                    PlanarConstraint::LineHorizontal { line }
                        | PlanarConstraint::LineVertical { line }
                        if incident_lines.contains(&line)
                )
            })
        {
            out.push(c.id);
        }
    }
    out
}

fn context_kind_label(kind: &oblikovati_api::types::SketchEntityKind) -> String {
    let mut chars = kind.0.chars();
    let Some(first) = chars.next() else {
        return "Geometry".to_owned();
    };
    first.to_uppercase().chain(chars).collect()
}

#[cfg(test)]
#[path = "../tests/owner/sketch_context_batch.rs"]
mod batch_tests;
