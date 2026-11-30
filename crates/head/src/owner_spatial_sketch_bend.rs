// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch Bend tool state, corner filleting, and radius/axis hit helpers.
use super::pick::{parse_leading_number, ray_distance_to_point};
use super::*;
use oblikovati_gui::GuiSpatialLastCommand;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialAxis, SpatialSketch, SpatialSketchArc, SpatialSketchAxisConstraint,
        SpatialSketchPoint, SpatialSketchRadiusAnnotation, compute_corner_bend,
    },
};

pub(in crate::owner) struct SpatialBendToolState {
    pub active: bool,
    pub radius_text: String,
    pub equal: bool,
    pub placed_in_session: usize,
    pub selected_annotation: Option<(DocumentSketchId, SketchEntityId)>,
    pub selected_axis_constraint: Option<(DocumentSketchId, SketchEntityId)>,
}

impl Default for SpatialBendToolState {
    fn default() -> Self {
        Self {
            active: false,
            radius_text: "5.000 mm".into(),
            equal: true,
            placed_in_session: 0,
            selected_annotation: None,
            selected_axis_constraint: None,
        }
    }
}

impl SpatialBendToolState {
    pub(in crate::owner) fn reset_for_sketch(&mut self) {
        self.active = false;
        self.radius_text = "5.000 mm".into();
        self.equal = true;
        self.placed_in_session = 0;
        self.clear_selection();
    }

    pub(in crate::owner) fn clear_selection(&mut self) {
        self.selected_annotation = None;
        self.selected_axis_constraint = None;
    }

