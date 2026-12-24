// SPDX-License-Identifier: GPL-2.0-only
//! The shared value editor for placed and previously authored dimensions.
use crate::accessible_controls::AccessibleControls;
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiFrameRequest, GuiShellAction};
use imgui::{Key, Ui};
mod overlap;

/// What a label's editor needs; example: `d34` and its stored expression `4 mm`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiDimensionEdit {
    pub sketch: u64,
    pub constraint: u64,
    pub name: String,
    pub expression: String,
    pub driven: bool,
}
/// One accepted value; the owner re-solves the sketch through history.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiDimensionValue {
    pub sketch: u64,
    pub constraint: u64,
    pub expression: String,
}
/// The owner asks to open the editor of a new dimension. Each request has a new `serial`, thus the
/// editor opens one time for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiDimensionValueRequest {
    pub serial: u64,
    pub sketch: u64,
    pub constraint: u64,
}
/// The open editor; closing it by any route drops what was typed.
#[derive(Default)]
pub(crate) struct GuiDimensionValueEditor {
    open: Option<GuiDimensionEdit>,
    driving_dock: crate::dockable_lifecycle::DockableState,
    driven_dock: crate::dockable_lifecycle::DockableState,
    submitted: Option<GuiDimensionEdit>,
    /// The serial number of the last request of the owner that opened the editor.
    answered: Option<u64>,
    closed_this_frame: bool,
    /// The pointer is on a label that opens an editor, so its clicks are not a viewport pick.
    pub over_label: bool,
    text: String,
    focus: bool,
    warning_requested: bool,
    warning_active: bool,
    refusal: String,
    position: [f32; 2],
    overlap_chooser: overlap::DimensionChooser,
}
/// The editor must not cover the label that it edits.
const BESIDE_LABEL: f32 = 16.;
const TITLE: &str = "Edit Dimension";
const DRIVEN_TITLE: &str = "Driven Dimension";
const SIZE: [f32; 2] = [260., 120.];
const INVALID_TEXT: [f32; 4] = [0.95, 0.2, 0.2, 1.];
const DRIVEN_FIELD_BG: [f32; 4] = [0.76, 0.76, 0.76, 1.];

