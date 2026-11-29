// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Slice dialog for creating and editing drawing view Slice operations.
use super::drawing_break_out_overlay::find_view;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use crate::{
    GuiCommandState, GuiDrawingSliceAction, GuiDrawingSliceCreateRequest,
    GuiDrawingSliceEditRequest, GuiShellAction,
};
use imgui::Ui;
use oblikovati_model::drawing::{are_related_views, extract_slice_line};

const WINDOW_TITLE: &str = "Slice";
const WINDOW_WIDTH: f32 = 280.0;
const WINDOW_HEIGHT: f32 = 178.0;
const PROMPT_SELECT_VIEW: &str = "Select the view to slice";
const PROMPT_SELECT_SKETCH: &str = "Select a view sketch in a related view";

/// Accepted slice-line sketch selection from a related view.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct SelectedSliceSketch {
    pub source_view: String,
    pub source_sketch: String,
    pub slice_line_mm: [[f64; 2]; 2],
}

/// Interactive stage of the Place Views > Slice workflow.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) enum SliceStage {
    #[default]
    Idle,
    SelectView,
    Create {
        view_name: String,
        selected_sketch: Option<SelectedSliceSketch>,
    },
    Edit {
        view_name: String,
        slice_name: String,
    },
}

/// Owns the dockable Slice dialog and interactive workflow state.
pub(crate) struct SliceViewDialog {
    dock_state: DockableState,
    pub(super) stage: SliceStage,
    select_sketch_active: bool,
    slice_whole_part: bool,
    document: Option<u64>,
    redraw_frames: u8,
}

impl Default for SliceViewDialog {
    fn default() -> Self {
        Self {
            dock_state: DockableState::default(),
            stage: SliceStage::Idle,
            select_sketch_active: true,
            slice_whole_part: false,
            document: None,
            redraw_frames: 0,
        }
    }
}

impl DockableWindow for SliceViewDialog {}

