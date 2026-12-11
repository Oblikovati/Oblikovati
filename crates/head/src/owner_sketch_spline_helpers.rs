// SPDX-License-Identifier: GPL-2.0-only
//! Pure spline context, handle geometry, and hit-testing helpers.
use crate::HeadWindow;
use oblikovati_gui::{GuiSplineContext, GuiSplineCurveContext, GuiSplinePointContext};
use oblikovati_martensite::planar_curve::sketch::natural_fit_tangent;
use oblikovati_model::sketch::{
    PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId, SketchPlane,
    SketchSplineHandleMode, SketchSplineKind,
};
use oblikovati_model::sketch_presentation::ViewportSketchPreview;
use oblikovati_session::selection::SketchPickTarget;

pub(in crate::owner) fn natural_handle_endpoint(
    geometry: &Sketch2D,
    parent: SketchEntityId,
    fit_index: usize,
) -> Result<[f64; 2], String> {
    let spline = geometry.spline(parent).map_err(|e| e.to_string())?;
    let positions: Vec<[f64; 2]> = spline
        .points()
        .iter()
        .map(|&id| geometry.point(id).map(|p| p.position))
        .collect::<Result<_, _>>()
        .map_err(|e| e.to_string())?;
    let fit = *positions
        .get(fit_index)
        .ok_or_else(|| format!("fit index {fit_index}: out of range"))?;
    let tangent = natural_fit_tangent(&positions, spline.closed(), fit_index, spline.kind())
        .unwrap_or([1.0, 0.0]);
    let len = tangent[0].hypot(tangent[1]).max(1e-9);
    let reach = (spline_span(&positions) * 0.2).max(0.25);
    Ok([
        fit[0] + tangent[0] / len * reach,
        fit[1] + tangent[1] / len * reach,
    ])
}

fn spline_span(points: &[[f64; 2]]) -> f64 {
    let (mut min_x, mut min_y) = (f64::INFINITY, f64::INFINITY);
    let (mut max_x, mut max_y) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for &[x, y] in points {
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
    }
    (max_x - min_x).hypot(max_y - min_y)
}

pub(super) fn point_segment_dist(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let len_sq = dx * dx + dy * dy;
    if len_sq <= 1e-18 {
        return (p[0] - a[0]).hypot(p[1] - a[1]);
    }
    let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / len_sq).clamp(0.0, 1.0);
    (p[0] - (a[0] + t * dx)).hypot(p[1] - (a[1] + t * dy))
}

pub(super) fn tension_preview(
    geometry: &Sketch2D,
    plane: SketchPlane,
    spline_id: SketchEntityId,
    tension: u8,
) -> Result<ViewportSketchPreview, String> {
    let mut copy = geometry.clone();
    copy.spline_mut(spline_id)
        .map_err(|e| e.to_string())?
        .set_tension(tension)
        .map_err(|e| e.to_string())?;
    Ok(ViewportSketchPreview::Resolved {
        plane,
        geometry: Box::new(copy),
        members: vec![spline_id],
    })
}

pub(in crate::owner) fn spline_context_for(
    geometry: &Sketch2D,
    curve: Option<SketchEntityId>,
    point: Option<SketchEntityId>,
    spline_point: Option<(SketchEntityId, usize)>,
    is_handle_selection: bool,
) -> GuiSplineContext {
    let curve_ctx = curve
        .and_then(|id| geometry.spline(id).ok())
        .and_then(|spline| match spline.kind() {
            SketchSplineKind::Fit { method } => Some(GuiSplineCurveContext {
                closed: spline.closed(),
                fit_method: method,
                tension: spline.tension(),
            }),
            SketchSplineKind::Control => None,
        });
    let resolved_point =
        spline_point.or_else(|| point.and_then(|id| fit_point_owner(geometry, id)));
    let point_ctx = resolved_point.and_then(|(parent, fit_index)| {
        let spline = geometry.spline(parent).ok()?;
        if !matches!(spline.kind(), SketchSplineKind::Fit { .. }) {
            return None;
        }
        let handle = geometry.spline_handle(parent, fit_index).ok();
        let mode = handle.map(|h| h.mode());
        Some(GuiSplinePointContext {
            parent,
            fit_index,
            handle_active: handle.is_some(),
            curvature: mode == Some(SketchSplineHandleMode::Curvature),
            flat: mode == Some(SketchSplineHandleMode::Flat),
            has_constraints: !handle_constraint_ids(geometry, parent, fit_index).is_empty(),
            is_handle_selection,
        })
    });
    GuiSplineContext {
        curve: curve_ctx,
        point: point_ctx,
        cv_curve: None,
        cv_point: None,
        cv_polygon_candidate: None,
    }
}

pub(in crate::owner) fn fit_point_owner(
    geometry: &Sketch2D,
    point_id: SketchEntityId,
) -> Option<(SketchEntityId, usize)> {
    for spline in geometry.splines() {
        if matches!(spline.kind(), SketchSplineKind::Fit { .. })
            && let Some(idx) = spline.points().iter().position(|&id| id == point_id)
        {
            return Some((spline.id(), idx));
        }
    }
    None
}

