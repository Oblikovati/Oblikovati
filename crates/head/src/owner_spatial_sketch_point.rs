// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch Point placement, XYZ coordinate entry, Center Point mode, and markers.
use super::parallel::reset_constraint_tools;
use super::pick::{
    numeric_key_char, parse_leading_number, ray_distance_to_point, resolve_line_pick,
};
use super::*;
use oblikovati_gui::{GuiSpatialLastCommand, GuiSpatialPointState};
use oblikovati_model::{
    document_sketch::DocumentSketchId, sketch::SketchEntityId, spatial_sketch::SpatialSketchPoint,
    theme::Rgba,
};
use oblikovati_viewport::{ViewportDatumAxis, ViewportModifiers, ViewportPhysicalKey};

/// Active 3D Sketch Point placement and Center Point switch state.
#[derive(Default)]
pub(in crate::owner) struct SpatialPointToolState {
    pub active: bool,
    pub center_point_mode: bool,
    pub coords_visible: bool,
    pub coord_focus: u8,
    pub coord_text: [String; 3],
    pub coord_locked: [bool; 3],
    pub coord_values_mm: [f64; 3],
}

impl SpatialPointToolState {
    pub(in crate::owner) fn reset_for_sketch(&mut self) {
        self.active = false;
        self.center_point_mode = false;
        self.clear_coords();
    }

    pub(in crate::owner) fn clear_coords(&mut self) {
        self.coords_visible = false;
        self.coord_focus = 0;
        self.coord_text = [String::new(), String::new(), String::new()];
        self.coord_locked = [false; 3];
        self.coord_values_mm = [0.0; 3];
    }

    pub(in crate::owner) fn seed_coords_from_cm(&mut self, pos_cm: [f64; 3]) {
        self.coords_visible = true;
        self.coord_focus = 0;
        self.coord_text = [String::new(), String::new(), String::new()];
        self.coord_locked = [false; 3];
        self.coord_values_mm = [pos_cm[0] * 10.0, pos_cm[1] * 10.0, pos_cm[2] * 10.0];
    }

    pub(in crate::owner) fn update_hover(&mut self, pos_cm: [f64; 3]) {
        if !(self.active && self.coords_visible) {
            return;
        }
        for (i, &coord) in pos_cm.iter().enumerate() {
            if !self.coord_locked[i] && self.coord_text[i].is_empty() {
                self.coord_values_mm[i] = coord * 10.0;
            }
        }
    }

