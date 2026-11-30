// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch Curve On Face authoring, face picking, and spline commit.
#[path = "owner_spatial_sketch_curve_on_face_ops.rs"]
mod ops;

pub(in crate::owner) use ops::{
    append_curve_on_face_preview, append_spatial_curves_on_face, browser_curves_on_face,
    ray_hits_curve_on_face,
};

use super::super::parallel::reset_constraint_tools;
use super::super::pick::{distance3, intersect_ray_with_plane};
use super::super::*;
use oblikovati_gui::GuiSpatialCurveOnFaceState;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{SpatialSketchCurveOnFace, SpatialSketchPoint},
};

pub(in crate::owner) const CURVE_ON_FACE_FIRST_PROMPT: &str =
    "Select first point on a face or a face vertex";
pub(in crate::owner) const CURVE_ON_FACE_NEXT_PROMPT: &str =
    "Select next point on face, snap vertex on face or double click to end spline.";

const DUPLICATE_TOL: f64 = 1e-4;

#[derive(Clone, Debug)]
pub(in crate::owner) struct CurveOnFaceTarget {
    pub face_index: usize,
    pub origin: [f64; 3],
    pub x_axis: [f64; 3],
    pub y_axis: [f64; 3],
    pub normal: [f64; 3],
}

#[derive(Default)]
pub(in crate::owner) struct SpatialCurveOnFaceToolState {
    pub active: bool,
    pub target_face: Option<CurveOnFaceTarget>,
    pub points: Vec<[f64; 3]>,
    pub hover_point: Option<[f64; 3]>,
    pub duplicate_hits: u8,
    pub duplicate_error: bool,
    pub selected_curve: Option<(DocumentSketchId, SketchEntityId)>,
}

impl SpatialCurveOnFaceToolState {
    pub(in crate::owner) fn reset_for_sketch(&mut self) {
        self.active = false;
        self.clear_placement();
        self.duplicate_error = false;
        self.selected_curve = None;
    }

    pub(in crate::owner) fn clear_placement(&mut self) {
        self.target_face = None;
        self.points.clear();
        self.hover_point = None;
        self.duplicate_hits = 0;
    }

    pub(in crate::owner) fn clear_selection(&mut self) {
        self.selected_curve = None;
    }

    pub(in crate::owner) fn cancel_on_escape(&mut self) -> bool {
        if self.duplicate_error {
            self.duplicate_error = false;
            self.clear_placement();
            return true;
        }
        if self.active {
            self.active = false;
            self.clear_placement();
            return true;
        }
        false
    }