impl DockableWindow for GuiDimensionValueEditor {}
impl GuiDimensionValueEditor {
    pub(crate) fn register_dockables(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>(TITLE, &self.driving_dock)?;
        registry.register::<Self>(DRIVEN_TITLE, &self.driven_dock)
    }
    fn set_edit(&mut self, edit: Option<GuiDimensionEdit>) {
        self.driving_dock
            .set_open(edit.as_ref().is_some_and(|row| !row.driven));
        self.driven_dock
            .set_open(edit.as_ref().is_some_and(|row| row.driven));
        self.open = edit;
    }
    pub(crate) fn reject(&mut self, value: &GuiDimensionValue, cause: &str) {
        let Some(edit) = self.submitted.take() else {
            return;
        };
        if edit.sketch != value.sketch || edit.constraint != value.constraint {
            return;
        }
        self.text.clone_from(&value.expression);
        self.refusal = cause.to_owned();
        self.set_edit(Some(edit));
        self.warning_requested = true;
        self.warning_active = true;
    }
    /// The editor owned this frame's keys; the Escape that closed it was not the command's.
    pub(crate) fn had_keyboard(&self) -> bool {
        self.open.is_some() || self.closed_this_frame || self.overlap_chooser.is_open()
    }
    pub(crate) fn sync_before_docking(&mut self, state: &GuiCommandState) {
        if !state.sketch_at_ready && !state.dimension_tool_active {
            self.set_edit(None);
        }
    }
    /// Open a placed dimension or a selected label, then draw while open.
    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        request: &GuiFrameRequest,
        dimension_positions: &[Option<crate::dimension_labels::LabelPosition>],
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.closed_this_frame = false;
        self.open_at_pointer(ui, request, dimension_positions);
        self.open_requested(request, dimension_positions);
        if let Some((edit, position)) = self.overlap_chooser.panel(ui, &request.commands) {
            self.start(edit, position);
        }
        let state = &request.commands;
        self.sync_before_docking(state);
        let Some(edit) = self.open.clone() else {
            return;
        };
        let title = if edit.driven { DRIVEN_TITLE } else { TITLE };
        let mut close = false;
        Self::fit_dockable(ui, title, self.position, SIZE);
        let mut window_open = true;
        let focus_window = self.focus;
        Self::dockable_window(ui, title, &mut window_open)
            .focused(focus_window)
            .build(|| {
                ui.plain_text(format!("{title} : {}", edit.name));
                let refocus = std::mem::take(&mut self.focus);
                if refocus {
                    ui.set_keyboard_focus_here();
                }
                let invalid = !edit.driven && !expression_syntax_valid(&self.text);
                let red =
                    invalid.then(|| ui.push_style_color(imgui::StyleColor::Text, INVALID_TEXT));
                let gray_bg = edit
                    .driven
                    .then(|| ui.push_style_color(imgui::StyleColor::FrameBg, DRIVEN_FIELD_BG));
                let _changed = ui
                    .input_text("##dimension-value", &mut self.text)
                    .read_only(edit.driven)
                    .auto_select_all(true)
                    .build();
                crate::accessibility::record_input(ui, "Value", &self.text, true);
                drop(gray_bg);
                drop(red);
                let entered = !self.warning_active
                    && (ui.is_item_active() || ui.is_item_deactivated())
                    && (ui.is_key_pressed_no_repeat(Key::Enter)
                        || ui.is_key_pressed_no_repeat(Key::KeypadEnter));
                if refocus && !ui.is_item_active() {
                    self.focus = true;
                }
                let disabled = ui.begin_disabled(edit.driven || state.transaction_open);
                let confirmed = crate::widget_abi::button(ui, "OK", [0.; 2]);
                drop(disabled);
                ui.same_line();
                let cancelled_by_button = crate::widget_abi::button(ui, "Cancel", [0.; 2]);
                let accepted = entered || confirmed;
                if accepted && !edit.driven {
                    let value = GuiDimensionValue {
                        sketch: edit.sketch,
                        constraint: edit.constraint,
                        expression: self.text.clone(),
                    };
                    let action = GuiShellAction::EditDimensionValue(value);
                    if action.dispatchable(state) {
                        self.submitted = Some(edit.clone());
                        actions.push(action);
                        close = true;
                    }
                }
                let cancelled = !self.warning_active
                    && (cancelled_by_button || ui.is_key_pressed_no_repeat(Key::Escape));
                close |= cancelled || self.warning(ui);
            });
        close |= !window_open;
        if close {
            self.set_edit(None);
            self.closed_this_frame = true;
            // Keyboard focus was this editor's; the sketch's own keys work again without a click.
            crate::widget_abi::release_keyboard_focus(ui);
        }
    }
    fn start(&mut self, edit: GuiDimensionEdit, position: [f32; 2]) {
        self.text.clone_from(&edit.expression);
        self.set_edit(Some(edit));
        self.focus = true;
        self.position = position;
    }
    /// The label of a new dimension can come in a later frame; the request waits for it.
    fn open_requested(
        &mut self,
        request: &GuiFrameRequest,
        positions: &[Option<crate::dimension_labels::LabelPosition>],
    ) {
        let asked = request.commands.dimension_value_request;
        let Some(asked) = asked.filter(|asked| self.answered != Some(asked.serial)) else {
            return;
        };
        let mut labels = request.commands.dimension_labels.iter().zip(positions);
        let found = labels.find_map(|(label, position)| {
            let edit = label.edit.as_ref()?;
            let is_asked = (edit.sketch, edit.constraint) == (asked.sketch, asked.constraint);
            is_asked.then(|| Some((edit.clone(), position.as_ref()?.center)))?
        });
        if let Some((edit, center)) = found {
            self.answered = Some(asked.serial);
            self.start(edit, center.map(|at| at + BESIDE_LABEL));
        }
    }
    fn warning(&mut self, ui: &Ui) -> bool {
        const WARNING: &str = "Edit Dimension Value";
        if std::mem::take(&mut self.warning_requested) {
            ui.open_popup(WARNING);
        }
        let Some(_warning) = ui.begin_modal_popup(WARNING) else {
            return false;
        };
        ui.plain_text("Failed to edit dimension value.");
        if !expression_syntax_valid(&self.text) {
            ui.plain_text("The expression cannot be evaluated.");
        } else {
            ui.plain_text_wrapped(&self.refusal);
        }
        if ui.button("OK") || ui.is_key_pressed_no_repeat(Key::Enter) {
            ui.close_current_popup();
            self.warning_active = false;
            self.focus = true;
        }
        ui.same_line();
        if ui.button("Cancel") || ui.is_key_pressed_no_repeat(Key::Escape) {
            ui.close_current_popup();
            self.warning_active = false;
            return true;
        }
        false
    }
    fn open_at_pointer(
        &mut self,
        ui: &Ui,
        request: &GuiFrameRequest,
        dimension_positions: &[Option<crate::dimension_labels::LabelPosition>],
    ) {
        self.over_label = false;
        let state = &request.commands;
        if !(state.sketch_at_ready || state.dimension_tool_active)
            || ui.is_window_hovered_with_flags(crate::widget_abi::over_any_panel())
        {
            return;
        }
        let Some(hit) = overlap::dimension_hits(
            ui.io().mouse_pos,
            &request.commands.dimension_labels,
            dimension_positions,
            request.layout_scale(),
        ) else {
            return;
        };
        // At rest a label opens on a double-click; the running command takes a single one.
        let opens = if state.dimension_tool_active {
            ui.is_mouse_clicked(imgui::MouseButton::Left)
        } else {
            ui.is_mouse_double_clicked(imgui::MouseButton::Left)
        };
        self.over_label = state.dimension_tool_active || opens;
        if !opens {
            return;
        }
        match hit {
            overlap::DimensionHit::One(edit) => {
                let mouse = ui.io().mouse_pos;
                self.start(edit, mouse.map(|at| at + BESIDE_LABEL));
            }
            overlap::DimensionHit::Multiple(choices) => {
                self.overlap_chooser
                    .request(choices, ui.io().mouse_pos, &request.commands);
            }
        }
    }
}
fn expression_syntax_valid(source: &str) -> bool {
    crate::declarative::view_models::expression_syntax_valid(source)
}

