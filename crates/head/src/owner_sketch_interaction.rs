// SPDX-License-Identifier: GPL-2.0-only
use super::*;
#[path = "owner_sketch_acad_import.rs"]
pub(crate) mod sketch_acad_import;
#[path = "owner_sketch_circular_pattern.rs"]
pub(crate) mod sketch_circular_pattern;
#[path = "owner_sketch_copy.rs"]
pub(crate) mod sketch_copy;
#[path = "owner_sketch_doctor.rs"]
pub(crate) mod sketch_doctor;
#[path = "owner_sketch_drag.rs"]
pub(crate) mod sketch_drag;
#[path = "owner_sketch_extend.rs"]
pub(crate) mod sketch_extend;
#[path = "owner_sketch_mirror.rs"]
pub(crate) mod sketch_mirror;
#[path = "owner_sketch_offset.rs"]
pub(crate) mod sketch_offset;
#[path = "owner_sketch_offset_input.rs"]
pub(crate) mod sketch_offset_input;
#[path = "owner_sketch_project_geometry.rs"]
pub(crate) mod sketch_project_geometry;
#[path = "owner_sketch_rotate.rs"]
pub(crate) mod sketch_rotate;
#[path = "owner_sketch_scale.rs"]
pub(crate) mod sketch_scale;
#[path = "owner_sketch_shared.rs"]
pub(crate) mod sketch_shared;
#[path = "owner_sketch_split.rs"]
pub(crate) mod sketch_split;
#[path = "owner_sketch_stretch.rs"]
pub(crate) mod sketch_stretch;
#[path = "owner_sketch_trim.rs"]
pub(crate) mod sketch_trim;
#[path = "owner_sketch_window_select.rs"]
pub(crate) mod sketch_window_select;
use crate::{HeadWindow, placement_input::SketchPlacementState, sketch_tool::SketchToolState};
use oblikovati_model::document_sketch::DocumentSketchId;
use oblikovati_viewport::ViewportEvent;
impl_desktop_owner! {
    pub(super) fn set_sketch_isolation(&mut self, isolated: bool) -> Result<bool, String> {
        let edit = self
            .active_sketch_edit()
            .ok_or("sketch isolation: expected an active sketch")?;
        if self
            .files
            .document_type(edit.document)
            .map_err(|error| error.to_string())?
            != oblikovati_api::types::DOCUMENT_PART
        {
            return Err(format!(
                "sketch isolation document {}: expected a part",
                edit.document
            ));
        }
        self.files
            .commands(edit.document)
            .map_err(|error| error.to_string())?
            .set_sketch_isolated(isolated)
    }
    pub(super) fn capture_sketch_tool_context(
        &self,
    ) -> Result<(crate::HeadSketchEdit, u64), String> {
        let edit = self
            .active_sketch_edit()
            .ok_or_else(|| "sketch tool edit None: expected an active sketch".to_string())?;
        self.require_edit_document(edit.document)?;
        let generation = self.workspace_session(edit.document)?
            .generation();
        Ok((edit, generation))
    }
    pub(super) fn retire_sketch_tool(&mut self) -> Result<(), String> {
        let edit = match self.sketch_tool.take() {
            Some(SketchToolState::Fillet(tool)) => tool.edit,
            Some(SketchToolState::Chamfer(tool)) => tool.edit,
            Some(SketchToolState::BridgeCurve(tool)) => tool.edit,
            Some(SketchToolState::Geometric(tool)) => tool.edit,
            Some(SketchToolState::Dimension(tool)) => tool.edit,
            Some(SketchToolState::Move(tool)) => tool.edit,
            Some(SketchToolState::Copy(tool)) => tool.edit,
            Some(SketchToolState::Rotate(tool)) => tool.edit,
            Some(SketchToolState::Scale(tool)) => tool.edit,
            Some(SketchToolState::Stretch(tool)) => tool.edit,
            Some(SketchToolState::Trim(tool)) => tool.edit,
            Some(SketchToolState::Extend(tool)) => tool.edit,
            Some(SketchToolState::Split(tool)) => tool.edit,
            Some(SketchToolState::Offset(tool)) => tool.edit,
            Some(SketchToolState::Mirror(tool)) => tool.edit,
            Some(SketchToolState::CircularPattern(tool)) => tool.edit,
            Some(SketchToolState::ProjectGeometry(tool)) => tool.edit,
            Some(SketchToolState::CloseLoop(tool)) => tool.edit,
            Some(SketchToolState::SplineCloseLoop(tool)) => tool.edit,
            Some(SketchToolState::Region(_)) => {
                self.part_scenes.invalidate_presentation();
                return Ok(());
            }
            _ => return Ok(()),
        };
        if !self.files.workspace().documents().contains(&edit.document) {
            return Ok(());
        }
        self.clear_geometric_picks(edit)
    }
    pub(super) fn placement_state(&self) -> Option<&SketchPlacementState> {
        self.sketch_tool
            .as_ref()
            .and_then(SketchToolState::placement)
    }
    /// Fast-path flags `(allow_motion_coalesce, motion_keeps_gui_state)` for interactive drag (#4170).
    pub(super) fn sketch_motion_fast_path_flags(&self) -> (bool, bool) {
        let Some(document) = self.files.workspace().active_document() else {
            return (false, false);
        };
        let Ok(session) = self.files.workspace().session(document) else {
            return (false, false);
        };
        if session.in_transaction() {
            return (false, false);
        }
        let active_sketch = self.active_sketch_edit().is_some();
        let is_part = self
            .files
            .document_type(document)
            .is_ok_and(|kind| kind == oblikovati_api::types::DOCUMENT_PART);
        let allow_coalesce = active_sketch || is_part;
        let preview_only_tool = match self.sketch_tool.as_ref() {
            Some(SketchToolState::Placement(tool)) => {
                tool.failure.is_none()
                    && !matches!(
                        tool.tool,
                        crate::SketchPlacementTool::SplineControlVertex
                            | crate::SketchPlacementTool::SplineInterpolation
                    )
            }
            Some(SketchToolState::Move(_) | SketchToolState::Stretch(_)) => true,
            _ => false,
        };
        let skip_post_gui = active_sketch
            && preview_only_tool
            && self.extrusion_profile_hover.is_none()
            && self.sketch_memory.window_select.is_none()
            && self.sketch_memory.point_drag.is_none()
            && self.sketch_pick_cue.is_none()
            && self.command_notice.is_none();
        (allow_coalesce, skip_post_gui)
    }
    pub(super) fn sketch_context_valid(
        &self,
        document: u64,
        sketch: DocumentSketchId,
        generation: u64,
    ) -> bool {
        self.active_sketch_edit()
            .is_some_and(|edit| (edit.document, edit.sketch) == (document, sketch))
            && self.require_edit_document(document).is_ok()
            && self
                .files
                .workspace()
                .session(document)
                .is_ok_and(|session| session.generation() == generation)
    }
    pub(super) fn check_sketch_tool_context(&mut self) -> bool {
        let Some(tool) = &self.sketch_tool else {
            return false;
        };
        let (document, sketch, generation) = tool.context();
        if self.sketch_context_valid(document, sketch, generation) {
            return false;
        }
        let name = tool.label();
        let outcome = self.retire_sketch_tool();
        self.command_notice = Some(match outcome {
            Ok(()) => DesktopCommandNotice::PlacementPrompt {
                message: format!("{name} canceled because the document changed."),
            },
            Err(cause) => DesktopCommandNotice::AuthoringFailed { cause },
        });
        true
    }
    pub(super) fn process_sketch_tool_event(
        &mut self,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> bool {
        let keep_cue = matches!(
            self.sketch_tool,
            Some(SketchToolState::Dimension(ref tool)) if tool.placed.is_none()
        );
        if (!keep_cue && self.sketch_tool.is_some()) || window.navigation_active() {
            self.sketch_pick_cue = None;
        }
        if self.sketch_tool.is_none() {
            match self.handle_wrapped_cylinder_drag_event(event, window) {
                Ok(true) => return true,
                Ok(false) => {}
                Err(cause) => {
                    self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause });
                    return true;
                }
            }
        }
        // #3816: one press belongs to one tool, including the press that completes it.
        match self.sketch_tool.take() {
            Some(SketchToolState::Fillet(tool)) => self.process_sketch_fillet(tool, event, window),
            Some(SketchToolState::Chamfer(tool)) => {
                self.process_sketch_chamfer(tool, event, window)
            }
            Some(SketchToolState::Polygon(tool)) => {
                self.process_sketch_polygon(tool, event, window)
            }
            Some(SketchToolState::EquationCurve(tool)) => {
                self.process_sketch_equation_curve(tool, event, window)
            }
            Some(SketchToolState::BridgeCurve(tool)) => {
                self.process_sketch_bridge_curve(tool, event, window)
            }
            Some(SketchToolState::Text(tool)) => self.process_sketch_text(tool, event, window),
            Some(SketchToolState::GeometryText(tool)) => {
                self.process_sketch_geometry_text(tool, event, window)
            }
            Some(SketchToolState::Block(tool)) => self.process_block_placement(tool, event, window),
            Some(SketchToolState::Image(tool)) => {
                self.process_sketch_image_placement(tool, event, window)
            }
            Some(SketchToolState::Move(tool)) => self.process_sketch_move(tool, event, window),
            Some(SketchToolState::Copy(tool)) => self.process_sketch_copy(tool, event, window),
            Some(SketchToolState::Rotate(tool)) => self.process_sketch_rotate(tool, event, window),
            Some(SketchToolState::Scale(tool)) => self.process_sketch_scale(tool, event, window),
            Some(SketchToolState::Stretch(tool)) => {
                self.process_sketch_stretch(tool, event, window)
            }
            Some(SketchToolState::Trim(tool)) => self.process_sketch_trim(tool, event, window),
            Some(SketchToolState::Extend(tool)) => self.process_sketch_extend(tool, event, window),
            Some(SketchToolState::Split(tool)) => self.process_sketch_split(tool, event, window),
            Some(SketchToolState::Offset(tool)) => self.process_sketch_offset(tool, event, window),
            Some(SketchToolState::Mirror(tool)) => self.process_sketch_mirror(tool, event, window),
            Some(SketchToolState::CircularPattern(tool)) => {
                self.process_sketch_circular_pattern(tool, event, window)
            }
            Some(SketchToolState::ProjectGeometry(tool)) => {
                self.process_sketch_project_geometry(tool, event, window)
            }
            Some(SketchToolState::Placement(tool)) => {
                self.process_placement_event(tool, event, window)
            }
            Some(SketchToolState::Geometric(tool)) => {
                self.process_geometric_event(tool, event, window)
            }
            Some(SketchToolState::Dimension(tool)) => {
                self.process_dimension_event(tool, event, window)
            }
            Some(SketchToolState::AutoDimension(tool)) => {
                self.process_auto_dimension_event(tool, event, window)
            }
            Some(SketchToolState::Measure(tool)) => self.process_measure_event(tool, event, window),
            Some(SketchToolState::Region(tool)) => self.process_region_event(tool, event, window),
            Some(SketchToolState::SketchDoctor(tool)) => {
                self.process_sketch_doctor_event(tool, event)
            }
            Some(SketchToolState::CloseLoop(tool)) => {
                self.process_close_loop_event(tool, event, window)
            }
            Some(SketchToolState::AcadImport(tool)) => {
                self.process_sketch_acad_import_event(tool, event)
            }
            Some(SketchToolState::InsertSplinePoint(tool)) => {
                self.process_insert_point_event(tool, event, window)
            }
            Some(SketchToolState::SplineCloseLoop(tool)) => {
                self.process_spline_close_loop_event(tool, event, window)
            }
            None => {
                if self.process_sketch_pattern_pick(event, window) {
                    return true;
                }
                match self
                    .note_sketch_context(event, window)
                    .and_then(|()| self.sketch_clipboard_event(event, window))
                    .and_then(|handled| {
                        if handled {
                            Ok(true)
                        } else {
                            self.process_sketch_point_drag(event, window)
                        }
                    })
                    .and_then(|handled| {
                        if handled {
                            Ok(true)
                        } else {
                            self.sketch_select_all_key(event)
                        }
                    })
                    .and_then(|handled| {
                        if handled {
                            Ok(true)
                        } else {
                            self.sketch_ready_key(event)
                        }
                    })
                    .and_then(|handled| {
                        if handled {
                            Ok(true)
                        } else {
                            self.process_sketch_window_select(event, window)
                        }
                    }) {
                    Ok(true) => true,
                    Ok(false) => {
                        let changed = self.process_sketch_pick(event, window);
                        self.update_sketch_pick_cue(event, changed, window) || changed
                    }
                    Err(cause) => {
                        self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause });
                        true
                    }
                }
            }
        }
    }
}