pub(in crate::owner) fn handle_constraint_ids(
    geometry: &Sketch2D,
    parent: SketchEntityId,
    fit_index: usize,
) -> Vec<SketchConstraintId> {
    let Ok(handle) = geometry.spline_handle(parent, fit_index) else {
        return Vec::new();
    };
    let end = handle.end();
    geometry
        .constraints()
        .iter()
        .filter(|c| match c.relation {
            PlanarConstraint::Horizontal { points } | PlanarConstraint::Vertical { points } => {
                points.contains(&end)
            }
            _ => false,
        })
        .map(|c| c.id)
        .collect()
}

pub(in crate::owner) fn hit_active_spline_handle(
    geometry: &Sketch2D,
    plane: SketchPlane,
    pixel: [i32; 2],
    window: &dyn HeadWindow,
) -> Result<Option<(SketchEntityId, usize)>, String> {
    let mut best: Option<(f64, SketchEntityId, usize)> = None;
    for handle in geometry.spline_handles() {
        let Ok(spline) = geometry.spline(handle.parent()) else {
            continue;
        };
        let Some(&fit_id) = spline.points().get(handle.fit_index()) else {
            continue;
        };
        let (Ok(fit), Ok(end)) = (geometry.point(fit_id), geometry.point(handle.end())) else {
            continue;
        };
        let opp = [
            2.0 * fit.position[0] - end.position[0],
            2.0 * fit.position[1] - end.position[1],
        ];
        let (Ok(a), Ok(b)) = (
            window.sketch_pixel(plane, opp),
            window.sketch_pixel(plane, end.position),
        ) else {
            continue;
        };
        let dist = screen_segment_distance(pixel, a, b);
        if dist <= 10.0 && best.is_none_or(|(d, _, _)| dist < d) {
            best = Some((dist, handle.parent(), handle.fit_index()));
        }
    }
    Ok(best.map(|(_, parent, fit_index)| (parent, fit_index)))
}

pub(in crate::owner) fn resolve_context_direct_pick(
    target: &mut crate::owner::owner_precise_input::SketchContextTarget,
    geometry: &Sketch2D,
    plane: SketchPlane,
    position: [i32; 2],
    window: &dyn HeadWindow,
    handles_hidden: bool,
) -> Result<Option<SketchPickTarget>, String> {
    if target.block.is_none()
        && target.point.is_none()
        && target.glyph.is_none()
        && target.dimension_candidates.is_empty()
        && !handles_hidden
        && let Some((parent, fit_index)) =
            hit_active_spline_handle(geometry, plane, position, window)?
    {
        target.curve = None;
        target.spline_point = Some((parent, fit_index));
        target.spline_handle_selected = true;
        target.selection_kind = Some(oblikovati_gui::GuiSketchSelectionContext::SplineHandle);
    }
    Ok(if let Some(glyph) = target.glyph {
        Some(SketchPickTarget::GeometricConstraint(glyph))
    } else if let Some(&dim) = target.dimension_candidates.first() {
        Some(SketchPickTarget::Dimension(dim))
    } else if target.spline_handle_selected {
        target
            .spline_point
            .map(|(parent, fit_index)| SketchPickTarget::SplineHandle { parent, fit_index })
    } else if let Some(point) = target.point {
        Some(SketchPickTarget::Entity(point))
    } else {
        target.curve.map(SketchPickTarget::Entity)
    })
}

pub(super) fn best_insert_index_in_geometry(
    geometry: &Sketch2D,
    spline_id: SketchEntityId,
    pt: [f64; 2],
) -> Result<usize, String> {
    let spline = geometry.spline(spline_id).map_err(|e| e.to_string())?;
    let coords: Vec<[f64; 2]> = spline
        .points()
        .iter()
        .filter_map(|&id| geometry.point(id).ok().map(|p| p.position))
        .collect();
    if coords.len() < 2 {
        return Ok(1);
    }
    let seg_count = if spline.closed() {
        coords.len()
    } else {
        coords.len() - 1
    };
    let mut best = (f64::INFINITY, 1usize);
    for i in 0..seg_count {
        let d = point_segment_dist(pt, coords[i], coords[(i + 1) % coords.len()]);
        if d < best.0 {
            best = (d, i + 1);
        }
    }
    Ok(best.1.min(coords.len()))
}

pub(super) fn screen_segment_distance(p: [i32; 2], a: [i32; 2], b: [i32; 2]) -> f64 {
    let [px, py] = [f64::from(p[0]), f64::from(p[1])];
    let [ax, ay] = [f64::from(a[0]), f64::from(a[1])];
    let [dx, dy] = [f64::from(b[0]) - ax, f64::from(b[1]) - ay];
    let len_sq = dx * dx + dy * dy;
    if len_sq == 0.0 {
        return (px - ax).hypot(py - ay);
    }
    let t = (((px - ax) * dx + (py - ay) * dy) / len_sq).clamp(0.0, 1.0);
    (px - (ax + t * dx)).hypot(py - (ay + t * dy))
}
