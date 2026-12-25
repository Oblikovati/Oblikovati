// SPDX-License-Identifier: GPL-2.0-only
//! Stateless ImGui control, diagnostic, and lifecycle action renderers for [`PropertyPanelSpec`].

use super::{CustomViewDrawer, PropertyPanelEvent};
use crate::accessible_controls::AccessibleControls;
use imgui::{CollapsingHeader, StyleColor, Ui};
use oblikovati_command_core::{
    CustomViewId, PanelControlSpec, PanelPreset, PanelSection, PanelValue, PropertyPanelSpec,
    SelectorKind,
};
use oblikovati_foundation::{Diagnostic, Severity};
use std::collections::BTreeSet;

pub(super) fn draw_presets(ui: &Ui, presets: &[PanelPreset], events: &mut Vec<PropertyPanelEvent>) {
    if presets.is_empty() {
        return;
    }
    ui.muted_text("Presets");
    for (idx, preset) in presets.iter().enumerate() {
        draw_preset_button(ui, idx, preset, events);
    }
    ui.separator();
}

fn draw_preset_button(
    ui: &Ui,
    idx: usize,
    preset: &PanelPreset,
    events: &mut Vec<PropertyPanelEvent>,
) {
    if idx > 0 {
        ui.same_line();
    }
    let clicked = ui.small_push_button(format!("{}##panel-preset-{idx}", preset.name));
    crate::accessibility::record_last_item(
        ui,
        crate::GuiAccessibleRole::Button,
        &preset.name,
        true,
    );
    if !clicked {
        return;
    }
    events.push(PropertyPanelEvent::PresetSelected(preset.name.clone()));
    for (field_id, value) in &preset.values {
        events.push(PropertyPanelEvent::FieldChanged {
            field_id: field_id.clone(),
            value: value.clone(),
        });
    }
}

pub(super) fn draw_section(
    ui: &Ui,
    section: &mut PanelSection,
    [disabled, refused]: [&BTreeSet<String>; 2],
    active_selector: &mut Option<String>,
    custom_drawer: &mut Option<CustomViewDrawer<'_>>,
    events: &mut Vec<PropertyPanelEvent>,
) {
    let header_label = format!("{}##section-{}", section.title, section.id);
    let opened = CollapsingHeader::new(&header_label)
        .default_open(!section.collapsed)
        .build(ui);
    let role = crate::GuiAccessibleRole::Button;
    crate::accessibility::record_last_item_checked(ui, role, &section.title, true, Some(opened));
    // The host sends the section as closed again after each change, thus only the click tells that
    // the user opens it now. Without this the panel jumped back here at each change (#4432).
    if opened && ui.is_item_toggled_open() {
        // The controls of the last section are below the visible part of the panel.
        ui.set_scroll_here_y_with_ratio(0.);
    }
    section.collapsed = !opened;
    if !opened {
        return;
    }
    for control in &mut section.controls {
        let is_disabled = disabled.contains(control.id());
        let _state = ui.begin_disabled(is_disabled);
        let is_wrong = matches!(control, PanelControlSpec::QuantityInput { .. })
            && refused.contains(control.id());
        let _red = is_wrong.then(|| super::diagnostics::error_text(ui));
        draw_control(ui, control, active_selector, custom_drawer, events);
    }
}

fn draw_control(
    ui: &Ui,
    control: &mut PanelControlSpec,
    active_selector: &mut Option<String>,
    custom_drawer: &mut Option<CustomViewDrawer<'_>>,
    events: &mut Vec<PropertyPanelEvent>,
) {
    match control {
        PanelControlSpec::Selector {
            id,
            label,
            kind,
            min_count,
            max_count,
            selected_count,
        } => draw_selector(
            ui,
            (id, label, *kind),
            (*min_count, *max_count, selected_count),
            active_selector,
            events,
        ),
        PanelControlSpec::QuantityInput {
            id,
            label,
            expression,
            parameter_menu,
            ..
        } => draw_quantity_input(ui, id, label, expression, *parameter_menu, events),
        PanelControlSpec::EnumChoice {
            id,
            label,
            options,
            selected,
            radio,
        } => draw_enum_choice(ui, id, label, options, selected, *radio, events),
        other => draw_simple_control(ui, other, custom_drawer, events),
    }
}

fn draw_simple_control(
    ui: &Ui,
    control: &mut PanelControlSpec,
    custom_drawer: &mut Option<CustomViewDrawer<'_>>,
    events: &mut Vec<PropertyPanelEvent>,
) {
    match control {
        PanelControlSpec::Toggle { id, label, checked } => {
            if draw_check_box(ui, id, label, checked) {
                events.push(PropertyPanelEvent::FieldChanged {
                    field_id: id.clone(),
                    value: PanelValue::Toggle(*checked),
                });
            }
        }
        PanelControlSpec::TextInput {
            id,
            label,
            value,
            required,
        } => draw_text_input(ui, id, label, value, *required, events),
        PanelControlSpec::CustomView { label, view_id, .. } => {
            draw_custom_view(ui, label, view_id, custom_drawer);
        }
        other => super::table::draw_button_or_table(ui, other, events),
    }
}

