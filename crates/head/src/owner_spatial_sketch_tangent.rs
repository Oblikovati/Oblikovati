// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch Tangent constraint tool, highlight helpers, and glyph overlay.
use super::line::SpatialLineToolState;
use super::parallel::reset_constraint_tools;
use super::*;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialSketch, SpatialSketchControlVertexSpline, SpatialSketchLine,
        SpatialSketchTangentConstraint, align_line_tangent_to_spline_endpoint,
        align_spline_cv_tangent_to_line, spline_endpoint_tangent,
    },
    theme::Rgba,
};
use oblikovati_viewport::ViewportDatumAxis;

pub(in crate::owner) const TANGENT_FIRST_PROMPT: &str = "Select spline";
pub(in crate::owner) const TANGENT_SECOND_PROMPT: &str = "Select connected curve";

const TANGENT_RED: Rgba = Rgba {
    r: 0.92,
    g: 0.24,
    b: 0.24,
    a: 1.0,
};
const TANGENT_NEUTRAL: Rgba = Rgba {
    r: 0.92,
    g: 0.94,
    b: 0.96,
    a: 1.0,
};

#[derive(Default)]
pub(in crate::owner) struct SpatialTangentToolState {
    pub active: bool,
    pub first_spline: Option<(DocumentSketchId, SketchEntityId)>,
    pub canceled_spline: Option<(DocumentSketchId, SketchEntityId)>,
}

impl SpatialTangentToolState {
    pub(in crate::owner) fn reset_for_sketch(&mut self) {
        self.active = false;
        self.first_spline = None;
        self.canceled_spline = None;
    }

    pub(in crate::owner) fn cancel_escape(&mut self) {
        if let Some(first) = self.first_spline.take() {
            self.canceled_spline = Some(first);
        }
        self.active = false;
    }

    pub(in crate::owner) fn status_prompt(&self) -> Option<&'static str> {
        if !self.active {
            return None;
        }
        Some(if self.first_spline.is_some() {
            TANGENT_SECOND_PROMPT
        } else {
            TANGENT_FIRST_PROMPT
        })
    }
}

impl Default for SpatialLineToolState {
    fn default() -> Self {
        Self {
            active: false,
            point: super::point::SpatialPointToolState::default(),
            arc: super::arc::SpatialArcToolState::default(),
            bend: super::bend::SpatialBendToolState::default(),
            coincident: super::coincident::SpatialCoincidentToolState::default(),
            colinear: super::colinear::SpatialColinearToolState::default(),
            equal: super::equal::SpatialEqualToolState::default(),
            fix: super::fix::SpatialFixToolState::default(),
            parallel: super::parallel::SpatialParallelToolState::default(),
            perpendicular: super::perpendicular::SpatialPerpendicularToolState::default(),
            tangent: SpatialTangentToolState::default(),
            on_face: super::line::on_face::SpatialOnFaceToolState::default(),
            trim: super::trim::SpatialTrimToolState::default(),
            extend: super::extend::SpatialExtendToolState::default(),
            split: super::split::SpatialSplitToolState::default(),
            mirror: super::mirror::SpatialMirrorToolState::default(),
            dimension: super::dimension::SpatialDimensionToolState::default(),
            spline: super::spline::SpatialSplineToolState::default(),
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
            hud_pixel: [420, 320],
        }
    }
}