    pub(in crate::owner) fn gui_state(&self) -> GuiSpatialPointState {
        GuiSpatialPointState {
            active: self.active,
            center_point_mode: self.center_point_mode,
            coords_visible: self.coords_visible,
            coord_focus: self.coord_focus,
            coord_text: self.coord_text.clone(),
            coord_locked: self.coord_locked,
            coord_values_mm: self.coord_values_mm,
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
    pub(in crate::owner) fn start_spatial_point(&mut self) -> bool {
        let st = &mut self.create_features.spatial_sketch.line;
        st.active = false;
        st.arc.mode = None;
        st.arc.points.clear();
        st.arc.clear_selection();
        st.bend.active = false;
        st.bend.clear_selection();
        st.spline.clear_selection();
        reset_constraint_tools(st);
        st.clear_pending_input();
        st.selected_line = None;
        st.reposition_preview = false;
        st.selected_constraint = None;
        st.coincident_error = false;
        st.candidates.clear();
        st.pick_cue = None;
        st.point.active = true;
        st.point.clear_coords();
        st.last_command_was_line = false;
        st.arc.last_command = GuiSpatialLastCommand::Point;
        true
    }

    pub(in crate::owner) fn toggle_spatial_center_point_mode(
        &mut self,
        document: u64,
    ) -> Result<bool, String> {
        if self
            .create_features
            .spatial_sketch
            .line
            .arc
            .selected_point
            .is_some()
        {
            return self.toggle_selected_point_center_point(document);
        }
        let mode = &mut self
            .create_features
            .spatial_sketch
            .line
            .point
            .center_point_mode;
        *mode = !*mode;
        Ok(true)
    }

    pub(in crate::owner) fn place_spatial_point(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        ray: [[f64; 3]; 2],
        tol: f64,
    ) -> Result<bool, String> {
        let st = &self.create_features.spatial_sketch.line;
        let (snap, infer, plane_index, triad_origin) = (
            st.snap_object,
            st.infer_constraints,
            st.plane_index,
            st.triad_origin,
        );
        let (position, pick_cue) = {
            let session = self
                .files
                .workspace()
                .session(document)
                .map_err(|cause| cause.to_string())?;
            let eval = self.part_scenes.current(session).ok();
            let planes =
                eval.map(|e| e as &dyn oblikovati_model::feature::work_plane::WorkPlaneResolver);
            let snapshot = session.snapshot();
            let resolved = resolve_line_pick(
                snapshot,
                planes,
                sketch_id,
                ray,
                tol,
                snap,
                infer,
                plane_index,
                triad_origin,
            );
            let cue = resolved
                .pick_cue
                .or_else(|| active_point_cue(snapshot, sketch_id, ray, tol));
            (resolved.position, cue)
        };
        let _ = self.commit_spatial_point(document, sketch_id, position)?;
        let st = &mut self.create_features.spatial_sketch.line;
        st.triad_origin = position;
        st.pick_cue = pick_cue;
        if st.dynamic_input_enabled {
            st.point.seed_coords_from_cm(position);
        } else {
            st.point.clear_coords();
        }
        Ok(true)
    }

    pub(in crate::owner) fn commit_spatial_point(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        position: [f64; 3],
    ) -> Result<SketchEntityId, String> {
        let is_center = self
            .create_features
            .spatial_sketch
            .line
            .point
            .center_point_mode;
        let point_id = self
            .files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("3D Point", |snapshot, ids| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let mut points = current.points().to_vec();
                let arcs = current.arcs().to_vec();
                let mut center_points = current.center_points().to_vec();
                let id = ids
                    .allocate_sketch_entity()
                    .map_err(|cause| cause.to_string())?;
                points.push(SpatialSketchPoint { id, position });
                if is_center {
                    center_points.push(id);
                }
                let updated = current.with_arcs_and_points(points, arcs, center_points)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())?;
                Ok::<_, String>(id)
            })
            .map_err(|cause| cause.to_string())?;
        self.part_scenes.invalidate_presentation();
        Ok(point_id)
    }

    pub(in crate::owner) fn handle_spatial_point_key(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        key: ViewportPhysicalKey,
        modifiers: ViewportModifiers,
    ) -> Result<bool, String> {
        let st = &mut self.create_features.spatial_sketch.line;
        if !(st.point.active && st.point.coords_visible && st.dynamic_input_enabled) {
            return Ok(false);
        }
        let idx = (st.point.coord_focus as usize).min(2);
        if key == ViewportPhysicalKey::Tab {
            let val = parse_leading_number(&st.point.coord_text[idx])
                .unwrap_or(st.point.coord_values_mm[idx]);
            st.point.coord_values_mm[idx] = val;
            st.point.coord_text[idx] = format!("{val:.3} mm");
            st.point.coord_locked[idx] = true;
            st.point.coord_focus = ((idx + 1) % 3) as u8;
            return Ok(true);
        }
        if key == ViewportPhysicalKey::Enter {
            if let Some(val) = parse_leading_number(&st.point.coord_text[idx]) {
                st.point.coord_values_mm[idx] = val;
            }
            let mm = st.point.coord_values_mm;
            let pos_cm = [mm[0] * 0.1, mm[1] * 0.1, mm[2] * 0.1];
            let _ = self.commit_spatial_point(document, sketch_id, pos_cm)?;
            let st = &mut self.create_features.spatial_sketch.line;
            st.triad_origin = pos_cm;
            let reset_pos = st.hover_point.unwrap_or(pos_cm);
            st.point.seed_coords_from_cm(reset_pos);
            return Ok(true);
        }
        if key == ViewportPhysicalKey::Backspace {
            st.point.coord_text[idx].pop();
            return Ok(true);
        }
        if !modifiers.control
            && !modifiers.alt
            && let Some(ch) = numeric_key_char(key)
        {
            if st.point.coord_locked[idx] {
                st.point.coord_text[idx].clear();
                st.point.coord_locked[idx] = false;
            }
            st.point.coord_text[idx].push(ch);
            return Ok(true);
        }
        Ok(false)
    }
}

