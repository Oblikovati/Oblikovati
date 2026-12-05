// SPDX-License-Identifier: GPL-2.0-only
//! Viewport picking, pre-selection carry-in, and selection-filter intersection for
//! interactive Class-A surfacing tools (M49 Sections 5n & 5r; #4248, #4250-#4253).

use crate::owner::surfacing_studio::SurfacingToolSession;
use crate::part_scene::pick_candidates::PickTarget;
use oblikovati_model::{
    feature::{
        FeatureId,
        surfacing_feature::{SurfacingGeometryRef, SurfacingOperation},
        work_geometry::WorkGeometryDefinition,
    },
    history::DocumentSnapshot,
};
use oblikovati_session::selection::{SelectionFilter, SelectionKind};

/// Intersect two `SelectionFilter` values so surfacing pick filters restrict plain viewport picking.
pub(in crate::owner) fn intersect_selection_filter(
    base: SelectionFilter,
    restrict: SelectionFilter,
) -> SelectionFilter {
    match (base, restrict) {
        (SelectionFilter::All, other) | (other, SelectionFilter::All) => other,
        (SelectionFilter::None, _) | (_, SelectionFilter::None) => SelectionFilter::None,
        (SelectionFilter::Only(a), SelectionFilter::Only(b)) => {
            let common: Vec<SelectionKind> = a.intersection(&b).copied().collect();
            if common.is_empty() {
                SelectionFilter::None
            } else {
                SelectionFilter::only(common)
            }
        }
    }
}

/// Convert a document `FeatureId` into a `SurfacingGeometryRef` matching its authored definition.
fn feature_id_to_pick(
    snapshot: &DocumentSnapshot,
    feature_id: FeatureId,
    as_edge: bool,
) -> Option<SurfacingGeometryRef> {
    let record = snapshot
        .work_geometry
        .features()
        .iter()
        .find(|f| f.id() == feature_id)?;
    let name = record.name().to_string();
    match record.definition() {
        WorkGeometryDefinition::Surfacing(def) => match def.operation() {
            SurfacingOperation::Curve3D { .. } => Some(SurfacingGeometryRef::ModelEdge {
                feature: name,
                feature_id: Some(feature_id),
                edge_index: 0,
                reference_key: None,
            }),
            _ if as_edge => Some(SurfacingGeometryRef::ModelEdge {
                feature: name,
                feature_id: Some(feature_id),
                edge_index: 0,
                reference_key: None,
            }),
            _ => Some(SurfacingGeometryRef::SurfaceBody {
                feature: name,
                feature_id: Some(feature_id),
                face_index: 0,
                reference_key: None,
            }),
        },
        WorkGeometryDefinition::Fixed(_) => Some(SurfacingGeometryRef::WorkPlane {
            plane: name,
            feature_id: Some(feature_id),
        }),
        WorkGeometryDefinition::NonParametricBase(_)
        | WorkGeometryDefinition::SketchPrism(_)
        | WorkGeometryDefinition::SketchRevolve(_)
        | WorkGeometryDefinition::SketchLoft(_)
        | WorkGeometryDefinition::SketchSweep(_)
        | WorkGeometryDefinition::BoundaryPatch(_)
        | WorkGeometryDefinition::RuledSurface(_)
        | WorkGeometryDefinition::Freeform(_)
        | WorkGeometryDefinition::Stitch(_) => {
            if as_edge {
                Some(SurfacingGeometryRef::ModelEdge {
                    feature: name,
                    feature_id: Some(feature_id),
                    edge_index: 0,
                    reference_key: None,
                })
            } else {
                Some(SurfacingGeometryRef::SurfaceBody {
                    feature: name,
                    feature_id: Some(feature_id),
                    face_index: 0,
                    reference_key: None,
                })
            }
        }
        _ => None,
    }
}

