// SPDX-License-Identifier: GPL-2.0-only

//! The size fields of the active 2D sketch tool (#4308, #4430).
//!
//! The user types a size without a click into its field. A field without a typed size shows the
//! size at the pointer. A size that no shape can have stays in its field in red.

use super::{DesktopRuntime, sketch_tool_input::panel_controls};
use oblikovati_command_core::{
    KeyInputEvent, PanelControlSpec, PanelValue, PhysicalKey, PropertyPanelSpec,
    SketchApplicationOptions, SketchPickCheck,
};
use oblikovati_workspace::DocumentFiles;
use std::collections::BTreeSet;

/// The field for a text, a name, or an equation; the other fields are sizes and counts.
const TEXT_FIELD: &str = "text";
/// The switch between a length with an angle and two distances.
const INPUT_MODE: &str = "cartesian";

/// The keys that the user typed for the active tool.
#[derive(Default)]
pub(super) struct SizeTyping {
    /// The size field that takes the keys, counted in panel order.
    field: usize,
    typed: String,
    /// The next character goes here after the key Home; otherwise it goes to the end.
    caret: Option<usize>,
    /// The next character replaces all of the text.
    replaces: bool,
    /// The field with a size that the tool refused.
    refused: Option<&'static str>,
    /// True after a zero-radius / degenerate pick without a field error so digits pass to aliases.
    pub(super) alias_passthrough: bool,
}

/// One field of the tool panel that takes typed text.
#[derive(Clone)]
struct SizeField {
    id: String,
    label: String,
    value: String,
    /// The tool also works without this value.
    optional: bool,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Put one key into the size field of the active tool; false when no sketch tool takes keys, and
    /// for the release of a key, which the window must always get to end its key repeat.
    pub(super) fn type_into_sketch_tool(&mut self, event: &KeyInputEvent) -> bool {
        if self.active_sketch_tool().is_none() {
            return false;
        }
        let is_enter = matches!(event.key, PhysicalKey::Enter | PhysicalKey::KeypadEnter);
        // The keys of a value must not go to the angle that the question covers.
        let is_covered = self.frame.transform.page.is_some() && !is_enter;
        if event.pressed && !is_covered {
            self.handle_sketch_tool_key(event);
        }
        event.pressed
    }

    fn handle_sketch_tool_key(&mut self, event: &KeyInputEvent) {
        match event.key {
            PhysicalKey::Tab => self.go_to_next_size(),
            PhysicalKey::Enter | PhysicalKey::KeypadEnter => {
                if !self.answer_question_with_key() {
                    self.enter_typed_size();
                }
            }
            PhysicalKey::Backspace => {
                self.frame.sketch_input.typing.remove_character();
                self.show_typed_size();
            }
            PhysicalKey::Comma => self.type_character(self.typed_comma()),
            PhysicalKey::A if event.modifiers.ctrl => {
                self.frame.sketch_input.typing.replaces = true;
            }
            _ => self.handle_text_key(event),
        }
    }

    fn handle_text_key(&mut self, event: &KeyInputEvent) {
        let typing = &mut self.frame.sketch_input.typing;
        match event.key {
            PhysicalKey::Home => typing.caret = Some(0),
            PhysicalKey::End => typing.caret = None,
            _ => {
                if let Some(character) = typed_character(event) {
                    self.type_character(character);
                }
            }
        }
    }

    /// The status names the next field, because the keys go there without a click. A step with one
    /// field keeps its prompt.
    fn go_to_next_size(&mut self) {
        if let Some(left) = self.typed_field().filter(|field| field.optional) {
            self.workspace.complete_sketch_size(&left.id);
        }
        let typing = &mut self.frame.sketch_input.typing;
        typing.field += 1;
        typing.typed.clear();
        typing.caret = None;
        typing.replaces = false;
        self.show_sketch_tool_panel();
        let has_next = self.size_fields().len() > 1;
        if let Some(field) = self.typed_field().filter(|_| has_next) {
            self.status_message = format!("{}: {}", field.label, field.value);
        }
    }

    fn type_character(&mut self, character: char) {
        if self.keeps_selected_zero(character) || self.ignores_typed_sizes() {
            return;
        }
        self.frame.sketch_input.typing.add_character(character);
        self.show_typed_size();
    }

    /// Dimension Input is a part of the heads-up display, thus it is off when the display is off.
    pub(super) fn takes_size_input(&self) -> bool {
        let options = self.workspace.sketch_options();
        options.heads_up_display && options.dimension_input
    }

    /// Without Dimension Input in the HUD Settings, a size goes only into a field that the user
    /// clicked. A text is not a size.
    fn ignores_typed_sizes(&self) -> bool {
        let is_text = |field: &SizeField| field.id == TEXT_FIELD;
        !self.takes_size_input() && !self.typed_field().is_some_and(|field| is_text(&field))
    }

