// SPDX-License-Identifier: GPL-2.0-only
//! Pure control-vertex spline picking, polygon hit-testing, and context helpers.
use super::super::helpers::screen_segment_distance;
use crate::{HeadSketchEdit, HeadWindow};
use oblikovati_gui::{GuiCvSplineCurveContext, GuiCvSplinePointContext, GuiSplineContext};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::{Sketch2D, SketchEntityId, SketchPlane, SketchSplineKind},
};
use oblikovati_session::selection::{SketchPick, SketchPickTarget};

pub(in crate::owner) fn cv_point_owner(
    geometry: &Sketch2D,
    point_id: SketchEntityId,
) -> Option<(SketchEntityId, usize)> {
    for spline in geometry.splines() {
        if spline.kind() == SketchSplineKind::Control
            && let Some(idx) = spline.points().iter().position(|&id| id == point_id)
        {
            return Some((spline.id(), idx));
        }
    }
    None
}

pub(in crate::owner) fn is_hidden_cv_interior_vertex(
    sketch: DocumentSketchId,
    geometry: &Sketch2D,
    point_id: SketchEntityId,
    hidden: &[(DocumentSketchId, SketchEntityId)],
) -> bool {
    let Some((parent, idx)) = cv_point_owner(geometry, point_id) else {
        return false;
    };
    let Ok(spline) = geometry.spline(parent) else {
        return false;
    };
    let is_interior = idx > 0 && idx + 1 < spline.points().len();
    is_interior && hidden.contains(&(sketch, parent))
}

pub(in crate::owner) fn hit_visible_cv_polygon_segment(
    geometry: &Sketch2D,
    sketch: DocumentSketchId,
    plane: SketchPlane,
    pixel: [i32; 2],
    window: &dyn HeadWindow,
    hidden: &[(DocumentSketchId, SketchEntityId)],
) -> Result<Option<(SketchEntityId, usize)>, String> {
    let mut best: Option<(f64, SketchEntityId, usize)> = None;
    for spline in geometry.splines() {
        if spline.kind() != SketchSplineKind::Control || hidden.contains(&(sketch, spline.id())) {
            continue;
        }
        let pts = spline.points();
        if pts.len() < 2 {
            continue;
        }
        for seg_idx in 0..(pts.len() - 1) {
            let (Ok(pa), Ok(pb)) = (
                geometry.point(pts[seg_idx]),
                geometry.point(pts[seg_idx + 1]),
            ) else {
                continue;
            };
            let (Ok(a), Ok(b)) = (
                window.sketch_pixel(plane, pa.position),
                window.sketch_pixel(plane, pb.position),
            ) else {
                continue;
            };
            let dist = screen_segment_distance(pixel, a, b);
            if dist <= 10.0 && best.is_none_or(|(d, _, _)| dist < d) {
                best = Some((dist, spline.id(), seg_idx));
            }
        }
    }
    Ok(best.map(|(_, parent, seg_idx)| (parent, seg_idx)))
}

pub(in crate::owner) fn populate_cv_context(
    ctx: &mut GuiSplineContext,
    sketch: DocumentSketchId,
    geometry: &Sketch2D,
    curve: Option<SketchEntityId>,
    point: Option<SketchEntityId>,
    cv_polygon: Option<(SketchEntityId, usize)>,
    hidden: &[(DocumentSketchId, SketchEntityId)],
) {
    if let Some((parent, _)) = cv_polygon
        && geometry
            .spline(parent)
            .is_ok_and(|s| s.kind() == SketchSplineKind::Control)
    {
        ctx.cv_curve = Some(GuiCvSplineCurveContext {
            polygon_visible: !hidden.contains(&(sketch, parent)),
            is_polygon_segment: true,
        });
        return;
    }
    if let Some(id) = curve
        && geometry
            .spline(id)
            .is_ok_and(|s| s.kind() == SketchSplineKind::Control)
    {
        ctx.cv_curve = Some(GuiCvSplineCurveContext {
            polygon_visible: !hidden.contains(&(sketch, id)),
            is_polygon_segment: false,
        });
    }
    if let Some(pt_id) = point
        && let Some((parent, idx)) = cv_point_owner(geometry, pt_id)
    {
        let visible = !hidden.contains(&(sketch, parent));
        ctx.cv_point = Some(GuiCvSplinePointContext {
            parent,
            polygon_visible: visible,
        });
        if visible && let Ok(spline) = geometry.spline(parent) {
            let seg = if idx + 1 < spline.points().len() {
                idx
            } else {
                idx.saturating_sub(1)
            };
            ctx.cv_polygon_candidate = Some((parent, seg));
        }
    }
}