#[cfg(test)]
mod tests {
    #[test]
    fn finished_sketch_closes_dimension_before_docking() {
        let mut editor = super::GuiDimensionValueEditor::default();
        editor.set_edit(Some(super::GuiDimensionEdit {
            sketch: 1,
            constraint: 2,
            name: "d0".into(),
            expression: "10 mm".into(),
            driven: false,
        }));
        editor.sync_before_docking(&crate::GuiCommandState::default());
        assert!(editor.open.is_none());
        assert!(!editor.driving_dock.is_requested());
    }

    use super::expression_syntax_valid;

    #[test]
    fn syntax_feedback_accepts_references_and_marks_incomplete_formulas() {
        for expression in ["2*6", "width * 2", "2 mm * 6", "radius"] {
            assert!(expression_syntax_valid(expression), "{expression:?}");
        }
        for expression in ["", "2*", "("] {
            assert!(!expression_syntax_valid(expression), "{expression:?}");
        }
    }
    #[test]
    fn dimension_line_hit_distance_is_limited_to_the_segment() {
        assert_eq!(
            super::overlap::line_distance([5., 3.], [0., 0.], [10., 0.]),
            3.
        );
        assert_eq!(
            super::overlap::line_distance([13., 4.], [0., 0.], [10., 0.]),
            5.
        );
        assert_eq!(
            super::overlap::line_distance([3., 4.], [0., 0.], [0., 0.]),
            5.
        );
    }
}