    /// HUD Settings: a tool with a length and an angle takes a horizontal and a vertical distance
    /// in Cartesian Coordinates.
    pub(super) fn follow_dimension_input_mode(&mut self) {
        let options = self.workspace.sketch_options();
        let is_shown = options.heads_up_display && options.dimension_input;
        let is_cartesian = is_shown && options.dimension_input_cartesian;
        let shown = self.size_field_ids();
        if self.active_sketch_tool().is_none() || shown.is_empty() {
            return;
        }
        let mode = PanelValue::Toggle(is_cartesian);
        self.workspace.edit_active_tool_field(INPUT_MODE, mode);
        if self.size_field_ids() != shown {
            self.show_sketch_tool_panel();
        }
    }

    fn size_field_ids(&self) -> Vec<String> {
        let fields = self.size_fields().into_iter();
        fields.map(|field| field.id).collect()
    }

    /// The active tool also follows the new choice.
    pub(super) fn change_sketch_options(
        &mut self,
        options: &SketchApplicationOptions,
    ) -> Result<(), String> {
        self.workspace.set_sketch_options(options.clone())?;
        self.follow_dimension_input_mode();
        Ok(())
    }

    /// The zero of Rotate is selected before the user types. A minus in place of the zero has no
    /// effect (rotate-10); Home and minus make an angle negative.
    fn keeps_selected_zero(&self, character: char) -> bool {
        character == '-'
            && self.frame.sketch_input.typing.typed.is_empty()
            && self.is_rotating()
            && self.waits_for_transform_value()
    }

    /// Many keyboards and countries use a decimal comma, but the expressions of the application
    /// have a decimal point. A text keeps its comma.
    fn typed_comma(&self) -> char {
        let is_text = self
            .typed_field()
            .is_some_and(|field| field.id == TEXT_FIELD);
        if is_text { ',' } else { '.' }
    }

    fn size_fields(&self) -> Vec<SizeField> {
        let tool = self.workspace.repl().active_tool();
        let controls = tool.map(|tool| panel_controls(tool.panel_spec()));
        controls
            .into_iter()
            .flatten()
            .filter_map(size_field)
            .collect()
    }

    /// The field that takes the keys.
    fn typed_field(&self) -> Option<SizeField> {
        let fields = self.size_fields();
        let index = self.frame.sketch_input.typing.field % fields.len().max(1);
        fields.get(index).cloned()
    }

    /// The next key continues the text that a click put into the field, such as `d69`, and does not
    /// replace it (scale-18).
    pub(super) fn continue_typed_size(&mut self, field: &str, text: &str) {
        if self.typed_field().is_some_and(|typed| typed.id == field) {
            let typing = &mut self.frame.sketch_input.typing;
            typing.typed = text.to_owned();
            typing.caret = None;
            typing.replaces = false;
        }
    }

    fn show_typed_size(&mut self) {
        let Some(field) = self.typed_field() else {
            return;
        };
        let typed = self.frame.sketch_input.typing.typed.clone();
        let status = format!("{}: {typed}", field.label);
        let value = PanelValue::Expression(typed);
        let step = self.workspace.edit_active_tool_field(&field.id, value);
        self.frame.sketch_input.typing.refused = self.refused_while_typing();
        self.show_sketch_tool_panel();
        self.status_message = if step.error.is_empty() {
            status
        } else {
            step.error
        };
    }