    pub(in crate::owner) fn status_prompt(&self) -> Option<&'static str> {
        if !self.active {
            return None;
        }
        Some(if self.target_face.is_some() && !self.points.is_empty() {
            CURVE_ON_FACE_NEXT_PROMPT
        } else {
            CURVE_ON_FACE_FIRST_PROMPT
        })
    }

    pub(in crate::owner) fn gui_state(&self) -> GuiSpatialCurveOnFaceState {
        let preview_points = self.preview_points();
        GuiSpatialCurveOnFaceState {
            active: self.active,
            face_highlighted: self.active && self.target_face.is_some(),
            point_count: self.points.len(),
            preview_active: self.active && preview_points.len() >= 2,
            duplicate_error: self.duplicate_error,
            selected_curve: self.selected_curve,
        }
    }

    pub(in crate::owner) fn preview_points(&self) -> Vec<[f64; 3]> {
        let mut pts = self.points.clone();
        if let Some(hover) = self.hover_point
            && pts
                .last()
                .is_some_and(|&last| distance3(last, hover) > DUPLICATE_TOL)
        {
            pts.push(hover);
        }
        pts
    }
}

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn dispatch_spatial_curve_on_face_action(
        &mut self,
        document: u64,
        action: &oblikovati_gui::GuiSpatialSketchAction,
    ) -> Option<Result<bool, String>> {
        if let Some(sketch_id) = self.active_spatial_sketch_for(document)
            && let Some(res) =
                self.dispatch_spatial_project_to_surface_action(document, sketch_id, action)
        {
            return Some(res);
        }
        use oblikovati_gui::GuiSpatialSketchAction as A;
        match action {
            A::StartCurveOnFace => Some(Ok(self.start_spatial_curve_on_face())),
            A::DismissCurveOnFaceError => Some(Ok(self.dismiss_spatial_curve_on_face_error())),
            A::InsertCurveOnFacePoint { sketch, curve } => {
                Some(self.insert_spatial_curve_on_face_point(document, *sketch, *curve))
            }
            A::ToggleCurveOnFaceClosed { sketch, curve } => {
                Some(self.toggle_spatial_curve_on_face_closed(document, *sketch, *curve))
            }
            A::BreakCurveOnFaceLink { sketch, curve } => {
                Some(self.break_spatial_curve_on_face_link(document, *sketch, *curve))
            }
            A::DeleteCurveOnFace { sketch, curve } => {
                Some(self.delete_spatial_curve_on_face(document, *sketch, *curve))
            }
            _ => self.dispatch_spatial_include_geometry_action(document, action),
        }
    }

    pub(in crate::owner) fn start_spatial_curve_on_face(&mut self) -> bool {
        let st = &mut self.create_features.spatial_sketch.line;
        st.active = false;
        st.point.active = false;
        st.point.clear_coords();
        st.arc.mode = None;
        st.arc.points.clear();
        st.arc.clear_selection();
        st.bend.active = false;
        st.bend.clear_selection();
        reset_constraint_tools(st);
        st.spline.clear_selection();
        st.clear_pending_input();
        st.selected_line = None;
        st.reposition_preview = false;
        st.selected_constraint = None;
        st.coincident_error = false;
        st.candidates.clear();
        st.pick_cue = None;
        st.curve_on_face.active = true;
        st.curve_on_face.clear_placement();
        st.curve_on_face.duplicate_error = false;
        st.curve_on_face.selected_curve = None;
        true
    }

    pub(in crate::owner) fn dismiss_spatial_curve_on_face_error(&mut self) -> bool {
        let cof = &mut self.create_features.spatial_sketch.line.curve_on_face;
        let changed = cof.duplicate_error;
        cof.duplicate_error = false;
        cof.clear_placement();
        changed
    }

    pub(in crate::owner) fn hover_spatial_curve_on_face(&mut self, ray: [[f64; 3]; 2]) {
        let cof = &mut self.create_features.spatial_sketch.line.curve_on_face;
        if !cof.active {
            return;
        }
        if let Some(target) = &cof.target_face {
            cof.hover_point = Some(intersect_ray_with_plane(ray, target.origin, target.normal));
        }
    }

    pub(in crate::owner) fn pick_spatial_surface_tool(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        ray: [[f64; 3]; 2],
        tol: f64,
    ) -> Result<Option<bool>, String> {
        let st = &self.create_features.spatial_sketch.line;
        if st.project_to_surface.active {
            return self
                .pick_spatial_project_to_surface(document, sketch_id, ray, tol)
                .map(Some);
        }
        if st.curve_on_face.active {
            return self
                .pick_spatial_curve_on_face(document, sketch_id, ray)
                .map(Some);
        }
        Ok(None)
    }

    pub(in crate::owner) fn pick_spatial_curve_on_face(
        &mut self,
        document: u64,
        _sketch_id: DocumentSketchId,
        ray: [[f64; 3]; 2],
    ) -> Result<bool, String> {
        if self
            .create_features
            .spatial_sketch
            .line
            .curve_on_face
            .duplicate_error
        {
            return Ok(false);
        }
        if let Some(target) = self
            .create_features
            .spatial_sketch
            .line
            .curve_on_face
            .target_face
            .clone()
        {
            let hit = intersect_ray_with_plane(ray, target.origin, target.normal);
            let cof = &mut self.create_features.spatial_sketch.line.curve_on_face;
            if cof
                .points
                .last()
                .is_some_and(|&last| distance3(last, hit) <= DUPLICATE_TOL)
            {
                cof.duplicate_hits = cof.duplicate_hits.saturating_add(1);
                return Ok(true);
            }
            cof.points.push(hit);
            cof.hover_point = Some(hit);
            cof.duplicate_hits = 0;
            return Ok(true);
        }
        let Some(target) = self.pick_curve_on_face_target(document, ray)? else {
            return Ok(false);
        };
        let hit = intersect_ray_with_plane(ray, target.origin, target.normal);
        let cof = &mut self.create_features.spatial_sketch.line.curve_on_face;
        cof.target_face = Some(target);
        cof.points = vec![hit];
        cof.hover_point = Some(hit);
        cof.duplicate_hits = 0;
        Ok(true)
    }

    pub(in crate::owner) fn double_click_spatial_curve_on_face_at(
        &mut self,
        _pixel: [i32; 2],
        _window: &dyn crate::HeadWindow,
    ) -> Result<bool, String> {
        let Some(document) = self.files.workspace().active_document() else {
            return Ok(false);
        };
        let Some(sketch_id) = self.active_spatial_sketch_for(document) else {
            return Ok(false);
        };
        let cof = &mut self.create_features.spatial_sketch.line.curve_on_face;
        if !cof.active || cof.duplicate_error {
            return Ok(false);
        }
        if cof.duplicate_hits >= 2 || cof.points.len() < 2 {
            cof.duplicate_error = true;
            cof.clear_placement();
            return Ok(true);
        }
        let Some(target) = cof.target_face.clone() else {
            return Ok(false);
        };
        let positions = cof.points.clone();
        cof.clear_placement();
        self.commit_spatial_curve_on_face(document, sketch_id, target.face_index, &positions)?;
        Ok(true)
    }

    fn commit_spatial_curve_on_face(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        face_index: usize,
        positions: &[[f64; 3]],
    ) -> Result<SketchEntityId, String> {
        let curve_id = self
            .files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Curve On Face", |snapshot, ids| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let mut points = current.points().to_vec();
                let mut fit_points = Vec::with_capacity(positions.len());
                for &position in positions {
                    let pid = ids
                        .allocate_sketch_entity()
                        .map_err(|cause| cause.to_string())?;
                    points.push(SpatialSketchPoint { id: pid, position });
                    fit_points.push(pid);
                }
                let mut curves = current.curves_on_face().to_vec();
                let ordinal = curves.iter().map(|c| c.ordinal).max().unwrap_or(0) + 1;
                let cid = ids
                    .allocate_sketch_entity()
                    .map_err(|cause| cause.to_string())?;
                curves.push(SpatialSketchCurveOnFace {
                    id: cid,
                    ordinal,
                    face_index,
                    fit_points,
                    closed: false,
                    link_broken: false,
                    construction: false,
                });
                let updated = current.with_points_and_curves_on_face(points, curves)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())?;
                Ok::<_, String>(cid)
            })
            .map_err(|cause| cause.to_string())?;
        self.part_scenes.invalidate_presentation();
        Ok(curve_id)
    }

    fn pick_curve_on_face_target(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
    ) -> Result<Option<CurveOnFaceTarget>, String> {
        let allowed = oblikovati_session::selection::SelectionFilter::only([
            oblikovati_session::selection::SelectionKind::Face,
        ]);
        let candidates = self
            .part_scenes
            .part_candidates(&self.files, document, ray, &allowed)?;
        let Ok(Some(picked)) = candidates.resolve_hit(&allowed, &self.ambient_selection, 0.0)
        else {
            return Ok(None);
        };
        let crate::part_scene::pick_candidates::PickTarget::Face(_, key) = picked.target else {
            return Ok(None);
        };
        let workspace = self.files.workspace();
        let session = workspace
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let guid = workspace
            .identity(document)
            .map_err(|cause| cause.to_string())?
            .internal_name;
        for (body_idx, (_, body)) in self
            .part_scenes
            .current(session)?
            .ordered_body_outputs()
            .enumerate()
        {
            if let Ok(plane) = body.face_plane(session.history(), guid, &key) {
                let recipe = plane.recipe();
                let normal = cross3(recipe.x_axis, recipe.y_axis);
                let face_index = key.iter().fold(body_idx, |acc, &b| {
                    acc.wrapping_mul(31).wrapping_add(usize::from(b))
                });
                return Ok(Some(CurveOnFaceTarget {
                    face_index,
                    origin: recipe.origin,
                    x_axis: recipe.x_axis,
                    y_axis: recipe.y_axis,
                    normal,
                }));
            }
        }
        Ok(None)
    }
}

fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
