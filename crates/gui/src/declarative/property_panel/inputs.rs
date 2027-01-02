// SPDX-License-Identifier: GPL-2.0-only
//! The typed fields of a property panel: a value, a refused value, or the value of an empty field.

use super::PropertyPanelEvent;
use super::count_field::{self, arrows_width};
use super::{
    diagnostics::error_text, parameter_menu::draw_parameter_menu, recent_values::FieldValues,
    table_titles::TableOrder,
};
use crate::{
    GuiAccessibleRole, accessible_controls::AccessibleControls,
    declarative::accessible_values::record_input_box, widget_abi::StyleColorGuard,
};
use imgui::{InputTextCallback, StyleColor, Ui};
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::{Diagnostic, Dimension};
use std::collections::{BTreeMap, BTreeSet};

/// What the panel adds to the fields of its tool in one frame.
#[derive(Clone, Copy, Default)]
pub(super) struct PanelHints<'a> {
    /// The values that the user accepted before in this panel.
    pub(super) recent: Option<&'a FieldValues>,
    /// The field that gets the keyboard in this frame.
    pub(super) focus: Option<&'a str>,
    pub(super) trail: Option<&'a super::left_field::FieldTrail>,
    pub(super) picks: Option<&'a super::pick_names::PickNames>,
    kept: Option<&'a super::kept_field::KeptField>,
}

impl<'a> PanelHints<'a> {
    pub(super) fn of_frame(
        recent: Option<&'a FieldValues>,
        focus: Option<&'a str>,
        trail: &'a super::left_field::FieldTrail,
    ) -> Self {
        Self {
            recent,
            focus,
            trail: Some(trail),
            picks: None,
            kept: None,
        }
    }

    /// The same hints with the names of the picks, and with the field that must stay in the view.
    pub(super) const fn with_picks(
        self,
        picks: &'a super::pick_names::PickNames,
        kept: &'a super::kept_field::KeptField,
    ) -> Self {
        Self {
            picks: Some(picks),
            kept: Some(kept),
            ..self
        }
    }

    /// Keep the field `id` in the view, when it is the one that the user works with.
    pub(super) fn hold(&self, ui: &Ui, id: &str, top: f32) {
        if let Some(kept) = self.kept {
            kept.hold(ui, id, top);
        }
    }

    /// Give the keyboard to the field that comes next, when it must have it.
    fn give_focus(&self, ui: &Ui, field: &str) {
        if self.focus == Some(field) {
            ui.set_keyboard_focus_here();
        }
    }

    fn note(&self, ui: &Ui, field: &str, enabled: bool) {
        if let Some(trail) = self.trail {
            trail.note(ui, field, enabled);
        }
    }
}

/// What the owner of the panel says about its fields.
pub(super) struct FieldStates<'a> {
    pub(super) disabled: &'a BTreeSet<String>,
    refused: &'a BTreeSet<String>,
    locked: &'a BTreeSet<String>,
    live: &'a BTreeMap<String, String>,
    results: &'a BTreeMap<String, String>,
    pub(super) parameters: &'a [(String, Dimension, String)],
    pub(super) lists: &'a BTreeSet<String>,
    pub(super) sliders: &'a BTreeMap<String, [f64; 2]>,
    pub(super) sorted_tables: &'a BTreeMap<String, TableOrder>,
    pub(super) hints: PanelHints<'a>,
    diagnostics: &'a [Diagnostic],
    /// Whether the OK button is available.
    pub(super) can_ok: bool,
}

impl<'a> FieldStates<'a> {
    pub(super) fn of(spec: &'a PropertyPanelSpec) -> Self {
        Self {
            disabled: &spec.disabled_fields,
            refused: &spec.refused_fields,
            locked: &spec.locked_fields,
            live: &spec.live_values,
            results: &spec.expression_values,
            parameters: &spec.parameters,
            lists: &spec.list_fields,
            sliders: &spec.sliders,
            sorted_tables: &spec.sorted_tables,
            hints: PanelHints::default(),
            diagnostics: &spec.diagnostics,
            can_ok: true,
        }
    }

    pub(super) fn with(self, hints: PanelHints<'a>, can_ok: bool) -> Self {
        Self {
            hints,
            can_ok,
            ..self
        }
    }

