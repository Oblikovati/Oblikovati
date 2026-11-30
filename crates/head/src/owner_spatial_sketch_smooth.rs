// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch Smooth (G2) curvature-continuity constraint tool.
use super::super::parallel::reset_constraint_tools;
use super::super::*;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialSketch, SpatialSketchControlVertexSpline, SpatialSketchLine,
        SpatialSketchSmoothConstraint, align_spline_cv_smooth_g2,
    },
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

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn start_spatial_smooth(&mut self) -> bool {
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
            let picked = {
                let session = self
                    .files
                    .workspace()
                    .session(document)
                    .map_err(|cause| cause.to_string())?;
                let Some(spatial) = session.snapshot().sketches.spatial(sketch_id) else {
                    return Ok(false);
                };
                spatial.splines().iter().find_map(|spline| {
                    super::super::spline::ray_hits_spline(ray, spatial, spline, tol)
                        .map(|_| spline.id)
                })
            };
            let Some(sid) = picked else {
                return Ok(false);
            };
            self.create_features.spatial_sketch.line.smooth.first_spline = Some((sketch_id, sid));
            return Ok(true);
        };
        if first_sketch != sketch_id {
            return Ok(true);
        }
        let picked_line = {
            let session = self
                .files
                .workspace()
                .session(document)
                .map_err(|cause| cause.to_string())?;
            let Some(spatial) = session.snapshot().sketches.spatial(sketch_id) else {
                return Ok(false);
            };
            pick_connected_line(spatial, spline_id, ray, tol)
        };
        let Some(line_id) = picked_line else {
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
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("3D Smooth (G2)", |snapshot, ids| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let spline = current
                    .spline(spline_id)
                    .ok_or_else(|| format!("spline {spline_id:?}: not found"))?;
                let line = current
                    .line(line_id)
                    .ok_or_else(|| format!("line {line_id:?}: not found"))?;
                let (at_end, line_dir) = resolve_spline_line_tangent(&current, spline, line)
                    .ok_or_else(|| {
                        format!("line {line_id:?}: not connected to spline {spline_id:?}")
                    })?;
                let positions = current
                    .spline_control_positions(spline)
                    .ok_or_else(|| format!("spline {spline_id:?}: missing control vertices"))?;
                let aligned =
                    align_spline_cv_smooth_g2(&positions, at_end, line_dir, [0.0, 0.0, 0.0])?;
                let mut points = current.points().to_vec();
                for (&vid, pos) in spline.control_vertices.iter().zip(aligned) {
                    if let Some(slot) = points.iter_mut().find(|p| p.id == vid) {
                        slot.position = pos;
                    }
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
                let updated = current.with_points_and_smooth_constraints(points, smooth)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        self.part_scenes.invalidate_presentation();
        Ok(())
    }
}

pub(in crate::owner) fn visible_smooth_glyphs(
    sketch_id: DocumentSketchId,
    st: &super::SpatialLineToolState,
    spatial_snap: Option<&SpatialSketch>,
) -> Vec<(DocumentSketchId, SketchEntityId)> {
    let Some(sketch) = spatial_snap else {
        return Vec::new();
    };
    sketch
        .smooth_constraints()
        .iter()
        .filter(|rel| {
            !rel.hidden
                && super::visibility::pair_glyph_shown(
                    sketch_id,
                    rel.spline,
                    rel.connected_curve,
                    st.constraint_visibility.applied.smooth_g2,
                    st,
                )
        })
        .map(|rel| (sketch_id, rel.id))
        .collect()
}

fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

fn resolve_spline_line_tangent(
    spatial: &SpatialSketch,
    spline: &SpatialSketchControlVertexSpline,
    line: &SpatialSketchLine,
) -> Option<(bool, [f64; 3])> {
    let start_id = *spline.control_vertices.first()?;
    let end_id = *spline.control_vertices.last()?;
    let start_pos = spatial.point(start_id)?.position;
    let end_pos = spatial.point(end_id)?.position;
    let [la, lb] = line.endpoints;
    let pa = spatial.point(la)?.position;
    let pb = spatial.point(lb)?.position;
    const TOL: f64 = 1e-4;
    if la == end_id || dist3(pa, end_pos) <= TOL {
        return Some((
            true,
            [end_pos[0] - pb[0], end_pos[1] - pb[1], end_pos[2] - pb[2]],
        ));
    }
    if lb == end_id || dist3(pb, end_pos) <= TOL {
        return Some((
            true,
            [end_pos[0] - pa[0], end_pos[1] - pa[1], end_pos[2] - pa[2]],
        ));
    }
    if la == start_id || dist3(pa, start_pos) <= TOL {
        return Some((
            false,
            [
                start_pos[0] - pb[0],
                start_pos[1] - pb[1],
                start_pos[2] - pb[2],
            ],
        ));
    }
    if lb == start_id || dist3(pb, start_pos) <= TOL {
        return Some((
            false,
            [
                start_pos[0] - pa[0],
                start_pos[1] - pa[1],
                start_pos[2] - pa[2],
            ],
        ));
    }
    None
}

fn pick_connected_line(
    spatial: &SpatialSketch,
    spline_id: SketchEntityId,
    ray: [[f64; 3]; 2],
    tol: f64,
) -> Option<SketchEntityId> {
    let spline = spatial.spline(spline_id)?;
    spatial.lines().iter().find_map(|line| {
        resolve_spline_line_tangent(spatial, spline, line)?;
        let (a, b) = spatial.line_endpoints(line)?;
        super::super::owner_sweep::ray_hits_segment(ray, [a, b], tol).then_some(line.id)
    })
}

impl super::SpatialLineToolState {
    pub(in crate::owner) fn has_ready_selection(&self) -> bool {
        self.selected_line.is_some()
            || self.selected_constraint.is_some()
            || self.arc.selected_arc.is_some()
            || self.arc.selected_point.is_some()
            || self.spline.has_selection()
            || self.include_geometry.selected_curve.is_some()
            || self.equation_curve.selected_curve.is_some()
            || self.helix.has_selection()
            || self.bend.selected_annotation.is_some()
            || self.bend.selected_axis_constraint.is_some()
    }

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
