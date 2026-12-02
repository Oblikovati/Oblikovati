// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch Intersection Curve tool state, face/plane picking, and commit.
#[path = "owner_spatial_sketch_intersection_overlay.rs"]
mod overlay;

pub(in crate::owner) use overlay::{
    append_intersection_curve_overlay, append_spatial_intersection_curves,
};

use oblikovati_gui::{
    GuiOriginPlaneKind, GuiSpatialIntersectionSelector, GuiSpatialIntersectionState,
};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    spatial_sketch::{
        SpatialSketchIntersectionCurve, SpatialSketchPoint, intersect_planar_face_with_plane,
    },
};

pub(in crate::owner) const INTERSECTION_FIRST_PROMPT: &str =
    "Select face, surface, or plane for 3D intersection curve.";
pub(in crate::owner) const INTERSECTION_PLANE_PROMPT: &str =
    "Click to create 3D intersection curve by plane.";

#[derive(Clone, Debug)]
pub(in crate::owner) struct SelectedIntersectionFace {
    pub origin: [f64; 3],
    pub normal: [f64; 3],
    pub boundary_segments: Vec<[[f64; 3]; 2]>,
    pub quad_corners: [[f64; 3]; 4],
}

#[derive(Default)]
pub(in crate::owner) struct SpatialIntersectionToolState {
    pub active: bool,
    pub active_selector: GuiSpatialIntersectionSelector,
    pub first_face: Option<SelectedIntersectionFace>,
    pub second_plane: Option<GuiOriginPlaneKind>,
    pub error_open: bool,
}

impl SpatialIntersectionToolState {
    pub(in crate::owner) fn reset_for_sketch(&mut self) {
        self.active = false;
        self.active_selector = GuiSpatialIntersectionSelector::First;
        self.first_face = None;
        self.second_plane = None;
        self.error_open = false;
    }

    pub(in crate::owner) fn cancel_on_escape(&mut self) -> bool {
        if self.error_open || self.active {
            self.reset_for_sketch();
            return true;
        }
        false
    }

    pub(in crate::owner) fn status_prompt(&self) -> Option<&'static str> {
        if !self.active || self.error_open {
            return None;
        }
        Some(match self.active_selector {
            GuiSpatialIntersectionSelector::First => INTERSECTION_FIRST_PROMPT,
            GuiSpatialIntersectionSelector::Second => INTERSECTION_PLANE_PROMPT,
        })
    }

    pub(in crate::owner) fn can_ok(&self) -> bool {
        self.active && !self.error_open && self.first_face.is_some() && self.second_plane.is_some()
    }

    pub(in crate::owner) fn gui_state(&self) -> GuiSpatialIntersectionState {
        GuiSpatialIntersectionState {
            active: self.active,
            active_selector: self.active_selector,
            first_selected: self.first_face.is_some(),
            second_plane: self.second_plane,
            can_ok: self.can_ok(),
            error_open: self.error_open,
        }
    }
}