    /// Tell why the tool refused the value of the field that was drawn last (scale-17), or the
    /// result of its expression (scale-15).
    fn tell_value(&self, ui: &Ui, field: &str) {
        let is_about = |it: &&Diagnostic| {
            let defect = it.defect.as_ref();
            defect.is_some_and(|defect| defect.entity == field)
        };
        let reason = self.diagnostics.iter().find(is_about);
        let text = reason.map(|reason| &reason.message);
        let text = text.or_else(|| self.results.get(field));
        if let Some(text) = text.filter(|_| ui.is_item_hovered()) {
            ui.tip_text(text);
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
    fields.hints.give_focus(ui, id);
    if text_field(ui, (&name, label), live, value, enabled) {
        let text = PanelValue::Text(value.clone());
        events.push(PropertyPanelEvent::changed(id, text));
    }
    fields.hints.note(ui, id, enabled);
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
    let shown_name = name.split("##").next().unwrap_or(name);
    let [line, others] = room_and_label(ui, shown_name);
    let width = width_up_to(180.0, line, others);
    ui.set_next_item_width(width);
    let input = ui.input_text(name, value).hint(live);
    let changed = input.auto_select_all(true).build();
    let shown = if value.is_empty() { live } else { value };
    record_input_box(ui, label, (shown, width), enabled);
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

fn draw_field_menu(
    ui: &Ui,
    (id, label, dimension): (&str, &str, Dimension),
    has_value: bool,
    fields: &FieldStates<'_>,
    events: &mut Vec<PropertyPanelEvent>,
) {
    // An empty field waits for a step of the tool, and its menu already helps (rotate-12).
    let _off = ui.begin_disabled(fields.disabled.contains(id) && has_value);
    draw_parameter_menu(ui, (id, label, dimension), fields, events);
}

fn render_quantity_input(
    ui: &Ui,
    (id, label, dimension, parameter_menu): (&str, &str, Dimension, bool),
    expression: &mut String,
    fields: &FieldStates<'_>,
    events: &mut Vec<PropertyPanelEvent>,
) {
    let is_count = count_field::is_count(dimension, expression);
    let width = field_width(ui, label, buttons_width(ui, is_count, parameter_menu));
    let count = (&mut *expression, is_count);
    edit_quantity(ui, (id, label, width), count, fields, events);
    if parameter_menu {
        let meta = (id, label, dimension);
        draw_field_menu(ui, meta, !expression.is_empty(), fields, events);
    }
}

fn edit_quantity(
    ui: &Ui,
    (id, label, width): (&str, &str, f32),
    (expression, is_count): (&mut String, bool),
    fields: &FieldStates<'_>,
    events: &mut Vec<PropertyPanelEvent>,
) {
    let enabled = !fields.disabled.contains(id);
    let _off = ui.begin_disabled(!enabled);
    fields.hints.give_focus(ui, id);
    let typed = quantity_field(ui, (id, label), width, expression, enabled);
    fields.hints.note(ui, id, enabled);
    fields.tell_value(ui, id);
    push_confirm(ui, events);
    if (is_count && enabled && count_field::draw_arrows(ui, id, label, expression)) || typed {
        push_quantity(id, expression, events);
    }
}

/// Enter accepts the panel after the change of the field.
fn push_quantity(id: &str, expression: &str, events: &mut Vec<PropertyPanelEvent>) {
    let value = PanelValue::Expression(expression.to_owned());
    let confirm = events.pop_if(|event| *event == PropertyPanelEvent::Confirm);
    events.push(PropertyPanelEvent::changed(id, value));
    events.extend(confirm);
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
    let input = input.callback(InputTextCallback::HISTORY, count_field::CountKeys);
    let changed = input.auto_select_all(true).build();
    record_input_box(ui, label, (text, width), enabled);
    if let Some(tip) = field_tip(label).filter(|_| ui.is_item_hovered()) {
        ui.tip_text(tip);
    }
    changed
}

/// The full name of a field with a short label.
fn field_tip(label: &str) -> Option<&'static str> {
    (label == "Sides").then_some("Number of Sides")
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
    let [line, label] = room_and_label(ui, label);
    fitted_width(line, label + button)
}

/// The pixels to the end of the line, and the pixels of `label` after a field.
fn room_and_label(ui: &Ui, label: &str) -> [f32; 2] {
    let label = ui.calc_text_size(label)[0] + ui.clone_style().item_inner_spacing[0];
    [ui.content_region_avail()[0], label]
}

/// The width of a field on a line of `line` pixels with `others` pixels after the field. A long
/// label makes the field smaller; before, the panel cut the button at the end of the line (#4432).
pub(crate) fn fitted_width(line: f32, others: f32) -> f32 {
    width_up_to(160.0, line, others)
}

fn width_up_to(usual: f32, line: f32, others: f32) -> f32 {
    const LEAST: f32 = 64.0;
    (line - others).clamp(LEAST, usual)
}

/// The room for the arrows of a count and for the button of the parameters.
fn buttons_width(ui: &Ui, is_count: bool, parameter_menu: bool) -> f32 {
    let arrows = if is_count { arrows_width(ui) } else { 0.0 };
    let menu = if parameter_menu { fx_width(ui) } else { 0.0 };
    arrows + menu
}

fn fx_width(ui: &Ui) -> f32 {
    let style = ui.clone_style();
    ui.calc_text_size("fx")[0] + 2.0 * style.frame_padding[0] + style.item_spacing[0]
}
