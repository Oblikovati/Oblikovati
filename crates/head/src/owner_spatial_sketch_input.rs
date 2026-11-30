// SPDX-License-Identifier: GPL-2.0-only
//! Point placement, commit, and live keyboard/motion input for 3D Sketch Line.
use super::line::SpatialLineToolState;
use super::overlay::{plane_basis, plane_normal};
use super::pick::{distance3, intersect_ray_with_plane, numeric_key_char, parse_leading_number};
use super::*;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialSketch, SpatialSketchAxisConstraint, SpatialSketchCoincident,
        SpatialSketchLengthAnnotation, SpatialSketchLine, SpatialSketchPoint, infer_line_axis,
    },
};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportKey, ViewportPhysicalKey,
};

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn place_spatial_line_point(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        position: [f64; 3],
        existing_point: Option<SketchEntityId>,
        coincident_curve: Option<SketchEntityId>,
        pick_cue: Option<String>,
    ) -> Result<bool, String> {
        let first = self.create_features.spatial_sketch.line.first_point;
        if let Some((start_pos, start_id, start_curve)) = first {
            if distance3(start_pos, position) < 1e-4 {
                self.create_features.spatial_sketch.line.coincident_error = true;
                return Ok(true);
            }
            let end_id = self.commit_spatial_line_segment(
                document,
                sketch_id,
                (start_pos, start_id, start_curve),
                (position, existing_point, coincident_curve),
                None,
            )?;
            let st = &mut self.create_features.spatial_sketch.line;
            st.triad_origin = position;
            st.first_point = Some((position, Some(end_id), None));
            st.length_text.clear();
            st.length_locked = false;
            st.length_tooltip = None;
            st.second_text.clear();
            st.second_active = false;
            if let Some(cue) = pick_cue {
                st.pick_cue = Some(cue);
            }
            return Ok(true);
        }
        let st = &mut self.create_features.spatial_sketch.line;
        st.triad_origin = position;
        st.first_point = Some((position, existing_point, coincident_curve));
        st.length_text.clear();
        st.length_locked = false;
        st.length_tooltip = None;
        st.second_text.clear();
        st.second_active = false;
        if let Some(cue) = pick_cue {
            st.pick_cue = Some(cue);
        }
        Ok(true)
    }

    pub(in crate::owner) fn commit_spatial_line_segment(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        start: ([f64; 3], Option<SketchEntityId>, Option<SketchEntityId>),
        end: ([f64; 3], Option<SketchEntityId>, Option<SketchEntityId>),
        length_annotation_mm: Option<f64>,
    ) -> Result<SketchEntityId, String> {
        let infer_axis = self.create_features.spatial_sketch.line.infer_constraints;
        let end_point_id = self
            .files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("3D Line", |snapshot, ids| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let mut points = current.points().to_vec();
                let mut lines = current.lines().to_vec();
                let mut constraints = current.constraints().to_vec();
                let mut axis_constraints = current.axis_constraints().to_vec();
                let mut annotations = current.length_annotations().to_vec();

                let p1_id = match start.1 {
                    Some(id) if points.iter().any(|p| p.id == id) => id,
                    _ => {
                        let id = ids
                            .allocate_sketch_entity()
                            .map_err(|cause| cause.to_string())?;
                        points.push(SpatialSketchPoint {
                            id,
                            position: start.0,
                        });
                        id
                    }
                };
                let p2_id = match end.1 {
                    Some(id) if points.iter().any(|p| p.id == id) => id,
                    _ => {
                        let id = ids
                            .allocate_sketch_entity()
                            .map_err(|cause| cause.to_string())?;
                        points.push(SpatialSketchPoint {
                            id,
                            position: end.0,
                        });
                        id
                    }
                };
                let line_id = ids
                    .allocate_sketch_entity()
                    .map_err(|cause| cause.to_string())?;
                lines.push(SpatialSketchLine {
                    id: line_id,
                    endpoints: [p1_id, p2_id],
                    construction: false,
                });
                for (pt_id, curve_opt) in [(p1_id, start.2), (p2_id, end.2)] {
                    if let Some(curve_id) = curve_opt
                        && !constraints
                            .iter()
                            .any(|c| c.point == pt_id && c.curve == curve_id)
                    {
                        let cid = ids
                            .allocate_sketch_entity()
                            .map_err(|cause| cause.to_string())?;
                        constraints.push(SpatialSketchCoincident {
                            id: cid,
                            point: pt_id,
                            curve: curve_id,
                            hidden: false,
                        });
                    }
                }
                if infer_axis && let Some(axis) = infer_line_axis(start.0, end.0) {
                    let aid = ids
                        .allocate_sketch_entity()
                        .map_err(|cause| cause.to_string())?;
                    axis_constraints.push(SpatialSketchAxisConstraint {
                        id: aid,
                        line: line_id,
                        axis,
                        hidden: false,
                    });
                }
                if let Some(value_mm) = length_annotation_mm {
                    annotations.push(SpatialSketchLengthAnnotation {
                        line: line_id,
                        value_mm,
                    });
                }
                let updated = SpatialSketch::with_all_geometry(
                    current.id(),
                    current.name().map(str::to_owned),
                    points,
                    lines,
                    current.arcs().to_vec(),
                    current.center_points().to_vec(),
                    current.helices().to_vec(),
                    constraints,
                    axis_constraints,
                    annotations,
                    current.radius_annotations().to_vec(),
                    current.visible(),
                )?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())?;
                Ok::<_, String>(p2_id)
            })
            .map_err(|cause| cause.to_string())?;
        self.part_scenes.invalidate_presentation();
        Ok(end_point_id)
    }

    pub(in crate::owner) fn process_spatial_line_inputs(
        &mut self,
        inputs: &[ViewportEvent],
        window: &dyn crate::HeadWindow,
    ) -> Result<bool, String> {
        let Some(document) = self.files.workspace().active_document() else {
            return Ok(false);
        };
        let Some(sketch_id) = self.active_spatial_sketch_for(document) else {
            return Ok(false);
        };
        self.refresh_spatial_dimension_pixels(document, sketch_id, window);
        let mut changed = false;
        let mut escaped_this_frame = false;
        for event in inputs {
            let ViewportEvent::Input(input) = event else {
                continue;
            };
            if self.handle_spatial_transform_input(input, window) {
                changed = true;
                continue;
            }
            match input {
                ViewportInput::Motion { position, .. } => {
                    let st = &mut self.create_features.spatial_sketch.line;
                    if st.tool_active() {
                        st.hud_pixel = *position;
                        if let Ok(ray) = window.view_line(*position) {
                            let pt = intersect_ray_with_plane(
                                ray,
                                st.triad_origin,
                                plane_normal(st.plane_index),
                            );
                            st.hover_point = Some(pt);
                            st.point.update_hover(pt);
                            self.hover_spatial_draw_tools(document, ray);
                        }
                    }
                }
                ViewportInput::Button {
                    button: ViewportButton::Left,
                    pressed: true,
                    position,
                    ..
                } => {
                    changed |= self.handle_spatial_ready_button_press(
                        document, sketch_id, *position, window,
                    )?;
                }
                ViewportInput::Key {
                    key: ViewportKey::Cancel,
                    pressed: true,
                } => {
                    if !escaped_this_frame {
                        escaped_this_frame = true;
                        changed |= self.handle_spatial_escape();
                    }
                }
                ViewportInput::PhysicalKey {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => {
                    if *key == ViewportPhysicalKey::Escape {
                        if !escaped_this_frame {
                            escaped_this_frame = true;
                            changed |= self.handle_spatial_escape();
                        }
                    } else {
                        changed |= self
                            .handle_spatial_physical_key(document, sketch_id, *key, *modifiers)?;
                    }
                }
                _ => {}
            }
        }
        Ok(changed)
    }

    fn handle_spatial_escape(&mut self) -> bool {
        if self.create_features.spatial_sketch.helix_dialog_open {
            let sp = &mut self.create_features.spatial_sketch;
            if sp.line.helix.table_cell_editing {
                sp.line.helix.table_cell_editing = false;
                return true;
            }
            sp.helix_dialog_open = false;
            sp.preview = None;
            sp.line.helix.pick_stage = 0;
            return true;
        }
        let st = &mut self.create_features.spatial_sketch.line;
        if st.coincident_error {
            st.coincident_error = false;
            return true;
        }
        if !st.candidates.is_empty() {
            st.candidates.clear();
            return true;
        }
        if super::parallel::cancel_active_constraint_tool(st) {
            self.part_scenes.invalidate_presentation();
            return true;
        }
        if st.equation_curve.active {
            if st.equation_curve.field_focused {
                return true;
            }
            st.equation_curve.close();
            return true;
        }
        if st.bend.active {
            st.bend.active = false;
            st.bend.placed_in_session = 0;
            return true;
        }
        if st.arc.mode.is_some() {
            if st.arc.points.is_empty() && st.pick_cue.is_some() {
                st.pick_cue = None;
                return true;
            }
            st.arc.mode = None;
            st.arc.points.clear();
            st.pick_cue = None;
            return true;
        }
        if st.point.active {
            st.point.active = false;
            st.point.clear_coords();
            return true;
        }
        if st.active {
            st.active = false;
            st.clear_pending_input();
            return true;
        }
        if st.reposition_preview {
            st.reposition_preview = false;
            st.selected_line = None;
            st.bend.selected_annotation = None;
            st.helix.selected_helix_diameter = None;
            return true;
        }
        if st.arc.selected_point.is_some() {
            st.arc.clear_selection();
            st.pick_cue = None;
            return true;
        }
        false
    }

    fn handle_spatial_physical_key(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        key: ViewportPhysicalKey,
        modifiers: oblikovati_viewport::ViewportModifiers,
    ) -> Result<bool, String> {
        if key == ViewportPhysicalKey::Escape {
            return Ok(self.handle_spatial_escape());
        }
        if matches!(key, ViewportPhysicalKey::F8 | ViewportPhysicalKey::F9)
            && !modifiers.control
            && !modifiers.shift
            && !modifiers.alt
        {
            let st = &mut self.create_features.spatial_sketch.line;
            st.show_constraints = key == ViewportPhysicalKey::F8;
            st.selected_line = None;
            st.reposition_preview = false;
            st.selected_constraint = None;
            st.arc.clear_selection();
            st.bend.clear_selection();
            st.equation_curve.clear_selection();
            st.helix.clear_selection();
            st.candidates.clear();
            self.create_features.spatial_sketch.context_helix = None;
            return Ok(true);
        }
        if key == ViewportPhysicalKey::R && modifiers.control && !modifiers.shift {
            if self.create_features.spatial_sketch.line.active {
                self.create_features.spatial_sketch.line.ortho_guides =
                    !self.create_features.spatial_sketch.line.ortho_guides;
                return Ok(true);
            }
            return Ok(false);
        }
        if key == ViewportPhysicalKey::Space && modifiers.shift {
            let st = &mut self.create_features.spatial_sketch.line;
            if st.active || st.point.active {
                st.plane_index = (st.plane_index + 1) % 4;
                return Ok(true);
            }
            return Ok(false);
        }
        if self.create_features.spatial_sketch.line.point.active {
            return self.handle_spatial_point_key(document, sketch_id, key, modifiers);
        }
        if key == ViewportPhysicalKey::X
            && !modifiers.control
            && !modifiers.shift
            && !modifiers.alt
            && !self.create_features.spatial_sketch.line.active
        {
            return Ok(self.start_spatial_trim());
        }
        let st = &mut self.create_features.spatial_sketch.line;
        if !(st.active && st.first_point.is_some() && st.dynamic_input_enabled) {
            return Ok(false);
        }
        if key == ViewportPhysicalKey::Tab {
            if let Some(val) = parse_leading_number(&st.length_text) {
                let formatted = format!("{val:.3} mm");
                st.length_text = formatted.clone();
                st.length_locked = true;
                st.length_tooltip = Some(format!("Length – {formatted}"));
                st.second_active = true;
                return Ok(true);
            }
            return Ok(false);
        }
        if key == ViewportPhysicalKey::Enter {
            let Some(start) = st.first_point else {
                return Ok(false);
            };
            let Some(len_mm) = parse_leading_number(&st.length_text) else {
                return Ok(false);
            };
            if len_mm <= 0.0 {
                return Ok(false);
            }
            let Some(end_pos) = st.preview_endpoint() else {
                return Ok(false);
            };
            let end_id = self.commit_spatial_line_segment(
                document,
                sketch_id,
                start,
                (end_pos, None, None),
                Some(len_mm),
            )?;
            let st = &mut self.create_features.spatial_sketch.line;
            st.triad_origin = end_pos;
            st.first_point = Some((end_pos, Some(end_id), None));
            st.length_text.clear();
            st.length_locked = false;
            st.length_tooltip = None;
            st.second_text.clear();
            st.second_active = false;
            return Ok(true);
        }
        if key == ViewportPhysicalKey::Backspace {
            let target = if st.second_active {
                &mut st.second_text
            } else {
                &mut st.length_text
            };
            target.pop();
            return Ok(true);
        }
        if !modifiers.control
            && !modifiers.alt
            && let Some(ch) = numeric_key_char(key)
        {
            let target = if st.second_active {
                &mut st.second_text
            } else {
                &mut st.length_text
            };
            target.push(ch);
            return Ok(true);
        }
        Ok(false)
    }
}

impl SpatialLineToolState {
    pub(in crate::owner) fn preview_endpoint(&self) -> Option<[f64; 3]> {
        let (start, _, _) = self.first_point?;
        if let Some(len_mm) = parse_leading_number(&self.length_text)
            && len_mm > 0.0
        {
            let len_cm = len_mm * 0.1;
            let angle_deg = parse_leading_number(&self.second_text).unwrap_or(0.0);
            let (u, v) = plane_basis(self.plane_index);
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