fn active_point_cue(
    snapshot: &oblikovati_model::history::DocumentSnapshot,
    sketch_id: DocumentSketchId,
    ray: [[f64; 3]; 2],
    tol: f64,
) -> Option<String> {
    let active = snapshot.sketches.spatial(sketch_id)?;
    let name = active.name().unwrap_or("3D Sketch");
    active
        .points()
        .iter()
        .any(|pt| ray_distance_to_point(ray, pt.position) <= tol)
        .then(|| format!("1. Point ({name})"))
}

/// Draw a free 3D sketch point marker: cross-shaped for center points, small square for sketch points.
pub(in crate::owner) fn append_free_point_marker(
    axes: &mut Vec<ViewportDatumAxis>,
    center: [f64; 3],
    is_center: bool,
    color: Rgba,
    selected: bool,
) {
    if is_center {
        let half = 0.16;
        for dir in [[half, 0.0, 0.0], [0.0, half, 0.0], [0.0, 0.0, half]] {
            push_marker_seg(
                axes,
                [center[0] - dir[0], center[1] - dir[1], center[2] - dir[2]],
                [center[0] + dir[0], center[1] + dir[1], center[2] + dir[2]],
                color.clone(),
                selected,
            );
        }
        return;
    }
    let h = 0.09;
    let corners = [
        [center[0] - h, center[1] - h, center[2]],
        [center[0] + h, center[1] - h, center[2]],
        [center[0] + h, center[1] + h, center[2]],
        [center[0] - h, center[1] + h, center[2]],
    ];
    for i in 0..4 {
        push_marker_seg(
            axes,
            corners[i],
            corners[(i + 1) % 4],
            color.clone(),
            selected,
        );
    }
}

fn push_marker_seg(
    axes: &mut Vec<ViewportDatumAxis>,
    a: [f64; 3],
    b: [f64; 3],
    color: Rgba,
    selected: bool,
) {
    let item = ViewportDatumAxis {
        endpoints: [a, b],
        color,
        width: 2.2,
        selected,
    };
    if item.validate().is_ok() {
        axes.push(item);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn free_point_marker_distinguishes_square_and_cross() {
        let color = Rgba {
            r: 0.68,
            g: 0.32,
            b: 0.92,
            a: 1.0,
        };
        let mut square_axes = Vec::new();
        append_free_point_marker(
            &mut square_axes,
            [1.0, 2.0, 0.0],
            false,
            color.clone(),
            false,
        );
        assert_eq!(
            square_axes.len(),
            4,
            "sketch point should draw 4 square edges"
        );

        let mut cross_axes = Vec::new();
        append_free_point_marker(&mut cross_axes, [1.0, 2.0, 0.0], true, color, true);
        assert_eq!(cross_axes.len(), 3, "center point should draw 3 cross arms");
        assert!(cross_axes.iter().all(|ax| ax.selected));
    }

    #[test]
    fn point_coord_state_seeds_and_updates_unlocked_hover() {
        let mut st = SpatialPointToolState {
            active: true,
            ..Default::default()
        };
        st.seed_coords_from_cm([1.0, 2.0, 0.5]);
        assert!(st.coords_visible);
        assert_eq!(st.coord_values_mm, [10.0, 20.0, 5.0]);
        st.coord_locked[0] = true;
        st.update_hover([3.0, 4.0, 1.5]);
        assert_eq!(
            st.coord_values_mm[0], 10.0,
            "locked X should not move on hover"
        );
        assert_eq!(st.coord_values_mm[1], 40.0, "unlocked Y should track hover");
        assert_eq!(st.coord_values_mm[2], 15.0, "unlocked Z should track hover");
    }
}
