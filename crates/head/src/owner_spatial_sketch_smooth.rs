// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch Smooth (G2) curvature-continuity constraint tool.
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{SpatialSketch, SpatialSketchSmoothConstraint, align_spline_cv_smooth_g2},
};

pub(in crate::owner) const SMOOTH_FIRST_PROMPT: &str = "Select spline";
pub(in crate::owner) const SMOOTH_SECOND_PROMPT: &str = "Select connected curve";

#[derive(Default)]
pub(in crate::owner) struct SpatialSmoothToolState {
    pub active: bool,
    pub first_spline: Option<(DocumentSketchId, SketchEntityId)>,
}

impl SpatialSmoothToolState {
    pub(in crate::owner) fn reset_for_sketch(&mut self) {
        self.active = false;
        self.first_spline = None;
    }

    pub(in crate::owner) fn status_prompt(&self) -> Option<&'static str> {
        if !self.active {
            return None;
        }
        Some(if self.first_spline.is_some() {
            SMOOTH_SECOND_PROMPT
        } else {
            SMOOTH_FIRST_PROMPT
        })
    }
}

impl Default for super::SpatialLineToolState {
    fn default() -> Self {
        Self {
            active: false,
            point: super::super::point::SpatialPointToolState::default(),
            curve_on_face: super::curve_on_face::SpatialCurveOnFaceToolState::default(),
            include_geometry: super::include_geometry::SpatialIncludeGeometryToolState::default(),
            intersection_curve: super::intersection::SpatialIntersectionToolState::default(),
            project_to_surface:
                super::project_to_surface::SpatialProjectToSurfaceToolState::default(),
            equation_curve: super::equation_curve::SpatialEquationCurveToolState::default(),
            helix: super::super::helix::SpatialHelixToolState::default(),
            arc: super::super::arc::SpatialArcToolState::default(),
            bend: super::super::bend::SpatialBendToolState::default(),
            coincident: super::super::coincident::SpatialCoincidentToolState::default(),
            colinear: super::super::colinear::SpatialColinearToolState::default(),
            equal: super::super::equal::SpatialEqualToolState::default(),
            fix: super::super::fix::SpatialFixToolState::default(),
            parallel: super::super::parallel::SpatialParallelToolState::default(),
            perpendicular: super::super::perpendicular::SpatialPerpendicularToolState::default(),
            tangent: super::super::tangent::SpatialTangentToolState::default(),
            smooth: SpatialSmoothToolState::default(),
            on_face: super::on_face::SpatialOnFaceToolState::default(),
            trim: super::super::trim::SpatialTrimToolState::default(),
            extend: super::super::extend::SpatialExtendToolState::default(),
            split: super::super::split::SpatialSplitToolState::default(),
            transform: super::transform::SpatialTransformToolState::default(),
            mirror: super::super::mirror::SpatialMirrorToolState::default(),
            silhouette: super::silhouette::SpatialSilhouetteToolState::default(),
            dimension: super::super::dimension::SpatialDimensionToolState::default(),
            spline: super::super::spline::SpatialSplineToolState::default(),
            first_point: None,
            triad_origin: [0.0, 0.0, 0.0],
            plane_index: 0,
            ortho_guides: true,
            dynamic_input_enabled: true,
            length_text: String::new(),
            length_locked: false,
            length_tooltip: None,
            second_text: String::new(),
            second_active: false,
            snap_object: true,
            infer_constraints: true,
            show_constraints: false,
            constraint_visibility: Default::default(),
            coincident_error: false,
            selected_line: None,
            hovered_line: None,
            hovered_axis_constraint: None,
            planar_selection: None,
            hovered_planar: None,
            reposition_preview: false,
            selected_constraint: None,
            pick_cue: None,
            candidates: Vec::new(),
            last_command_was_line: false,
            hover_point: None,
            last_pick_ray: None,
            hud_pixel: [420, 320],
        }
    }
}

