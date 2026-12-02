// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch Tangent constraint tool, highlight helpers, and glyph overlay.
use super::line::SpatialLineToolState;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialSketch, SpatialSketchTangentConstraint, align_line_tangent_to_spline_endpoint,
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

impl_desktop_owner! {
    pub(in crate::owner) fn start_spatial_tangent(&mut self) -> bool {
        let st = self.reset_spatial_tool_state();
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
            let Some(sid) = self.query_spatial_sketch(document, sketch_id, |s| {
                super::shared::pick_spatial_spline_by_ray(s, ray, tol)
            })?
            else {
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
        let Some(line_id) = self.query_spatial_sketch(document, sketch_id, |s| {
            super::shared::pick_connected_line_for_spline(s, spline_id, ray, tol)
        })?
        else {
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
        self.update_spatial_sketch(document, sketch_id, "3D Tangent", |current, ids| {
            let spline = current
                .spline(spline_id)
                .ok_or_else(|| format!("spline {spline_id:?}: not found"))?;
            let line = current
                .line(line_id)
                .ok_or_else(|| format!("line {line_id:?}: not found"))?;
            let conn = super::shared::resolve_spline_line_connection(&current, spline, line)
                .ok_or_else(|| {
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
                super::shared::update_point_position(&mut points, adj_id, new_cv);
            } else {
                let tan_dir = spline_endpoint_tangent(&positions, conn.at_spline_end)?;
                let new_free = align_line_tangent_to_spline_endpoint(
                    conn.shared_pos,
                    conn.free_pos,
                    tan_dir,
                )?;
                super::shared::update_point_position(&mut points, conn.free_point_id, new_free);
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
            current.with_points_and_tangent_constraints(points, tangent)
        })?;
        self.part_scenes.invalidate_presentation();
        Ok(())
    }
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
    super::shared::visible_constraint_glyphs(
        sketch_id,
        spatial_snap,
        SpatialSketch::tangent_constraints,
        |c| is_tangent_glyph_shown(sketch_id, c, st),
        |c| c.id,
    )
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
        let Some([x, y, z]) = tangent_glyph_position(sketch, rel) else {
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
        super::shared::push_datum_glyph_segments(
            axes,
            &[
                ([x - 0.14, y - 0.08, z], [x + 0.14, y + 0.08, z]),
                ([x - 0.10, y + 0.06, z], [x + 0.06, y + 0.14, z]),
            ],
            color,
            2.2,
        );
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
    let conn = super::shared::resolve_spline_line_connection(sketch, spline, line)?;
    Some([
        conn.shared_pos[0],
        conn.shared_pos[1] + 0.30,
        conn.shared_pos[2],
    ])
}