    /// The field with a size that the tool will refuse. It is red before the user presses Enter.
    fn refused_while_typing(&mut self) -> Option<&'static str> {
        let cursor = self.sketch_cursor()?;
        let (point, radius) = self.sketch_position(cursor).ok()?;
        match self.workspace.check_sketch_pick(point, radius) {
            SketchPickCheck::Refused { field, .. } => field,
            _ => None,
        }
    }

    /// Enter after a typed size also takes the position under the cursor, because a length needs a
    /// direction. Enter without a typed size finishes the tool.
    fn enter_typed_size(&mut self) {
        let typed = !self.frame.sketch_input.typing.typed.is_empty();
        let mut fields = self.size_fields().into_iter();
        let has_size = typed || fields.any(|field| field.optional && !field.value.is_empty());
        let cursor = self.sketch_cursor();
        let has_start = self.offset_waits_for_position() || !self.sketch_picks("points").is_empty();
        let takes_cursor = has_size && !self.waits_for_transform_value() && has_start;
        match cursor.filter(|_| takes_cursor) {
            Some(cursor) => self.give_sketch_click(cursor),
            None => self.finish_sketch_tool(typed),
        }
    }

    /// True when the pick gives no shape, thus the tool must not take it.
    pub(super) fn stops_sketch_step(
        &mut self,
        command: &str,
        (point, radius): ([f64; 2], f64),
    ) -> bool {
        match self.workspace.check_sketch_pick(point, radius) {
            SketchPickCheck::Fits => return false,
            SketchPickCheck::DrawsNothing => {
                let sizes = self.kept_sizes();
                self.frame.sketch_input.typing = SizeTyping::default();
                self.restart_sketch_tool(command, Some(sizes));
                self.show_sketch_tool_panel();
            }
            SketchPickCheck::Refused { field, reason } => self.refuse_size(field, reason),
            SketchPickCheck::StepsBack => self.step_back(),
        }
        true
    }

    /// Remove the last pick and all typed sizes of the tool, thus the user gives them again.
    fn step_back(&mut self) {
        self.clear_optional_sizes();
        let step = self.workspace.submit_command_line("undo");
        self.clear_optional_sizes();
        self.frame.sketch_input.typing = SizeTyping::default();
        self.show_sketch_tool_panel();
        if !step.error.is_empty() {
            self.status_message = step.error;
        }
    }

    /// Clear the fields of this step that the pointer can also give.
    fn clear_optional_sizes(&mut self) {
        let typed = self.size_fields().into_iter().filter(|it| it.optional);
        for field in typed {
            let empty = PanelValue::Expression(String::new());
            self.workspace.edit_active_tool_field(&field.id, empty);
        }
    }

    /// The step stays active. The user types again and does not have to delete the old text.
    fn refuse_size(&mut self, field: Option<&'static str>, reason: Option<String>) {
        let typing = &mut self.frame.sketch_input.typing;
        typing.refused = field;
        typing.replaces = true;
        if field.is_none() && reason.is_none() {
            typing.alias_passthrough = true;
        }
        self.show_sketch_tool_panel();
        if let Some(reason) = reason {
            self.status_message = reason;
        }
    }

    /// Escape first removes the size that the user types. The next Escape ends the tool.
    pub(super) fn clear_typed_size(&mut self) -> bool {
        let typing = &self.frame.sketch_input.typing;
        // Enter did not accept this text, thus it is not a size in work: Escape ends Offset at once.
        let was_refused = self.offset_is_active() && typing.replaces && typing.refused.is_some();
        if typing.typed.is_empty() || was_refused || self.active_sketch_tool().is_none() {
            return false;
        }
        let Some(field) = self.typed_field().filter(|field| field.optional) else {
            return false;
        };
        let typing = &mut self.frame.sketch_input.typing;
        typing.typed.clear();
        typing.refused = None;
        let empty = PanelValue::Expression(String::new());
        self.workspace.edit_active_tool_field(&field.id, empty);
        self.show_sketch_tool_panel();
        true
    }

    /// The typed sizes that the user completed with Tab.
    fn locked_sizes(&self) -> BTreeSet<String> {
        let typing = &self.frame.sketch_input.typing;
        let in_work = self.typed_field().filter(|_| !typing.typed.is_empty());
        let in_work = in_work.map(|field| field.id);
        let sizes = self.size_fields().into_iter();
        let locked = sizes.filter(|it| it.optional && !it.value.is_empty());
        let ids = locked.map(|field| field.id);
        ids.filter(|id| Some(id) != in_work.as_ref()).collect()
    }

    /// Add the size at the pointer and the refused field to the panel of the tool.
    pub(super) fn describe_sizes(&self, spec: &mut PropertyPanelSpec) {
        let refused = self.frame.sketch_input.typing.refused;
        spec.refused_fields.extend(refused.map(str::to_owned));
        spec.locked_fields = self.locked_sizes();
        spec.live_values = self.sizes_for_fields();
    }
}

impl SizeTyping {
    fn add_character(&mut self, character: char) {
        if std::mem::take(&mut self.replaces) {
            self.typed.clear();
            self.caret = None;
        }
        let Some(caret) = self.caret.as_mut() else {
            self.typed.push(character);
            return;
        };
        // The typed characters of a size are letters, digits and operators of one byte or more.
        self.typed.insert(*caret, character);
        *caret += character.len_utf8();
    }

    fn remove_character(&mut self) {
        let Some(caret) = self.caret else {
            self.typed.pop();
            return;
        };
        if let Some((start, _)) = self.typed[..caret].char_indices().next_back() {
            self.typed.remove(start);
            self.caret = Some(start);
        }
    }
}

fn size_field(control: PanelControlSpec) -> Option<SizeField> {
    let (id, label, value, optional) = match control {
        PanelControlSpec::QuantityInput {
            id,
            label,
            expression,
            ..
        } => (id, label, expression, false),
        PanelControlSpec::TextInput {
            id,
            label,
            value,
            required,
        } => (id, label, value, !required),
        _ => return None,
    };
    Some(SizeField::new(id, label, value, optional))
}

impl SizeField {
    const fn new(id: String, label: String, value: String, optional: bool) -> Self {
        Self {
            id,
            label,
            value,
            optional,
        }
    }
}

/// The router gives letters and digits; an expression also needs the operators.
fn typed_character(event: &KeyInputEvent) -> Option<char> {
    event.text.or(match event.key {
        PhysicalKey::Period | PhysicalKey::KeypadDecimal => Some('.'),
        PhysicalKey::Minus | PhysicalKey::KeypadSubtract => Some('-'),
        PhysicalKey::KeypadAdd => Some('+'),
        PhysicalKey::Slash | PhysicalKey::KeypadDivide => Some('/'),
        PhysicalKey::KeypadMultiply => Some('*'),
        PhysicalKey::Space => Some(' '),
        _ => None,
    })
}
