// SPDX-License-Identifier: GPL-2.0-only
//! The typed fields of a property panel: a value, a refused value, or the value of an empty field.

use super::PropertyPanelEvent;
use super::{
    diagnostics::error_text, parameter_menu::draw_parameter_menu, recent_values::FieldValues,
};
use crate::{GuiAccessibleRole, widget_abi::StyleColorGuard};
use imgui::{StyleColor, Ui};
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::Dimension;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

thread_local! {
    static PENDING_FOCUS: RefCell<Option<String>> = const { RefCell::new(None) };
}

pub(super) fn set_pending_focus(id: Option<String>) {
    PENDING_FOCUS.with(|cell| *cell.borrow_mut() = id);
}

fn take_focus_for(id: &str) -> bool {
    PENDING_FOCUS.with(|cell| {
        let mut slot = cell.borrow_mut();
        if slot.as_deref() == Some(id) {
            *slot = None;
            true
        } else {
            false
        }
    })
}

/// What the owner of the panel says about its fields.
pub(super) struct FieldStates<'a> {
    pub(super) disabled: &'a BTreeSet<String>,
    refused: &'a BTreeSet<String>,
    locked: &'a BTreeSet<String>,
    live: &'a BTreeMap<String, String>,
    pub(super) parameters: &'a [(String, Dimension, String)],
    pub(super) lists: &'a BTreeSet<String>,
    /// The values that the user accepted before in this panel.
    pub(super) recent: Option<&'a FieldValues>,
}

impl<'a> FieldStates<'a> {
    pub(super) fn of(spec: &'a PropertyPanelSpec) -> Self {
        Self {
            disabled: &spec.disabled_fields,
            refused: &spec.refused_fields,
            locked: &spec.locked_fields,
            live: &spec.live_values,
            parameters: &spec.parameters,
            lists: &spec.list_fields,
            recent: None,
        }
    }

    /// Red text while the returned value lives, when the tool refused the value of the field.
    pub(super) fn refusal_color<'ui>(
        &self,
        ui: &'ui Ui,
        field: &str,
    ) -> Option<StyleColorGuard<'ui>> {
        let is_refused = self.refused.contains(field);
        is_refused.then(|| error_text(ui))
    }
}

/// Draw a text field; false when `control` is a different control. An empty field shows its live
/// value, and the first key replaces it.
pub(super) fn draw_text_input(
    ui: &Ui,
    control: &mut PanelControlSpec,
    fields: &FieldStates<'_>,
    events: &mut Vec<PropertyPanelEvent>,
) -> bool {
    let PanelControlSpec::TextInput {
        id,
        label,
        value,
        required,
    } = control
    else {
        return false;
    };
    render_text_input(ui, (id, label, *required), value, fields, events);
    true
}

fn render_text_input(
    ui: &Ui,
    (id, label, required): (&str, &str, bool),
    value: &mut String,
    fields: &FieldStates<'_>,
    events: &mut Vec<PropertyPanelEvent>,
) {
    let live = fields.live.get(id).map_or("", String::as_str);
    let name = format!("{label}{}##txt-{id}", if required { " *" } else { "" });
    let enabled = !fields.disabled.contains(id);
    if take_focus_for(id) {
        ui.set_keyboard_focus_here();
    }
    if text_field(ui, (&name, label), live, value, enabled) {
        let text = PanelValue::Text(value.clone());
        events.push(PropertyPanelEvent::changed(id, text));
    }
    finish_text_input(ui, (id, label, live), value, fields, events);
}

fn finish_text_input(
    ui: &Ui,
    (id, label, live): (&str, &str, &str),
    value: &mut String,
    fields: &FieldStates<'_>,
    events: &mut Vec<PropertyPanelEvent>,
) {
    format_mm_on_deactivate(ui, id, live, value, events);
    push_confirm(ui, events);
    if fields.locked.contains(id) {
        draw_lock(ui, label);
    }
}

fn format_mm_on_deactivate(
    ui: &Ui,
    id: &str,
    live: &str,
    value: &mut String,
    events: &mut Vec<PropertyPanelEvent>,
) {
    if ui.is_item_deactivated_after_edit()
        && live.ends_with(" mm")
        && let Ok(n) = value.trim().parse::<f64>()
        && n.is_finite()
    {
        *value = format!("{n:.3} mm");
        events.push(PropertyPanelEvent::changed(
            id,
            PanelValue::Text(value.clone()),
        ));
    }
}