impl_desktop_owner! {
    pub(in crate::owner) fn dispatch_spatial_intersection_action(
        &mut self,
        document: u64,
        action: &oblikovati_gui::GuiSpatialSketchAction,
    ) -> Option<Result<bool, String>> {
        use oblikovati_gui::GuiSpatialSketchAction as A;
        match action {
            A::StartIntersectionCurve => Some(Ok(self.start_spatial_intersection_curve())),
            A::SetIntersectionSelector(selector) => {
                Some(Ok(self.set_spatial_intersection_selector(*selector)))
            }
            A::PickIntersectionOriginPlane(plane) => {
                Some(Ok(self.pick_spatial_intersection_origin_plane(*plane)))
            }
            A::ConfirmIntersectionCurve => Some(self.confirm_spatial_intersection_curve(document)),
            A::CancelIntersectionCurve => Some(Ok(self.cancel_spatial_intersection_curve())),
            A::EditIntersectionCurveError => Some(Ok(self.edit_spatial_intersection_error())),
            A::CancelIntersectionCurveError => Some(Ok(self.cancel_spatial_intersection_error())),
            _ => None,
        }
    }

    pub(in crate::owner) fn pick_spatial_face_draw_tool(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        ray: [[f64; 3]; 2],
    ) -> Result<Option<bool>, String> {
        if self
            .create_features
            .spatial_sketch
            .line
            .intersection_curve
            .active
        {
            return self
                .pick_spatial_intersection_curve(document, ray)
                .map(Some);
        }
        if self
            .create_features
            .spatial_sketch
            .line
            .curve_on_face
            .active
        {
            return self
                .pick_spatial_curve_on_face(document, sketch_id, ray)
                .map(Some);
        }
        Ok(None)
    }

    fn start_spatial_intersection_curve(&mut self) -> bool {
        let st = self.reset_spatial_tool_state();
        st.intersection_curve.active = true;
        st.intersection_curve.active_selector = GuiSpatialIntersectionSelector::First;
        st.intersection_curve.first_face = None;
        st.intersection_curve.second_plane = None;
        st.intersection_curve.error_open = false;
        self.part_scenes.invalidate_presentation();
        true
    }

    fn set_spatial_intersection_selector(
        &mut self,
        selector: GuiSpatialIntersectionSelector,
    ) -> bool {
        let ic = &mut self.create_features.spatial_sketch.line.intersection_curve;
        if !ic.active || ic.error_open {
            return false;
        }
        ic.active_selector = selector;
        true
    }

    fn pick_spatial_intersection_origin_plane(&mut self, plane: GuiOriginPlaneKind) -> bool {
        let ic = &mut self.create_features.spatial_sketch.line.intersection_curve;
        if !ic.active || ic.error_open {
            return false;
        }
        ic.second_plane = Some(plane);
        ic.active_selector = GuiSpatialIntersectionSelector::Second;
        self.part_scenes.invalidate_presentation();
        true
    }

    fn cancel_spatial_intersection_curve(&mut self) -> bool {
        let ic = &mut self.create_features.spatial_sketch.line.intersection_curve;
        if !ic.active {
            return false;
        }
        ic.reset_for_sketch();
        self.part_scenes.invalidate_presentation();
        true
    }

    fn edit_spatial_intersection_error(&mut self) -> bool {
        let ic = &mut self.create_features.spatial_sketch.line.intersection_curve;
        if !ic.error_open {
            return false;
        }
        ic.error_open = false;
        self.part_scenes.invalidate_presentation();
        true
    }

    fn cancel_spatial_intersection_error(&mut self) -> bool {
        let ic = &mut self.create_features.spatial_sketch.line.intersection_curve;
        if !ic.error_open {
            return false;
        }
        ic.reset_for_sketch();
        self.part_scenes.invalidate_presentation();
        true
    }

    fn pick_spatial_intersection_curve(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
    ) -> Result<bool, String> {
        if self
            .create_features
            .spatial_sketch
            .line
            .intersection_curve
            .error_open
        {
            return Ok(false);
        }
        let Some(face) = self.pick_intersection_face(document, ray)? else {
            return Ok(false);
        };
        let ic = &mut self.create_features.spatial_sketch.line.intersection_curve;
        ic.first_face = Some(face);
        ic.active_selector = GuiSpatialIntersectionSelector::Second;
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    fn confirm_spatial_intersection_curve(&mut self, document: u64) -> Result<bool, String> {
        let Some(sketch_id) = self.active_spatial_sketch_for(document) else {
            return Ok(false);
        };
        let (face, plane_kind) = {
            let ic = &self.create_features.spatial_sketch.line.intersection_curve;
            let (Some(face), Some(plane)) = (ic.first_face.clone(), ic.second_plane) else {
                return Ok(false);
            };
            (face, plane)
        };
        let plane_normal = match plane_kind {
            GuiOriginPlaneKind::Xy => [0.0, 0.0, 1.0],
            GuiOriginPlaneKind::Xz => [0.0, 1.0, 0.0],
            GuiOriginPlaneKind::Yz => [1.0, 0.0, 0.0],
        };
        let segments = intersect_planar_face_with_plane(
            face.origin,
            face.normal,
            &face.boundary_segments,
            [0.0, 0.0, 0.0],
            plane_normal,
        );
        if segments.is_empty() {
            self.create_features
                .spatial_sketch
                .line
                .intersection_curve
                .error_open = true;
            return Ok(true);
        }
        self.update_spatial_sketch_with(
            document,
            sketch_id,
            "3D Intersection Curve",
            |current, ids| {
                let mut points = current.points().to_vec();
                let mut curves = current.intersection_curves().to_vec();
                for [a, b] in segments {
                    let p1 = ids
                        .allocate_sketch_entity()
                        .map_err(|cause| cause.to_string())?;
                    let p2 = ids
                        .allocate_sketch_entity()
                        .map_err(|cause| cause.to_string())?;
                    let cid = ids
                        .allocate_sketch_entity()
                        .map_err(|cause| cause.to_string())?;
                    points.push(SpatialSketchPoint {
                        id: p1,
                        position: a,
                    });
                    points.push(SpatialSketchPoint {
                        id: p2,
                        position: b,
                    });
                    curves.push(SpatialSketchIntersectionCurve {
                        id: cid,
                        endpoints: [p1, p2],
                        construction: false,
                    });
                }
                Ok((
                    current.with_points_and_intersection_curves(points, curves)?,
                    (),
                ))
            },
        )?;
        self.create_features
            .spatial_sketch
            .line
            .intersection_curve
            .reset_for_sketch();
        Ok(true)
    }

    fn pick_intersection_face(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
    ) -> Result<Option<SelectedIntersectionFace>, String> {
        let Some(key) = self.pick_part_face_hex(document, ray, Some(0.0))? else { return Ok(None); };
        let (session, guid) = self.workspace_session_and_guid(document)?;
        for (_, body) in self.part_scenes.current(session)?.ordered_body_outputs() {
            if let Ok(plane) = body.face_plane(session.history(), guid, &key) {
                let recipe = plane.recipe();
                let normal = overlay::cross3(recipe.x_axis, recipe.y_axis);
                let boundary_segments = body
                    .face_outlines(
                        session.history(),
                        guid,
                        Some(&key),
                        crate::part_scene::DISPLAY_MESH,
                    )
                    .unwrap_or_default();
                let quad_corners = overlay::face_quad_corners(
                    recipe.origin,
                    recipe.x_axis,
                    recipe.y_axis,
                    normal,
                    &boundary_segments,
                );
                return Ok(Some(SelectedIntersectionFace {
                    origin: recipe.origin,
                    normal,
                    boundary_segments,
                    quad_corners,
                }));
            }
        }
        Ok(None)
    }
}