/// Minimum squared distance from a 3D point `p` to an infinite ray `[origin, dir]`.
fn point_to_ray_dist_sq(p: [f64; 3], [origin, dir]: [[f64; 3]; 2]) -> f64 {
    let d_sq = dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2];
    if d_sq <= 1e-18 {
        return f64::INFINITY;
    }
    let v = [p[0] - origin[0], p[1] - origin[1], p[2] - origin[2]];
    let t = (v[0] * dir[0] + v[1] * dir[1] + v[2] * dir[2]) / d_sq;
    let c = [
        origin[0] + dir[0] * t,
        origin[1] + dir[1] * t,
        origin[2] + dir[2] * t,
    ];
    let dx = p[0] - c[0];
    let dy = p[1] - c[1];
    let dz = p[2] - c[2];
    dx * dx + dy * dy + dz * dz
}

/// Find the closest `Curve3D` surfacing feature (curve samples or CV handles) within `tol` of `ray`,
/// returning `(ref, closest_cv_index)`.
fn pick_curve3d_by_ray(
    snapshot: &DocumentSnapshot,
    ray: [[f64; 3]; 2],
    tol: f64,
) -> Option<(SurfacingGeometryRef, usize)> {
    let mut best: Option<(f64, String, FeatureId, usize)> = None;
    let tol_sq = tol * tol;
    for feature in snapshot.work_geometry.features() {
        let WorkGeometryDefinition::Surfacing(def) = feature.definition() else {
            continue;
        };
        let SurfacingOperation::Curve3D { curve, .. } = def.operation() else {
            continue;
        };
        let (t0, t1) = curve.domain();
        let mut min_sq = f64::INFINITY;
        for step in 0..=24 {
            let u = t0 + (t1 - t0) * (step as f64 / 24.0);
            min_sq = min_sq.min(point_to_ray_dist_sq(curve.eval(u), ray));
        }
        let mut best_cv = 0usize;
        let mut best_cv_sq = f64::INFINITY;
        for (idx, &cv) in curve.control_points.iter().enumerate() {
            let d_sq = point_to_ray_dist_sq(cv, ray);
            if d_sq < best_cv_sq {
                best_cv_sq = d_sq;
                best_cv = idx;
            }
            min_sq = min_sq.min(d_sq);
        }
        if min_sq <= tol_sq && best.as_ref().is_none_or(|(b, _, _, _)| min_sq < *b) {
            best = Some((min_sq, feature.name().to_string(), feature.id(), best_cv));
        }
    }
    best.map(|(_, feature, fid, cv_idx)| {
        (
            SurfacingGeometryRef::ModelEdge {
                feature,
                feature_id: Some(fid),
                edge_index: 0,
                reference_key: None,
            },
            cv_idx,
        )
    })
}