impl SliceViewDialog {
    pub(super) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(WINDOW_TITLE, &self.dock_state)
    }

    pub(super) fn is_active(&self) -> bool {
        !matches!(self.stage, SliceStage::Idle)
    }

    pub(super) fn is_form_open(&self) -> bool {
        matches!(
            self.stage,
            SliceStage::Create { .. } | SliceStage::Edit { .. }
        )
    }

    pub(super) fn needs_frame(&self) -> bool {
        self.is_active() || self.redraw_frames > 0
    }

    pub(crate) fn cancel(&mut self) {
        if self.is_active() {
            self.redraw_frames = 2;
        }
        self.stage = SliceStage::Idle;
        self.select_sketch_active = true;
        self.slice_whole_part = false;
        self.document = None;
    }

    pub(super) fn sync_before_docking(&mut self, state: &GuiCommandState) {
        self.redraw_frames = self.redraw_frames.saturating_sub(1);
        if self.is_active() && self.document != state.document {
            self.cancel();
        }
        self.dock_state.set_open(self.is_form_open());
    }

    pub(super) fn status_prompt(&self) -> Option<&'static str> {
        match &self.stage {
            SliceStage::Idle => None,
            SliceStage::SelectView => Some(PROMPT_SELECT_VIEW),
            SliceStage::Create {
                selected_sketch: None,
                ..
            } => Some(PROMPT_SELECT_SKETCH),
            SliceStage::Create {
                selected_sketch: Some(_),
                ..
            }
            | SliceStage::Edit { .. } => None,
        }
    }

    /// Start Slice from Place Views. If a view is preselected, open the form immediately;
    /// otherwise prompt for the view to slice.
    pub(super) fn start(&mut self, state: &GuiCommandState, selected_view: Option<&str>) {
        let Some(doc_id) = state.document else {
            return;
        };
        self.reset_fields(doc_id);
        if let Some(view_name) = selected_view
            && find_view(state, view_name).is_some()
        {
            self.stage = SliceStage::Create {
                view_name: view_name.to_owned(),
                selected_sketch: None,
            };
            return;
        }
        self.stage = SliceStage::SelectView;
    }

    /// Restart Slice in view-selection mode (used by Repeat Slice).
    pub(crate) fn repeat(&mut self, state: &GuiCommandState) {
        let Some(doc_id) = state.document else {
            return;
        };
        self.reset_fields(doc_id);
        self.stage = SliceStage::SelectView;
    }

    /// Reopen the Slice form to edit an existing Slice entry in place.
    pub(crate) fn open_edit(&mut self, state: &GuiCommandState, view_name: &str, slice_name: &str) {
        let Some(doc_id) = state.document else {
            return;
        };
        let Some(spec) = find_view(state, view_name)
            .and_then(|v| v.slices.iter().find(|s| s.name == slice_name))
        else {
            return;
        };
        self.document = Some(doc_id);
        self.select_sketch_active = false;
        self.slice_whole_part = spec.slice_whole_part;
        self.stage = SliceStage::Edit {
            view_name: view_name.to_owned(),
            slice_name: spec.name.clone(),
        };
    }

    /// Select a placed view to slice while in `SelectView`, opening the Slice form.
    pub(super) fn select_view(&mut self, view_name: &str) {
        if matches!(self.stage, SliceStage::SelectView) {
            self.select_sketch_active = true;
            self.slice_whole_part = false;
            self.stage = SliceStage::Create {
                view_name: view_name.to_owned(),
                selected_sketch: None,
            };
        }
    }

    /// Attempt to accept a sketch from `candidate_view` as the slice-line geometry.
    pub(super) fn try_select_related_sketch(
        &mut self,
        state: &GuiCommandState,
        candidate_view: &str,
        sketch_name: Option<&str>,
    ) -> bool {
        let SliceStage::Create {
            view_name,
            selected_sketch,
        } = &mut self.stage
        else {
            return false;
        };
        let Some(drawing) = state
            .document
            .and_then(|id| state.drawing_documents.get(&id))
        else {
            return false;
        };
        let views = &drawing.sheets()[drawing.active_sheet()].views;
        if !are_related_views(views, view_name, candidate_view) {
            return false;
        }
        let Some(source) = views.iter().find(|v| v.name == candidate_view) else {
            return false;
        };
        let found = source.sketches.iter().find_map(|sketch| {
            if let Some(wanted) = sketch_name
                && sketch.name != wanted
            {
                return None;
            }
            extract_slice_line(sketch).map(|line| (sketch.name.clone(), line))
        });
        let Some((name, slice_line_mm)) = found else {
            return false;
        };
        *selected_sketch = Some(SelectedSliceSketch {
            source_view: candidate_view.to_owned(),
            source_sketch: name,
            slice_line_mm,
        });
        self.select_sketch_active = false;
        true
    }

    pub(super) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if matches!(self.stage, SliceStage::SelectView) && ui.is_key_pressed(imgui::Key::Escape) {
            self.cancel();
            return;
        }
        if !self.is_form_open() {
            return;
        }
        let mut confirm_requested = false;
        let mut cancel_requested = false;
        let mut opened = true;
        let sketch_label = self.sketch_selector_label();
        crate::widget_abi::window_position(ui, [320.0, 180.0], imgui::Condition::FirstUseEver);
        crate::widget_abi::window_size(
            ui,
            [WINDOW_WIDTH, WINDOW_HEIGHT],
            imgui::Condition::FirstUseEver,
        );
        Self::dockable_window(ui, WINDOW_TITLE, &mut opened).build(|| {
            ui.text_disabled("Slice Line Geometry");
            if ui
                .selectable_config(&sketch_label)
                .selected(self.select_sketch_active)
                .size([180.0, 0.0])
                .build()
            {
                self.select_sketch_active = true;
            }
            ui.separator();
            ui.checkbox("Slice The Whole Part", &mut self.slice_whole_part);
            ui.separator();
            let ok_disabled = ui.begin_disabled(!self.can_confirm());
            if crate::widget_abi::button(ui, "OK", [80.0, 0.0]) {
                confirm_requested = true;
            }
            drop(ok_disabled);
            ui.same_line();
            if crate::widget_abi::button(ui, "Cancel", [80.0, 0.0]) {
                cancel_requested = true;
            }
            ui.same_line();
            let _ = crate::widget_abi::button(ui, "?", [28.0, 0.0]);
        });
        if !opened || cancel_requested {
            self.cancel();
            return;
        }
        if confirm_requested {
            self.emit_confirm(state, actions);
            self.cancel();
        }
    }

    fn reset_fields(&mut self, doc_id: u64) {
        self.document = Some(doc_id);
        self.select_sketch_active = true;
        self.slice_whole_part = false;
    }

    fn sketch_selector_label(&self) -> String {
        match &self.stage {
            SliceStage::Create {
                selected_sketch: Some(sk),
                ..
            } => format!("{} ({})", sk.source_sketch, sk.source_view),
            _ => "Select Sketch".to_owned(),
        }
    }

    fn can_confirm(&self) -> bool {
        match &self.stage {
            SliceStage::Create {
                selected_sketch, ..
            } => selected_sketch.is_some(),
            SliceStage::Edit { .. } => true,
            SliceStage::Idle | SliceStage::SelectView => false,
        }
    }

    fn emit_confirm(&self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        let Some(drawing) = state.document else {
            return;
        };
        match &self.stage {
            SliceStage::Create {
                view_name,
                selected_sketch: Some(sk),
            } => {
                actions.push(GuiShellAction::DrawingSlice(GuiDrawingSliceAction::Create(
                    GuiDrawingSliceCreateRequest {
                        drawing,
                        view_name: view_name.clone(),
                        source_view: sk.source_view.clone(),
                        source_sketch: sk.source_sketch.clone(),
                        slice_line_mm: sk.slice_line_mm,
                        slice_whole_part: self.slice_whole_part,
                    },
                )));
            }
            SliceStage::Edit {
                view_name,
                slice_name,
            } => {
                actions.push(GuiShellAction::DrawingSlice(GuiDrawingSliceAction::Edit(
                    GuiDrawingSliceEditRequest {
                        drawing,
                        view_name: view_name.clone(),
                        slice_name: slice_name.clone(),
                        slice_whole_part: self.slice_whole_part,
                    },
                )));
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_part_toggle_does_not_enable_ok_without_related_sketch() {
        let mut dialog = SliceViewDialog::default();
        let state = GuiCommandState {
            document: Some(1),
            ..Default::default()
        };
        dialog.start(&state, None);
        assert_eq!(dialog.status_prompt(), Some(PROMPT_SELECT_VIEW));
        dialog.select_view("VIEW1");
        assert!(dialog.is_form_open());
        assert_eq!(dialog.status_prompt(), Some(PROMPT_SELECT_SKETCH));
        assert!(dialog.select_sketch_active);
        assert!(!dialog.slice_whole_part);
        assert!(!dialog.can_confirm());
        dialog.slice_whole_part = true;
        assert!(!dialog.can_confirm());
        assert_eq!(dialog.status_prompt(), Some(PROMPT_SELECT_SKETCH));
    }
}