impl_desktop_owner! {
    pub(in crate::owner) fn start_spatial_smooth(&mut self) -> bool {
        let st = self.reset_spatial_tool_state();
        st.smooth.active = true;
        st.smooth.first_spline = None;
        true
    }

    pub(in crate::owner) fn pick_spatial_on_face_or_smooth(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        ray: [[f64; 3]; 2],
        tol: f64,
    ) -> Result<Option<bool>, String> {
        if self.create_features.spatial_sketch.line.on_face.active {
            return self
                .pick_spatial_on_face(document, sketch_id, ray, tol)
                .map(Some);
        }
        if self.create_features.spatial_sketch.line.smooth.active {
            return self
                .pick_spatial_smooth(document, sketch_id, ray, tol)
                .map(Some);
        }
        Ok(None)
    }

    pub(in crate::owner) fn pick_spatial_smooth(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        ray: [[f64; 3]; 2],
        tol: f64,
    ) -> Result<bool, String> {
        let first_spline = self.create_features.spatial_sketch.line.smooth.first_spline;
        let Some((first_sketch, spline_id)) = first_spline else {
            let Some(sid) = self.query_spatial_sketch(document, sketch_id, |s| {
                super::super::shared::pick_spatial_spline_by_ray(s, ray, tol)
            })?
            else {
                return Ok(false);
            };
            self.create_features.spatial_sketch.line.smooth.first_spline = Some((sketch_id, sid));
            return Ok(true);
        };
        if first_sketch != sketch_id {
            return Ok(true);
        }
        let Some(line_id) = self.query_spatial_sketch(document, sketch_id, |s| {
            super::super::shared::pick_connected_line_for_spline(s, spline_id, ray, tol)
        })?
        else {
            return Ok(false);
        };
        self.apply_spatial_smooth_spline_line(document, sketch_id, spline_id, line_id)?;
        self.create_features.spatial_sketch.line.smooth.first_spline = None;
        Ok(true)
    }

    fn apply_spatial_smooth_spline_line(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        spline_id: SketchEntityId,
        line_id: SketchEntityId,
    ) -> Result<(), String> {
        self.update_spatial_sketch(document, sketch_id, "3D Smooth (G2)", |current, ids| {
            let spline = current
                .spline(spline_id)
                .ok_or_else(|| format!("spline {spline_id:?}: not found"))?;
            let line = current
                .line(line_id)
                .ok_or_else(|| format!("line {line_id:?}: not found"))?;
            let conn =
                super::super::shared::resolve_spline_line_connection(&current, spline, line)
                    .ok_or_else(|| {
                        format!("line {line_id:?}: not connected to spline {spline_id:?}")
                    })?;
            let line_dir = [
                conn.shared_pos[0] - conn.free_pos[0],
                conn.shared_pos[1] - conn.free_pos[1],
                conn.shared_pos[2] - conn.free_pos[2],
            ];
            let positions = current
                .spline_control_positions(spline)
                .ok_or_else(|| format!("spline {spline_id:?}: missing control vertices"))?;
            let aligned =
                align_spline_cv_smooth_g2(&positions, conn.at_spline_end, line_dir, [0.0, 0.0, 0.0])?;
            let mut points = current.points().to_vec();
            for (&vid, pos) in spline.control_vertices.iter().zip(aligned) {
                super::super::shared::update_point_position(&mut points, vid, pos);
            }
            let mut smooth = current.smooth_constraints().to_vec();
            if !smooth
                .iter()
                .any(|c| c.spline == spline_id && c.connected_curve == line_id)
            {
                let cid = ids
                    .allocate_sketch_entity()
                    .map_err(|cause| cause.to_string())?;
                smooth.push(SpatialSketchSmoothConstraint {
                    id: cid,
                    spline: spline_id,
                    connected_curve: line_id,
                    hidden: false,
                });
            }
            current.with_points_and_smooth_constraints(points, smooth)
        })?;
        self.part_scenes.invalidate_presentation();
        Ok(())
    }
}

pub(in crate::owner) fn visible_smooth_glyphs(
    sketch_id: DocumentSketchId,
    st: &super::SpatialLineToolState,
    spatial_snap: Option<&SpatialSketch>,
) -> Vec<(DocumentSketchId, SketchEntityId)> {
    super::super::shared::visible_constraint_glyphs(
        sketch_id,
        spatial_snap,
        SpatialSketch::smooth_constraints,
        |rel| {
            !rel.hidden
                && super::visibility::pair_glyph_shown(
                    sketch_id,
                    rel.spline,
                    rel.connected_curve,
                    st.constraint_visibility.applied.smooth_g2,
                    st,
                )
        },
        |rel| rel.id,
    )
}

impl super::SpatialLineToolState {
    pub(in crate::owner) fn preview_endpoint(&self) -> Option<[f64; 3]> {
        let (start, _, _) = self.first_point?;
        if let Some(len_mm) = super::super::pick::parse_leading_number(&self.length_text)
            && len_mm > 0.0
        {
            let len_cm = len_mm * 0.1;
            let angle_deg =
                super::super::pick::parse_leading_number(&self.second_text).unwrap_or(0.0);
            let (u, v) = super::super::overlay::plane_basis(self.plane_index);
            let rad = angle_deg.to_radians();
            let dir = [
                u[0] * rad.cos() + v[0] * rad.sin(),
                u[1] * rad.cos() + v[1] * rad.sin(),
                u[2] * rad.cos() + v[2] * rad.sin(),
            ];
            return Some([
                start[0] + dir[0] * len_cm,
                start[1] + dir[1] * len_cm,
                start[2] + dir[2] * len_cm,
            ]);
        }
        self.hover_point
    }
}