impl_desktop_owner! {
    /// Route a viewport click into an open surfacing tool session when in pick mode.
    pub(in crate::owner) fn pick_surfacing_tool_geometry(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
        depth_window: Option<f64>,
    ) -> Result<Option<bool>, String> {
        if self.files.workspace().active_document() != Some(document) {
            return Ok(None);
        }
        let active_pick = self.surfacing_studio.active_session.as_ref().is_some_and(|s| {
            s.pick_mode && !s.is_point_placement_curve_tool() && s.required_picks().0 > 0
        });
        if !active_pick {
            return Ok(None);
        }
        let allowed = SelectionFilter::All;
        let mut candidates =
            self.part_scenes
                .part_candidates(&self.files, document, line, &allowed)?;
        if let Some(tolerance) = depth_window
            && self.part_scenes.edge_pick_available()
        {
            let _ = self.part_scenes.append_edge_candidates(
                &self.files,
                document,
                line,
                tolerance,
                &mut candidates,
            );
            candidates.include_edges();
        }
        let _ = self.append_visible_plane_hits(document, line, &mut candidates);
        let picked = match candidates.resolve_hit(
            &allowed,
            &self.ambient_selection,
            depth_window.unwrap_or(0.0),
        ) {
            Ok(hit) => hit,
            Err(cause) => {
                self.command_notice = Some(crate::DesktopCommandNotice::SelectionFailed { cause });
                return Ok(Some(true));
            }
        };
        let snapshot = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?
            .snapshot();
        let (input, picked_cv_idx) = match picked.map(|hit| hit.target) {
            Some(PickTarget::Face(fid, _) | PickTarget::Body(fid, _)) => {
                (feature_id_to_pick(snapshot, fid, false), None)
            }
            Some(PickTarget::Edge(fid, _)) => (feature_id_to_pick(snapshot, fid, true), None),
            Some(PickTarget::WorkPlane(fid)) => (feature_id_to_pick(snapshot, fid, false), None),
            Some(PickTarget::Occurrence(_)) => (None, None),
            None => match pick_curve3d_by_ray(snapshot, line, depth_window.unwrap_or(0.35)) {
                Some((r, cv_idx)) => (Some(r), Some(cv_idx)),
                None => (None, None),
            },
        };
        let Some(input) = input else {
            return Ok(Some(false));
        };
        let Some(session) = self.surfacing_studio.active_session.as_mut() else {
            return Ok(Some(false));
        };
        let result = session.try_add_pick(snapshot, input);
        if result.is_ok()
            && session.tool == oblikovati_gui::GuiSurfacingToolKind::EditCvs
            && let Some(cv_idx) = picked_cv_idx
        {
            let _ = session.set_param("u_index", cv_idx as f64);
        }
        match result {
            Ok(()) => {
                self.command_notice = Some(crate::DesktopCommandNotice::Ready);
                self.part_scenes.invalidate_presentation();
                Ok(Some(true))
            }
            Err(cause) => {
                self.command_notice = Some(crate::DesktopCommandNotice::SelectionFailed { cause });
                Ok(Some(true))
            }
        }
    }

    /// Carry type-compatible pre-selected viewport/browser geometry into a newly opened tool.
    pub(in crate::owner) fn seed_preselected_surfacing_picks(
        &self,
        document: u64,
        session: &mut SurfacingToolSession,
    ) {
        if !session.pick_mode
            || session.is_point_placement_curve_tool()
            || session.required_picks().0 == 0
        {
            return;
        }
        let Ok(ws_session) = self.files.workspace().session(document) else {
            return;
        };
        let snapshot = ws_session.snapshot();
        let mut preselected = Vec::new();
        for pick in &self.face_appearance_picks {
            if pick.face.document == document
                && let Some(r) = feature_id_to_pick(snapshot, pick.face.feature, false)
                && !preselected.contains(&r)
            {
                preselected.push(r);
            }
        }
        if let Some(face) = &self.model_face
            && face.document == document
            && let Some(r) = feature_id_to_pick(snapshot, face.feature, false)
            && !preselected.contains(&r)
        {
            preselected.push(r);
        }
        for edge in &self.model_edges {
            if edge.document == document
                && let Some(r) = feature_id_to_pick(snapshot, edge.feature, true)
                && !preselected.contains(&r)
            {
                preselected.push(r);
            }
        }
        for sketch_id in ws_session.selected_browser_sketches() {
            if let Some(sketch) = snapshot.sketches.sketches().iter().find(|s| s.id() == sketch_id) {
                let r = SurfacingGeometryRef::SketchCurve {
                    sketch: sketch.name().to_string(),
                    sketch_id: Some(sketch.id()),
                    entity_index: Some(0),
                    reference_key: None,
                };
                if !preselected.contains(&r) {
                    preselected.push(r);
                }
            }
        }
        for feature_id in ws_session.selected_browser_features() {
            if let Some(r) = feature_id_to_pick(snapshot, feature_id, false)
                && !preselected.contains(&r)
            {
                preselected.push(r);
            }
        }
        for input in preselected {
            let _ = session.try_add_pick(snapshot, input);
        }
    }
}