pub(in crate::owner) fn build_viewport_sketch_selection(
    sketches: Vec<DocumentSketchId>,
    picks: &[SketchPick],
    formats_hidden: bool,
    hidden_spline_polygons: &[(DocumentSketchId, SketchEntityId)],
) -> oblikovati_model::sketch_presentation::ViewportSketchSelection {
    let spline_handles_hidden = picks
        .iter()
        .any(|pick| matches!(pick.target(), SketchPickTarget::Dimension(_)));
    oblikovati_model::sketch_presentation::ViewportSketchSelection {
        sketches,
        entities: picks
            .iter()
            .filter_map(|pick| match pick.target() {
                SketchPickTarget::Entity(entity) | SketchPickTarget::BlockInstance(entity) => {
                    Some((pick.sketch(), entity))
                }
                _ => None,
            })
            .collect(),
        related_entities: Vec::new(),
        spline_handles: picks
            .iter()
            .filter_map(|pick| match pick.target() {
                SketchPickTarget::SplineHandle { parent, fit_index } => {
                    Some((pick.sketch(), parent, fit_index))
                }
                _ => None,
            })
            .collect(),
        spline_handles_hidden,
        spline_polygon_segments: picks
            .iter()
            .filter_map(|pick| match pick.target() {
                SketchPickTarget::SplineControlPolygon {
                    parent,
                    segment_index,
                } => Some((pick.sketch(), parent, segment_index)),
                _ => None,
            })
            .collect(),
        hidden_spline_polygons: hidden_spline_polygons.to_vec(),
        formats_hidden,
    }
}

pub(in crate::owner) fn resolve_cv_polygon_or_filter_hidden(
    edit: HeadSketchEdit,
    geometry: &Sketch2D,
    pixel: [i32; 2],
    window: &dyn HeadWindow,
    hidden: &[(DocumentSketchId, SketchEntityId)],
    candidate: Option<SketchPickTarget>,
) -> Result<Option<SketchPickTarget>, String> {
    if let Some(SketchPickTarget::Entity(id)) = candidate
        && is_hidden_cv_interior_vertex(edit.sketch, geometry, id, hidden)
    {
        return Ok(None);
    }
    let may_prefer_polygon = candidate.is_none()
        || matches!(
            candidate,
            Some(SketchPickTarget::Entity(id))
                if geometry
                    .spline(id)
                    .is_ok_and(|s| s.kind() == SketchSplineKind::Control)
        );
    if may_prefer_polygon
        && let Some((parent, segment_index)) = hit_visible_cv_polygon_segment(
            geometry,
            edit.sketch,
            edit.plane,
            pixel,
            window,
            hidden,
        )?
    {
        return Ok(Some(SketchPickTarget::SplineControlPolygon {
            parent,
            segment_index,
        }));
    }
    Ok(candidate)
}

pub(in crate::owner) fn ordered_context_curves(
    witnesses: Vec<oblikovati_martensite::planar_curve::sketch::SketchEntityPickWitness>,
    projected: Vec<[i32; 2]>,
    pixel: [i32; 2],
    reach: f64,
    query: &oblikovati_martensite::planar_curve::sketch::SketchPickQuery<'_>,
) -> Result<
    Vec<(
        oblikovati_martensite::planar_curve::sketch::SketchEntityPickWitness,
        oblikovati_api::types::SketchEntityKind,
    )>,
    String,
> {
    let mut candidates: Vec<_> = witnesses
        .into_iter()
        .zip(projected)
        .filter_map(|(witness, at)| {
            let d = (f64::from(at[0]) - f64::from(pixel[0]))
                .hypot(f64::from(at[1]) - f64::from(pixel[1]));
            (d <= reach).then_some((d, witness))
        })
        .collect();
    candidates.sort_by(|a, b| match (a.0 <= 1.5, b.0 <= 1.5) {
        (true, true) => b.1.entity.cmp(&a.1.entity),
        (true, false) => std::cmp::Ordering::Less,
        (false, true) => std::cmp::Ordering::Greater,
        (false, false) => a.0.total_cmp(&b.0).then(a.1.entity.cmp(&b.1.entity)),
    });
    candidates
        .into_iter()
        .map(|(_, witness)| {
            let kind = query
                .entity_kind(witness.entity)
                .map_err(|e| e.to_string())?;
            Ok((witness, kind))
        })
        .collect()
}