    pub(in crate::owner) fn radius_mm(&self) -> f64 {
        parse_leading_number(&self.radius_text)
            .filter(|v| *v > 0.0)
            .unwrap_or(5.0)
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
    pub(in crate::owner) fn start_spatial_bend(&mut self) -> bool {
        let st = &mut self.create_features.spatial_sketch.line;
        st.active = false;
        st.arc.mode = None;
        st.arc.points.clear();
        st.arc.clear_selection();
        st.clear_pending_input();
        st.selected_line = None;
        st.reposition_preview = false;
        st.selected_constraint = None;
        st.coincident_error = false;
        st.candidates.clear();
        st.pick_cue = None;
        st.bend.clear_selection();
        st.bend.active = true;
        st.bend.radius_text = "5.000 mm".into();
        st.bend.placed_in_session = 0;
        st.last_command_was_line = false;
        st.arc.last_command = GuiSpatialLastCommand::Bend;
        true
    }

    pub(in crate::owner) fn close_spatial_bend(&mut self) -> bool {
        let st = &mut self.create_features.spatial_sketch.line;
        let was_active = st.bend.active;
        st.bend.active = false;
        st.bend.placed_in_session = 0;
        was_active
    }

    pub(in crate::owner) fn pick_spatial_bend_corner(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        ray: [[f64; 3]; 2],
        tol: f64,
    ) -> Result<bool, String> {
        let corner_match = {
            let session = self
                .files
                .workspace()
                .session(document)
                .map_err(|cause| cause.to_string())?;
            let Some(spatial) = session.snapshot().sketches.spatial(sketch_id) else {
                return Ok(false);
            };
            find_corner_near_ray(spatial, ray, tol.max(0.55))
        };
        let Some((corner_id, line_a_id, line_b_id)) = corner_match else {
            return Ok(false);
        };
        let radius_mm = self.create_features.spatial_sketch.line.bend.radius_mm();
        let radius_cm = radius_mm * 0.1;
        let equal_linked = self.create_features.spatial_sketch.line.bend.equal
            && self
                .create_features
                .spatial_sketch
                .line
                .bend
                .placed_in_session
                > 0;

        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("3D Bend", |snapshot, ids| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let corner_pos = current
                    .point(corner_id)
                    .ok_or("bend corner point not found")?
                    .position;
                let line_a = current.line(line_a_id).ok_or("bend first line not found")?;
                let line_b = current
                    .line(line_b_id)
                    .ok_or("bend second line not found")?;
                let other_a_id = other_endpoint(line_a.endpoints, corner_id)
                    .ok_or("bend first line missing corner")?;
                let other_b_id = other_endpoint(line_b.endpoints, corner_id)
                    .ok_or("bend second line missing corner")?;
                let other_a_pos = current
                    .point(other_a_id)
                    .ok_or("bend first far point not found")?
                    .position;
                let other_b_pos = current
                    .point(other_b_id)
                    .ok_or("bend second far point not found")?
                    .position;
                let computed =
                    compute_corner_bend(corner_pos, other_a_pos, other_b_pos, radius_cm)?;

                let ta_id = ids
                    .allocate_sketch_entity()
                    .map_err(|cause| cause.to_string())?;
                let tb_id = ids
                    .allocate_sketch_entity()
                    .map_err(|cause| cause.to_string())?;
                let center_id = ids
                    .allocate_sketch_entity()
                    .map_err(|cause| cause.to_string())?;
                let arc_id = ids
                    .allocate_sketch_entity()
                    .map_err(|cause| cause.to_string())?;
                let ann_id = ids
                    .allocate_sketch_entity()
                    .map_err(|cause| cause.to_string())?;

                let mut points = current.points().to_vec();
                let mut lines = current.lines().to_vec();
                let mut arcs = current.arcs().to_vec();
                let mut radius_annotations = current.radius_annotations().to_vec();

                for line in &mut lines {
                    if line.id == line_a_id {
                        replace_endpoint(&mut line.endpoints, corner_id, ta_id);
                    } else if line.id == line_b_id {
                        replace_endpoint(&mut line.endpoints, corner_id, tb_id);
                    }
                }
                let corner_still_used = lines.iter().any(|l| l.endpoints.contains(&corner_id))
                    || arcs.iter().any(|a| {
                        a.center == corner_id || a.start == corner_id || a.end == corner_id
                    })
                    || current.center_points().contains(&corner_id)
                    || current.constraints().iter().any(|c| c.point == corner_id);
                if !corner_still_used {
                    points.retain(|p| p.id != corner_id);
                }

                points.push(SpatialSketchPoint {
                    id: ta_id,
                    position: computed.tangent_a,
                });
                points.push(SpatialSketchPoint {
                    id: tb_id,
                    position: computed.tangent_b,
                });
                points.push(SpatialSketchPoint {
                    id: center_id,
                    position: computed.center,
                });
                arcs.push(SpatialSketchArc {
                    id: arc_id,
                    center: center_id,
                    start: ta_id,
                    end: tb_id,
                    normal: computed.normal,
                    radius: radius_cm,
                    sweep_radians: computed.sweep_radians,
                    construction: false,
                });
                radius_annotations.push(SpatialSketchRadiusAnnotation {
                    id: ann_id,
                    arc: arc_id,
                    radius_mm,
                    equal_linked,
                    text_position: computed.text_position,
                });

                let updated = SpatialSketch::with_all_geometry(
                    current.id(),
                    current.name().map(str::to_owned),
                    points,
                    lines,
                    arcs,
                    current.center_points().to_vec(),
                    current.helices().to_vec(),
                    current.constraints().to_vec(),
                    current.axis_constraints().to_vec(),
                    current.length_annotations().to_vec(),
                    radius_annotations,
                    current.visible(),
                )?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;

        self.create_features
            .spatial_sketch
            .line
            .bend
            .placed_in_session += 1;
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    pub(in crate::owner) fn delete_selected_spatial_entity(
        &mut self,
        document: u64,
    ) -> Result<bool, String> {
        let st = &self.create_features.spatial_sketch.line;
        if let Some((sketch_id, curve_id)) = st.equation_curve.selected_curve {
            return self.delete_selected_equation_curve(document, sketch_id, curve_id);
        }
        let axis_sel = st.bend.selected_axis_constraint;
        let ann_sel = st.bend.selected_annotation;
        let cons_sel = st.selected_constraint;
        let arc_sel = st.arc.selected_arc;
        let line_sel = st.selected_line;
        let Some((sketch_id, target_kind, target_id)) = axis_sel
            .map(|(s, id)| (s, 0u8, id))
            .or_else(|| cons_sel.map(|(s, id)| (s, 1u8, id)))
            .or_else(|| ann_sel.map(|(s, id)| (s, 2u8, id)))
            .or_else(|| arc_sel.map(|(s, id)| (s, 3u8, id)))
            .or_else(|| line_sel.map(|(s, id)| (s, 4u8, id)))
        else {
            return Ok(false);
        };
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Delete", |snapshot, _| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let mut lines = current.lines().to_vec();
                let mut arcs = current.arcs().to_vec();
                let mut constraints = current.constraints().to_vec();
                let mut axis_constraints = current.axis_constraints().to_vec();
                let mut length_annotations = current.length_annotations().to_vec();
                let mut radius_annotations = current.radius_annotations().to_vec();
                match target_kind {
                    0 => axis_constraints.retain(|c| c.id != target_id),
                    1 => constraints.retain(|c| c.id != target_id),
                    2 => radius_annotations.retain(|a| a.id != target_id),
                    3 => {
                        arcs.retain(|a| a.id != target_id);
                        radius_annotations.retain(|a| a.arc != target_id);
                    }
                    _ => {
                        lines.retain(|l| l.id != target_id);
                        constraints.retain(|c| c.curve != target_id);
                        axis_constraints.retain(|c| c.line != target_id);
                        length_annotations.retain(|a| a.line != target_id);
                    }
                }
                let updated = SpatialSketch::with_all_geometry(
                    current.id(),
                    current.name().map(str::to_owned),
                    current.points().to_vec(),
                    lines,
                    arcs,
                    current.center_points().to_vec(),
                    current.helices().to_vec(),
                    constraints,
                    axis_constraints,
                    length_annotations,
                    radius_annotations,
                    current.visible(),
                )?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        let st = &mut self.create_features.spatial_sketch.line;
        st.selected_line = None;
        st.selected_constraint = None;
        st.reposition_preview = false;
        st.arc.clear_selection();
        st.bend.clear_selection();
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }
}

fn find_corner_near_ray(
    spatial: &SpatialSketch,
    ray: [[f64; 3]; 2],
    tol: f64,
) -> Option<(SketchEntityId, SketchEntityId, SketchEntityId)> {
    let mut best: Option<(f64, SketchEntityId, SketchEntityId, SketchEntityId)> = None;
    for pt in spatial.points() {
        let dist = ray_distance_to_point(ray, pt.position);
        if dist > tol {
            continue;
        }
        let connected: Vec<SketchEntityId> = spatial
            .lines()
            .iter()
            .filter(|line| line.endpoints.contains(&pt.id))
            .map(|line| line.id)
            .collect();
        if connected.len() >= 2 && best.is_none_or(|(d, ..)| dist < d) {
            best = Some((dist, pt.id, connected[0], connected[1]));
        }
    }
    best.map(|(_, pt, a, b)| (pt, a, b))
}

fn other_endpoint(
    endpoints: [SketchEntityId; 2],
    corner: SketchEntityId,
) -> Option<SketchEntityId> {
    if endpoints[0] == corner {
        Some(endpoints[1])
    } else if endpoints[1] == corner {
        Some(endpoints[0])
    } else {
        None
    }
}

fn replace_endpoint(endpoints: &mut [SketchEntityId; 2], old: SketchEntityId, new: SketchEntityId) {
    if endpoints[0] == old {
        endpoints[0] = new;
    } else if endpoints[1] == old {
        endpoints[1] = new;
    }
}

/// Leader segment `(arc_midpoint, text_position)` for a 3D bend radius annotation.
pub(in crate::owner) fn bend_leader_segment(
    sketch: &SpatialSketch,
    ann: &SpatialSketchRadiusAnnotation,
) -> Option<([f64; 3], [f64; 3])> {
    let arc = sketch.arc(ann.arc)?;
    let (center, start, _) = sketch.arc_points(arc)?;
    let mid = arc.point_at_fraction(center, start, 0.5);
    Some((mid, ann.text_position))
}

/// Unobstructed 3D glyph position beside an axis-aligned spatial sketch line.
pub(in crate::owner) fn axis_glyph_position(
    sketch: &SpatialSketch,
    axis: &SpatialSketchAxisConstraint,
) -> Option<[f64; 3]> {
    let line = sketch.line(axis.line)?;
    let (a, b) = sketch.line_endpoints(line)?;
    let mid = [
        (a[0] + b[0]) * 0.5,
        (a[1] + b[1]) * 0.5,
        (a[2] + b[2]) * 0.5,
    ];
    let offset = match axis.axis {
        SpatialAxis::X => [0.0, -0.55, 0.0],
        SpatialAxis::Y => [0.55, 0.0, 0.0],
        SpatialAxis::Z => [0.55, 0.0, 0.0],
        SpatialAxis::Xy | SpatialAxis::Yz | SpatialAxis::Xz => [0.0, 0.35, 0.0],
    };
    Some([mid[0] + offset[0], mid[1] + offset[1], mid[2] + offset[2]])
}

/// Test whether a viewport ray hits a bend radius annotation.
/// Returns `Some(true)` for text hit, `Some(false)` for leader hit, or `None`.
pub(in crate::owner) fn ray_hits_bend_annotation(
    ray: [[f64; 3]; 2],
    sketch: &SpatialSketch,
    ann: &SpatialSketchRadiusAnnotation,
    tol: f64,
) -> Option<bool> {
    if ray_distance_to_point(ray, ann.text_position) <= tol.min(0.32) {
        return Some(true);
    }
    let (mid, text_pos) = bend_leader_segment(sketch, ann)?;
    let leader_start = [
        mid[0] + (text_pos[0] - mid[0]) * 0.35,
        mid[1] + (text_pos[1] - mid[1]) * 0.35,
        mid[2] + (text_pos[2] - mid[2]) * 0.35,
    ];
    if super::owner_sweep::ray_hits_segment(ray, [leader_start, text_pos], tol.min(0.22)) {
        return Some(false);
    }
    None
}

/// Test whether a viewport ray hits a visible axis-alignment constraint glyph.
pub(in crate::owner) fn ray_hits_axis_constraint(
    ray: [[f64; 3]; 2],
    sketch: &SpatialSketch,
    axis: &SpatialSketchAxisConstraint,
    tol: f64,
) -> bool {
    if axis.hidden {
        return false;
    }
    axis_glyph_position(sketch, axis)
        .is_some_and(|pos| ray_distance_to_point(ray, pos) <= tol.max(0.35))
}