fn draw_check_box(ui: &Ui, id: &str, label: &str, checked: &mut bool) -> bool {
    let changed = ui.check_row(format!("{label}##{id}"), checked);
    crate::accessibility::record_last_item_checked(
        ui,
        crate::GuiAccessibleRole::CheckBox,
        label,
        true,
        Some(*checked),
    );
    changed
}

/// The box that shows or hides the result in the view while the panel is open.
pub(super) fn draw_preview_switch(ui: &Ui, shown: &mut bool) {
    draw_check_box(ui, "panel-preview", "Preview", shown);
}

fn draw_custom_view(
    ui: &Ui,
    label: &str,
    view_id: &CustomViewId,
    custom_drawer: &mut Option<CustomViewDrawer<'_>>,
) {
    if let Some(drawer) = custom_drawer.as_deref_mut() {
        drawer(ui, view_id);
    } else {
        ui.muted_text(format!("{label} [{}]", view_id.0));
    }
    crate::accessibility::record_last_item(ui, crate::GuiAccessibleRole::StaticText, label, true);
}

fn draw_selector(
    ui: &Ui,
    meta: (&str, &str, SelectorKind),
    counts: (usize, Option<usize>, &mut usize),
    active_selector: &mut Option<String>,
    events: &mut Vec<PropertyPanelEvent>,
) {
    let (id, label, kind) = meta;
    let (min_count, max_count, selected_count) = counts;
    let range = match max_count {
        Some(max) => format!("{selected_count}/{max}"),
        None => format!("{selected_count} (min {min_count})"),
    };
    let is_active = active_selector.as_deref() == Some(id);
    let _color = is_active.then(|| {
        crate::widget_abi::push_style_color(
            ui,
            StyleColor::Button,
            ui.style_color(StyleColor::ButtonActive),
        )
    });
    let clicked = ui.push_button(format!("{label}: {range}##sel-{id}"));
    let role = crate::GuiAccessibleRole::Button;
    crate::accessibility::record_last_value(ui, role, label, &range, true);
    if clicked {
        *active_selector = Some(id.to_owned());
        events.push(PropertyPanelEvent::SelectorActivated {
            field_id: id.to_owned(),
            kind,
        });
    }
    if *selected_count > 0 && draw_clear_button(ui, id, label) {
        *selected_count = 0;
        events.push(PropertyPanelEvent::FieldChanged {
            field_id: id.to_owned(),
            value: PanelValue::Selection(Vec::new()),
        });
    }
}

/// Remove all items of a selection field in one step.
fn draw_clear_button(ui: &Ui, id: &str, label: &str) -> bool {
    ui.same_line();
    ui.sign_button(format!("x##clear-{id}"), &format!("Clear {label}"), [0.; 2])
}