/// A click chooses the old value, thus the first key replaces it (#4429).
fn text_field(
    ui: &Ui,
    (name, label): (&str, &str),
    live: &str,
    value: &mut String,
    enabled: bool,
) -> bool {
    ui.set_next_item_width(180.);
    let input = ui.input_text(name, value).hint(live);
    let changed = input.auto_select_all(true).build();
    let shown = if value.is_empty() { live } else { value };
    crate::accessibility::record_input(ui, label, shown, enabled);
    changed
}

/// A small padlock beside a field with a size that the pointer does not change.
fn draw_lock(ui: &Ui, label: &str) {
    ui.same_line();
    let side = ui.text_line_height();
    let [x, y] = ui.cursor_screen_pos();
    ui.dummy([side; 2]);
    crate::accessibility::record_last_item(
        ui,
        GuiAccessibleRole::StaticText,
        &format!("{label} is locked"),
        true,
    );
    let ink = ui.style_color(StyleColor::Text);
    let at = |across: f32, down: f32| [x + side * across, y + side * down];
    let list = ui.get_window_draw_list();
    let body = list.add_rect(at(0.2, 0.5), at(0.8, 0.95), ink);
    body.filled(true).build();
    let shackle = list.add_rect(at(0.32, 0.1), at(0.68, 0.6), ink);
    shackle.rounding(side * 0.18).build();
}

/// Draw a field for a size or an expression; false when `control` is a different control.
pub(super) fn draw_quantity_input(
    ui: &Ui,
    control: &mut PanelControlSpec,
    fields: &FieldStates<'_>,
    events: &mut Vec<PropertyPanelEvent>,
) -> bool {
    let PanelControlSpec::QuantityInput {
        id,
        label,
        dimension,
        expression,
        parameter_menu,
    } = control
    else {
        return false;
    };
    let meta = (id.as_str(), label.as_str(), *dimension, *parameter_menu);
    render_quantity_input(ui, meta, expression, fields, events);
    true
}

fn render_quantity_input(
    ui: &Ui,
    (id, label, dimension, parameter_menu): (&str, &str, Dimension, bool),
    expression: &mut String,
    fields: &FieldStates<'_>,
    events: &mut Vec<PropertyPanelEvent>,
) {
    let button = if parameter_menu { fx_width(ui) } else { 0.0 };
    let width = field_width(ui, label, button);
    let enabled = !fields.disabled.contains(id);
    if quantity_field(ui, (id, label), width, expression, enabled) {
        let val = PanelValue::Expression(expression.clone());
        events.push(PropertyPanelEvent::changed(id, val));
    }
    push_confirm(ui, events);
    if parameter_menu {
        draw_parameter_menu(ui, (id, label, dimension), fields, events);
    }
}

fn quantity_field(
    ui: &Ui,
    (id, label): (&str, &str),
    width: f32,
    text: &mut String,
    enabled: bool,
) -> bool {
    ui.set_next_item_width(width);
    let input = ui.input_text(format!("{label}##qty-{id}"), text);
    let changed = input.auto_select_all(true).build();
    crate::accessibility::record_input(ui, label, text, enabled);
    changed
}

/// Enter in the field that was drawn last accepts the panel, after the change of the field.
fn push_confirm(ui: &Ui, events: &mut Vec<PropertyPanelEvent>) {
    if enter_pressed(ui) {
        events.push(PropertyPanelEvent::Confirm);
    }
}

/// Whether the user ended the field that was drawn last with Enter.
pub(super) fn enter_pressed(ui: &Ui) -> bool {
    // The library ends the text input at Enter, thus the field has no focus in this frame.
    let keys = [imgui::Key::Enter, imgui::Key::KeypadEnter];
    let is_enter = keys.into_iter().any(|key| ui.is_key_pressed_no_repeat(key));
    is_enter && ui.is_item_deactivated()
}

/// The room for a field before its label and a button of `button` pixels.
fn field_width(ui: &Ui, label: &str, button: f32) -> f32 {
    let label = ui.calc_text_size(label)[0] + ui.clone_style().item_inner_spacing[0];
    fitted_width(ui.content_region_avail()[0], label + button)
}

/// The width of a field on a line of `line` pixels with `others` pixels after the field. A long
/// label makes the field smaller; before, the panel cut the button at the end of the line (#4432).
pub(crate) fn fitted_width(line: f32, others: f32) -> f32 {
    const USUAL: f32 = 160.0;
    const LEAST: f32 = 64.0;
    (line - others).clamp(LEAST, USUAL)
}

fn fx_width(ui: &Ui) -> f32 {
    let style = ui.clone_style();
    ui.calc_text_size("fx")[0] + 2.0 * style.frame_padding[0] + style.item_spacing[0]
}