pub(in crate::owner) fn intersect_ray_with_xy_or_fallback(
    [origin, dir]: [[f64; 3]; 2],
) -> [f64; 3] {
    if dir[2].abs() > 1e-6 {
        let t = -origin[2] / dir[2];
        if t.is_finite() {
            return [origin[0] + t * dir[0], origin[1] + t * dir[1], 0.0];
        }
    }
    if dir[1].abs() > 1e-6 {
        let t = -origin[1] / dir[1];
        if t.is_finite() {
            return [origin[0] + t * dir[0], 0.0, origin[2] + t * dir[2]];
        }
    }
    [origin[0], origin[1], origin[2]]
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
    pub(in crate::owner) fn start_spatial_tangent(&mut self) -> bool {
        let st = &mut self.create_features.spatial_sketch.line;
        st.active = false;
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
        st.tangent.active = true;
        st.tangent.first_spline = None;
        st.tangent.canceled_spline = None;
        true
    }

    pub(in crate::owner) fn pick_spatial_tangent(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        ray: [[f64; 3]; 2],
        tol: f64,
    ) -> Result<bool, String> {
        let first_spline = self
            .create_features
            .spatial_sketch
            .line
            .tangent
            .first_spline;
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
                pick_tangent_spline(spatial, ray, tol)
            };
            let Some(sid) = picked else {
                return Ok(false);
            };
            let tangent = &mut self.create_features.spatial_sketch.line.tangent;
            tangent.first_spline = Some((sketch_id, sid));
            tangent.canceled_spline = None;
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
        self.apply_spatial_tangent_spline_line(document, sketch_id, spline_id, line_id)?;
        let tangent = &mut self.create_features.spatial_sketch.line.tangent;
        tangent.first_spline = None;
        tangent.canceled_spline = None;
        Ok(true)
    }

    fn apply_spatial_tangent_spline_line(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        spline_id: SketchEntityId,
        line_id: SketchEntityId,
    ) -> Result<(), String> {
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("3D Tangent", |snapshot, ids| {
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
                let conn =
                    resolve_spline_line_connection(&current, spline, line).ok_or_else(|| {
                        format!("line {line_id:?}: not connected to spline {spline_id:?}")
                    })?;
                let positions = current
                    .spline_control_positions(spline)
                    .ok_or_else(|| format!("spline {spline_id:?}: missing control vertices"))?;
                let mut points = current.points().to_vec();
                if current.is_entity_fixed(line_id) && !current.is_entity_fixed(spline_id) {
                    let line_dir = [
                        conn.free_pos[0] - conn.shared_pos[0],
                        conn.free_pos[1] - conn.shared_pos[1],
                        conn.free_pos[2] - conn.shared_pos[2],
                    ];
                    let adj_id = if conn.at_spline_end {
                        spline.control_vertices[spline.control_vertices.len() - 2]
                    } else {
                        spline.control_vertices[1]
                    };
                    let adj_pos = current
                        .point(adj_id)
                        .ok_or_else(|| format!("point {adj_id:?}: not found"))?
                        .position;
                    let new_cv =
                        align_spline_cv_tangent_to_line(conn.shared_pos, adj_pos, line_dir)?;
                    if let Some(slot) = points.iter_mut().find(|p| p.id == adj_id) {
                        slot.position = new_cv;
                    }
                } else {
                    let tan_dir = spline_endpoint_tangent(&positions, conn.at_spline_end)?;
                    let new_free = align_line_tangent_to_spline_endpoint(
                        conn.shared_pos,
                        conn.free_pos,
                        tan_dir,
                    )?;
                    if let Some(slot) = points.iter_mut().find(|p| p.id == conn.free_point_id) {
                        slot.position = new_free;
                    }
                }
                let mut tangent = current.tangent_constraints().to_vec();
                if !tangent
                    .iter()
                    .any(|c| c.spline == spline_id && c.connected_curve == line_id)
                {
                    let cid = ids
                        .allocate_sketch_entity()
                        .map_err(|cause| cause.to_string())?;
                    tangent.push(SpatialSketchTangentConstraint {
                        id: cid,
                        spline: spline_id,
                        connected_curve: line_id,
                        hidden: false,
                    });
                }
                let updated = current.with_points_and_tangent_constraints(points, tangent)?;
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

struct SplineLineConnection {
    at_spline_end: bool,
    shared_pos: [f64; 3],
    free_point_id: SketchEntityId,
    free_pos: [f64; 3],
}

fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

fn resolve_spline_line_connection(
    spatial: &SpatialSketch,
    spline: &SpatialSketchControlVertexSpline,
    line: &SpatialSketchLine,
) -> Option<SplineLineConnection> {
    let start_id = *spline.control_vertices.first()?;
    let end_id = *spline.control_vertices.last()?;
    let start_pos = spatial.point(start_id)?.position;
    let end_pos = spatial.point(end_id)?.position;
    let [la, lb] = line.endpoints;
    let pa = spatial.point(la)?.position;
    let pb = spatial.point(lb)?.position;
    const TOL: f64 = 1e-4;
    if la == end_id || dist3(pa, end_pos) <= TOL {
        return Some(SplineLineConnection {
            at_spline_end: true,
            shared_pos: end_pos,
            free_point_id: lb,
            free_pos: pb,
        });
    }
    if lb == end_id || dist3(pb, end_pos) <= TOL {
        return Some(SplineLineConnection {
            at_spline_end: true,
            shared_pos: end_pos,
            free_point_id: la,
            free_pos: pa,
        });
    }
    if la == start_id || dist3(pa, start_pos) <= TOL {
        return Some(SplineLineConnection {
            at_spline_end: false,
            shared_pos: start_pos,
            free_point_id: lb,
            free_pos: pb,
        });
    }
    if lb == start_id || dist3(pb, start_pos) <= TOL {
        return Some(SplineLineConnection {
            at_spline_end: false,
            shared_pos: start_pos,
            free_point_id: la,
            free_pos: pa,
        });
    }
    None
}

fn pick_tangent_spline(
    spatial: &SpatialSketch,
    ray: [[f64; 3]; 2],
    tol: f64,
) -> Option<SketchEntityId> {
    spatial.splines().iter().find_map(|spline| {
        super::spline::ray_hits_spline(ray, spatial, spline, tol).map(|_| spline.id)
    })
}

fn pick_connected_line(
    spatial: &SpatialSketch,
    spline_id: SketchEntityId,
    ray: [[f64; 3]; 2],
    tol: f64,
) -> Option<SketchEntityId> {
    let spline = spatial.spline(spline_id)?;
    spatial.lines().iter().find_map(|line| {
        resolve_spline_line_connection(spatial, spline, line)?;
        let (a, b) = spatial.line_endpoints(line)?;
        super::owner_sweep::ray_hits_segment(ray, [a, b], tol).then_some(line.id)
    })
}

pub(in crate::owner) fn is_spline_highlighted_blue_by_tangent(
    sketch: &SpatialSketch,
    spline_id: SketchEntityId,
    state: &SpatialLineToolState,
) -> bool {
    state.tangent.first_spline == Some((sketch.id(), spline_id))
}

pub(in crate::owner) fn is_spline_highlighted_green_by_tangent(
    sketch: &SpatialSketch,
    spline_id: SketchEntityId,
    state: &SpatialLineToolState,
) -> bool {
    state.tangent.canceled_spline == Some((sketch.id(), spline_id))
}

pub(in crate::owner) fn visible_tangent_glyphs(
    sketch_id: DocumentSketchId,
    st: &SpatialLineToolState,
    spatial_snap: Option<&SpatialSketch>,
) -> Vec<(DocumentSketchId, SketchEntityId)> {
    let Some(sketch) = spatial_snap else {
        return Vec::new();
    };
    sketch
        .tangent_constraints()
        .iter()
        .filter(|c| is_tangent_glyph_shown(sketch_id, c, st))
        .map(|c| (sketch_id, c.id))
        .collect()
}

pub(in crate::owner) fn append_tangent_glyphs(
    axes: &mut Vec<ViewportDatumAxis>,
    sketch: &SpatialSketch,
    state: &SpatialLineToolState,
    active_spatial: Option<DocumentSketchId>,
) {
    if active_spatial != Some(sketch.id()) {
        return;
    }
    for rel in sketch.tangent_constraints() {
        if !is_tangent_glyph_shown(sketch.id(), rel, state) {
            continue;
        }
        let Some(pos) = tangent_glyph_position(sketch, rel) else {
            continue;
        };
        let is_active_pick = state.fix.show_constraints_pick
            && (state.spline.selected_spline == Some((sketch.id(), rel.spline))
                || state.selected_line == Some((sketch.id(), rel.connected_curve)));
        let color = if is_active_pick {
            TANGENT_RED
        } else {
            TANGENT_NEUTRAL
        };
        push_tangent_glyph(axes, pos, color);
    }
}

fn is_tangent_glyph_shown(
    sketch_id: DocumentSketchId,
    rel: &SpatialSketchTangentConstraint,
    state: &SpatialLineToolState,
) -> bool {
    !rel.hidden
        && super::line::visibility::pair_glyph_shown(
            sketch_id,
            rel.spline,
            rel.connected_curve,
            state.constraint_visibility.applied.tangent,
            state,
        )
}

fn tangent_glyph_position(
    sketch: &SpatialSketch,
    rel: &SpatialSketchTangentConstraint,
) -> Option<[f64; 3]> {
    let spline = sketch.spline(rel.spline)?;
    let line = sketch.line(rel.connected_curve)?;
    let conn = resolve_spline_line_connection(sketch, spline, line)?;
    Some([
        conn.shared_pos[0],
        conn.shared_pos[1] + 0.30,
        conn.shared_pos[2],
    ])
}

fn push_tangent_glyph(axes: &mut Vec<ViewportDatumAxis>, center: [f64; 3], color: Rgba) {
    let [x, y, z] = center;
    let segments = [
        ([x - 0.14, y - 0.08, z], [x + 0.14, y + 0.08, z]),
        ([x - 0.10, y + 0.06, z], [x + 0.06, y + 0.14, z]),
    ];
    for (a, b) in segments {
        let item = ViewportDatumAxis {
            endpoints: [a, b],
            color: color.clone(),
            width: 2.2,
            selected: false,
        };
        if item.validate().is_ok() {
            axes.push(item);
        }
    }
}
