// SPDX-License-Identifier: GPL-2.0-only
//! The shared value editor for placed and previously authored dimensions.
use crate::accessible_controls::AccessibleControls;
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiFrameRequest, GuiShellAction};
use imgui::{InputTextCallback, Key, Ui};
mod insertion;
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
    name_place: insertion::NamePlace,
    focus: bool,
    warning_requested: bool,
    warning_active: bool,
    refusal: String,
    /// The user reads and types a decimal comma.
    decimal_comma: bool,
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
        self.text = self.window_text(&value.expression);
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
        self.prepare_open_edit(ui, request, dimension_positions);
        let state = &request.commands;
        self.sync_before_docking(state);
        let Some(edit) = self.open.clone() else {
            return;
        };
        if self.draw_editor_window(ui, state, &edit, actions) {
            self.close_editor(ui);
        }
    }
    fn prepare_open_edit(
        &mut self,
        ui: &Ui,
        request: &GuiFrameRequest,
        dimension_positions: &[Option<crate::dimension_labels::LabelPosition>],
    ) {
        self.closed_this_frame = false;
        let options = request.commands.sketch_options.as_ref();
        self.decimal_comma = options.is_some_and(|options| options.decimal_comma);
        self.open_at_pointer(ui, request, dimension_positions);
        self.open_requested(request, dimension_positions);
        if let Some((edit, position)) = self.overlap_chooser.panel(ui, &request.commands) {
            self.start(edit, position);
        }
    }
    fn draw_editor_window(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        edit: &GuiDimensionEdit,
        actions: &mut Vec<GuiShellAction>,
    ) -> bool {
        let title = if edit.driven { DRIVEN_TITLE } else { TITLE };
        let mut close = false;
        Self::fit_dockable(ui, title, self.position, SIZE);
        let mut window_open = true;
        let focus_window = self.focus;
        Self::dockable_window(ui, title, &mut window_open)
            .focused(focus_window)
            .build(|| {
                close = self.draw_editor_body(ui, state, title, edit, actions);
            });
        close || !window_open
    }
    fn draw_editor_body(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        title: &str,
        edit: &GuiDimensionEdit,
        actions: &mut Vec<GuiShellAction>,
    ) -> bool {
        ui.plain_text(format!("{title} : {}", edit.name));
        let entered = self.draw_value_input(ui, edit);
        let (confirmed, cancelled_by_button) = draw_editor_buttons(ui, edit, state);
        let mut close = false;
        if (entered || confirmed) && !edit.driven {
            close = self.submit_edit(state, edit, actions);
        }
        let cancelled = !self.warning_active
            && (cancelled_by_button || ui.is_key_pressed_no_repeat(Key::Escape));
        close || cancelled || self.warning(ui)
    }
    fn draw_value_input(&mut self, ui: &Ui, edit: &GuiDimensionEdit) -> bool {
        let refocus = std::mem::take(&mut self.focus);
        if refocus {
            ui.set_keyboard_focus_here();
        }
        let invalid = !edit.driven && !expression_syntax_valid(&self.document_text());
        let _red = invalid.then(|| ui.push_style_color(imgui::StyleColor::Text, INVALID_TEXT));
        let _gray = edit
            .driven
            .then(|| ui.push_style_color(imgui::StyleColor::FrameBg, DRIVEN_FIELD_BG));
        self.draw_text_field(ui, edit.driven);
        let is_active = ui.is_item_active();
        let accepted = is_enter_accepted(ui, self.warning_active);
        self.focus |= refocus && !is_active;
        self.insert_waiting_name(is_active);
        accepted
    }
    fn draw_text_field(&mut self, ui: &Ui, is_driven: bool) {
        let follow = insertion::FollowSelection(&mut self.name_place);
        let _changed = ui
            .input_text("##dimension-value", &mut self.text)
            .read_only(is_driven)
            .auto_select_all(true)
            .callback(InputTextCallback::ALWAYS, follow)
            .build();
        ui.tell_field("Value", &self.text);
    }
    fn window_text(&self, expression: &str) -> String {
        if self.decimal_comma {
            return crate::with_decimal_comma(expression);
        }
        expression.to_owned()
    }
    fn document_text(&self) -> String {
        if self.decimal_comma {
            return crate::decimal_comma::with_decimal_point(&self.text);
        }
        self.text.clone()
    }
    fn submit_edit(
        &mut self,
        state: &GuiCommandState,
        edit: &GuiDimensionEdit,
        actions: &mut Vec<GuiShellAction>,
    ) -> bool {
        let value = GuiDimensionValue {
            sketch: edit.sketch,
            constraint: edit.constraint,
            expression: self.document_text(),
        };
        let action = GuiShellAction::EditDimensionValue(value);
        if !action.dispatchable(state) {
            return false;
        }
        self.submitted = Some(edit.clone());
        actions.push(action);
        true
    }
    fn close_editor(&mut self, ui: &Ui) {
        self.set_edit(None);
        self.closed_this_frame = true;
        // Keyboard focus was this editor's; the sketch's own keys work again without a click.
        crate::widget_abi::release_keyboard_focus(ui);
    }
    fn start(&mut self, edit: GuiDimensionEdit, position: [f32; 2]) {
        self.text = self.window_text(&edit.expression);
        self.name_place = insertion::NamePlace::of(&self.text);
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
        let Some(_warning) = ui.modal_dialog(WARNING) else {
            return false;
        };
        ui.plain_text("Failed to edit dimension value.");
        if !expression_syntax_valid(&self.document_text()) {
            ui.plain_text("The expression cannot be evaluated.");
        } else {
            ui.plain_text_wrapped(&self.refusal);
        }
        self.draw_warning_buttons(ui)
    }
    fn draw_warning_buttons(&mut self, ui: &Ui) -> bool {
        if ui.push_button("OK") || ui.is_key_pressed_no_repeat(Key::Enter) {
            ui.close_current_popup();
            self.warning_active = false;
            self.focus = true;
        }
        ui.same_line();
        if ui.push_button("Cancel") || ui.is_key_pressed_no_repeat(Key::Escape) {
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
        let active = state.sketch_at_ready || state.dimension_tool_active;
        if !active || ui.is_window_hovered_with_flags(crate::widget_abi::over_any_panel()) {
            return;
        }
        let scale = request.layout_scale();
        let pos = ui.io().mouse_pos;
        if let Some(hit) =
            overlap::dimension_hits(pos, &state.dimension_labels, dimension_positions, scale)
        {
            self.handle_pointer_hit(ui, state, hit);
        }
    }
    /// The open edit takes the name of a different dimension below the pointer.
    fn gives_name(&mut self, ui: &Ui, hit: &overlap::DimensionHit) -> bool {
        let overlap::DimensionHit::One(clicked) = hit else {
            return false;
        };
        if !self.takes_name_of(clicked) {
            return false;
        }
        self.over_label = true;
        if ui.is_mouse_clicked(imgui::MouseButton::Left) {
            self.take_name(clicked);
        }
        true
    }
    fn handle_pointer_hit(&mut self, ui: &Ui, state: &GuiCommandState, hit: overlap::DimensionHit) {
        if self.gives_name(ui, &hit) {
            return;
        }
        let opens = is_label_opened(ui, state.dimension_tool_active);
        self.over_label = state.dimension_tool_active || opens;
        if !opens {
            return;
        }
        let mouse = ui.io().mouse_pos;
        match hit {
            overlap::DimensionHit::One(edit) => self.start(edit, mouse.map(|at| at + BESIDE_LABEL)),
            overlap::DimensionHit::Multiple(choices) => {
                self.overlap_chooser.request(choices, mouse, state);
            }
        }
    }
}
/// At rest a label opens on a double-click; the running command takes a single one.
fn is_label_opened(ui: &Ui, tool_is_active: bool) -> bool {
    match tool_is_active {
        true => ui.is_mouse_clicked(imgui::MouseButton::Left),
        false => ui.is_mouse_double_clicked(imgui::MouseButton::Left),
    }
}
fn is_enter_accepted(ui: &Ui, warning_active: bool) -> bool {
    !warning_active
        && (ui.is_item_active() || ui.is_item_deactivated())
        && (ui.is_key_pressed_no_repeat(Key::Enter)
            || ui.is_key_pressed_no_repeat(Key::KeypadEnter))
}
fn draw_editor_buttons(ui: &Ui, edit: &GuiDimensionEdit, state: &GuiCommandState) -> (bool, bool) {
    let disabled = ui.begin_disabled(edit.driven || state.transaction_open);
    let confirmed = crate::widget_abi::button(ui, "OK", [0.; 2]);
    drop(disabled);
    ui.same_line();
    let cancelled = crate::widget_abi::button(ui, "Cancel", [0.; 2]);
    (confirmed, cancelled)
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

    #[test]
    fn a_decimal_comma_is_only_in_the_text_of_the_editor() {
        let mut editor = super::GuiDimensionValueEditor {
            decimal_comma: true,
            ..Default::default()
        };
        editor.text = editor.window_text("7.5 mm * 2");
        assert_eq!(editor.text, "7,5 mm * 2");
        assert_eq!(editor.document_text(), "7.5 mm * 2");
        assert!(super::expression_syntax_valid(&editor.document_text()));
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