fn draw_quantity_input(
    ui: &Ui,
    id: &str,
    label: &str,
    expression: &mut String,
    parameter_menu: bool,
    events: &mut Vec<PropertyPanelEvent>,
) {
    let button = if parameter_menu { fx_width(ui) } else { 0.0 };
    ui.set_next_item_width(field_width(ui, label, button));
    let changed = ui
        .input_text(format!("{label}##qty-{id}"), expression)
        .build();
    crate::accessibility::record_input(ui, label, expression, true);
    if changed {
        events.push(PropertyPanelEvent::FieldChanged {
            field_id: id.to_owned(),
            value: PanelValue::Expression(expression.clone()),
        });
    }
    push_confirm(ui, events);
    if parameter_menu {
        draw_parameter_menu(ui, id);
    }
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

fn draw_parameter_menu(ui: &Ui, id: &str) {
    ui.same_line();
    if ui.small_push_button(format!("fx##fx-{id}")) {
        ui.open_popup(format!("##fx-popup-{id}"));
    }
    if let Some(_popup) = ui.popup_menu(format!("##fx-popup-{id}")) {
        ui.muted_text("Enter expression or parameter name");
    }
}

fn draw_enum_choice(
    ui: &Ui,
    id: &str,
    label: &str,
    options: &[String],
    selected: &mut String,
    radio: bool,
    events: &mut Vec<PropertyPanelEvent>,
) {
    if radio {
        draw_radio_choice(ui, id, label, options, selected, events);
        return;
    }
    draw_combo_choice(ui, id, label, options, selected, events);
}

fn draw_radio_choice(
    ui: &Ui,
    id: &str,
    label: &str,
    options: &[String],
    selected: &mut String,
    events: &mut Vec<PropertyPanelEvent>,
) {
    ui.plain_text(label);
    crate::accessibility::record_last_item(ui, crate::GuiAccessibleRole::StaticText, label, true);
    for (idx, opt) in options.iter().enumerate() {
        if idx > 0 {
            continue_line(ui, opt);
        }
        draw_radio_option(ui, id, idx, opt, selected, events);
    }
}

/// Stay on this line while the next option fits in the panel.
fn continue_line(ui: &Ui, option: &str) {
    ui.same_line();
    let mark = ui.frame_height() + ui.clone_style().item_inner_spacing[0];
    if ui.content_region_avail()[0] < mark + ui.calc_text_size(option)[0] {
        ui.new_line();
    }
}

fn push_choice_event(
    id: &str,
    opt: &str,
    selected: &mut String,
    events: &mut Vec<PropertyPanelEvent>,
) {
    *selected = opt.to_owned();
    events.push(PropertyPanelEvent::FieldChanged {
        field_id: id.to_owned(),
        value: PanelValue::Choice(opt.to_owned()),
    });
}

fn draw_radio_option(
    ui: &Ui,
    id: &str,
    idx: usize,
    opt: &str,
    selected: &mut String,
    events: &mut Vec<PropertyPanelEvent>,
) {
    let is_selected = selected == opt;
    let clicked = ui.radio_row(format!("{opt}##rad-{id}-{idx}"), is_selected);
    let checked = Some(is_selected || clicked);
    let role = crate::GuiAccessibleRole::RadioButton;
    crate::accessibility::record_last_item_checked(ui, role, opt, true, checked);
    if clicked {
        push_choice_event(id, opt, selected, events);
    }
}

fn draw_combo_choice(
    ui: &Ui,
    id: &str,
    label: &str,
    options: &[String],
    selected: &mut String,
    events: &mut Vec<PropertyPanelEvent>,
) {
    ui.set_next_item_width(160.);
    let mut current = options.iter().position(|o| o == selected).unwrap_or(0);
    let shown = options.get(current).map_or("", String::as_str);
    let list = ui.drop_list(format!("{label}##cmb-{id}"), shown);
    // Each option is an accessible row, thus the list must show all of them.
    let list = list.flags(imgui::ComboBoxFlags::HEIGHT_LARGEST);
    let changed = list.choose(&mut current, options);
    if changed && let Some(chosen) = options.get(current) {
        push_choice_event(id, chosen, selected, events);
    }
}

fn draw_text_input(
    ui: &Ui,
    id: &str,
    label: &str,
    value: &mut String,
    required: bool,
    events: &mut Vec<PropertyPanelEvent>,
) {
    let display = if required {
        format!("{label} *##txt-{id}")
    } else {
        format!("{label}##txt-{id}")
    };
    ui.set_next_item_width(180.);
    let changed = ui.input_text(&display, value).build();
    crate::accessibility::record_input(ui, label, value, true);
    if changed {
        events.push(PropertyPanelEvent::FieldChanged {
            field_id: id.to_owned(),
            value: PanelValue::Text(value.clone()),
        });
    }
    push_confirm(ui, events);
}

/// Enter in the field that was drawn last accepts the panel, after the change of the field.
fn push_confirm(ui: &Ui, events: &mut Vec<PropertyPanelEvent>) {
    // The library ends the text input at Enter, thus the field has no focus in this frame.
    let keys = [imgui::Key::Enter, imgui::Key::KeypadEnter];
    let is_enter = keys.into_iter().any(|key| ui.is_key_pressed_no_repeat(key));
    if is_enter && ui.is_item_deactivated() {
        events.push(PropertyPanelEvent::Confirm);
    }
}

pub(super) fn draw_lifecycle_actions(
    ui: &Ui,
    spec: &PropertyPanelSpec,
    diagnostics: &[Diagnostic],
    events: &mut Vec<PropertyPanelEvent>,
) {
    let valid = !diagnostics.iter().any(|d| d.severity == Severity::Error);
    let can_ok = spec.actions.can_ok && valid;
    events.retain(|event| can_ok || *event != PropertyPanelEvent::Confirm);
    draw_action_button(ui, "OK##panel-ok", can_ok, PropertyPanelEvent::Ok, events);
    ui.same_line();
    draw_action_button(
        ui,
        "Apply##panel-apply",
        spec.actions.can_apply && valid,
        PropertyPanelEvent::Apply,
        events,
    );
    ui.same_line();
    draw_action_button(
        ui,
        &format!("{}##panel-cancel", spec.actions.cancel_label),
        spec.actions.can_cancel,
        PropertyPanelEvent::Cancel,
        events,
    );
}

fn draw_action_button(
    ui: &Ui,
    label: &str,
    enabled: bool,
    event: PropertyPanelEvent,
    events: &mut Vec<PropertyPanelEvent>,
) {
    let _dis = ui.begin_disabled(!enabled);
    let clicked = ui.push_button(label);
    // An open list, such as the one of the ribbon panels, takes the first press for itself.
    let pressed = crate::popup_press::pressed(ui);
    crate::accessibility::record_last_item(ui, crate::GuiAccessibleRole::Button, label, enabled);
    if clicked || pressed {
        events.push(event);
    }
}

pub(super) fn push_unique_diagnostic(spec: &mut PropertyPanelSpec, diagnostic: Diagnostic) {
    let duplicate = spec
        .diagnostics
        .iter()
        .any(|d| d.severity == diagnostic.severity && d.message == diagnostic.message);
    if !duplicate {
        spec.diagnostics.push(diagnostic);
    }
}
