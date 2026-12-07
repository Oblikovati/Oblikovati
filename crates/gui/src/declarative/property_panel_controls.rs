// SPDX-License-Identifier: GPL-2.0-only
//! Stateless ImGui control, diagnostic, and lifecycle action renderers for [`PropertyPanelSpec`].

use super::{CustomViewDrawer, PropertyPanelEvent};
use imgui::{CollapsingHeader, StyleColor, Ui};
use oblikovati_command_core::{
    PanelControlSpec, PanelPreset, PanelSection, PanelValue, PropertyPanelSpec, SelectorKind,
};
use oblikovati_foundation::{Diagnostic, Severity};

pub(super) fn draw_presets(ui: &Ui, presets: &[PanelPreset], events: &mut Vec<PropertyPanelEvent>) {
    if presets.is_empty() {
        return;
    }
    ui.text_disabled("Presets");
    for (idx, preset) in presets.iter().enumerate() {
        if idx > 0 {
            ui.same_line();
        }
        if ui.small_button(format!("{}##panel-preset-{idx}", preset.name)) {
            events.push(PropertyPanelEvent::PresetSelected(preset.name.clone()));
            for (field_id, value) in &preset.values {
                events.push(PropertyPanelEvent::FieldChanged {
                    field_id: field_id.clone(),
                    value: value.clone(),
                });
            }
        }
    }
    ui.separator();
}

pub(super) fn draw_section(
    ui: &Ui,
    section: &mut PanelSection,
    active_selector: &mut Option<String>,
    custom_drawer: &mut Option<CustomViewDrawer<'_>>,
    events: &mut Vec<PropertyPanelEvent>,
) {
    let header_label = format!("{}##section-{}", section.title, section.id);
    let opened = CollapsingHeader::new(&header_label)
        .default_open(!section.collapsed)
        .build(ui);
    section.collapsed = !opened;
    if !opened {
        return;
    }
    for control in &mut section.controls {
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
            (*min_count, *max_count, *selected_count),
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
        PanelControlSpec::Toggle { id, label, checked } => {
            if ui.checkbox(format!("{label}##{id}"), checked) {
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
            if let Some(drawer) = custom_drawer.as_deref_mut() {
                drawer(ui, view_id);
            } else {
                ui.text_disabled(format!("{label} [{}]", view_id.0));
            }
        }
    }
}

fn draw_selector(
    ui: &Ui,
    meta: (&str, &str, SelectorKind),
    counts: (usize, Option<usize>, usize),
    active_selector: &mut Option<String>,
    events: &mut Vec<PropertyPanelEvent>,
) {
    let (id, label, kind) = meta;
    let (min_count, max_count, selected_count) = counts;
    let is_active = active_selector.as_deref() == Some(id);
    let range = match max_count {
        Some(max) => format!("{selected_count}/{max}"),
        None => format!("{selected_count} (min {min_count})"),
    };
    let button_label = format!("{label}: {range}##sel-{id}");
    let _color = is_active.then(|| {
        crate::widget_abi::push_style_color(
            ui,
            StyleColor::Button,
            ui.style_color(StyleColor::ButtonActive),
        )
    });
    if ui.button(&button_label) {
        *active_selector = Some(id.to_owned());
        events.push(PropertyPanelEvent::SelectorActivated {
            field_id: id.to_owned(),
            kind,
        });
    }
}

fn draw_quantity_input(
    ui: &Ui,
    id: &str,
    label: &str,
    expression: &mut String,
    parameter_menu: bool,
    events: &mut Vec<PropertyPanelEvent>,
) {
    ui.set_next_item_width(160.);
    if ui
        .input_text(format!("{label}##qty-{id}"), expression)
        .build()
    {
        events.push(PropertyPanelEvent::FieldChanged {
            field_id: id.to_owned(),
            value: PanelValue::Expression(expression.clone()),
        });
    }
    if parameter_menu {
        ui.same_line();
        if ui.small_button(format!("fx##fx-{id}")) {
            ui.open_popup(format!("##fx-popup-{id}"));
        }
        if let Some(_popup) = ui.begin_popup(format!("##fx-popup-{id}")) {
            ui.text_disabled("Enter expression or parameter name");
        }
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
        ui.text(label);
        for (idx, opt) in options.iter().enumerate() {
            if idx > 0 {
                ui.same_line();
            }
            if ui.radio_button_bool(format!("{opt}##rad-{id}-{idx}"), selected == opt) {
                *selected = opt.clone();
                events.push(PropertyPanelEvent::FieldChanged {
                    field_id: id.to_owned(),
                    value: PanelValue::Choice(opt.clone()),
                });
            }
        }
        return;
    }
    let mut current = options.iter().position(|o| o == selected).unwrap_or(0);
    ui.set_next_item_width(160.);
    if ui.combo_simple_string(format!("{label}##cmb-{id}"), &mut current, options)
        && let Some(chosen) = options.get(current)
    {
        *selected = chosen.clone();
        events.push(PropertyPanelEvent::FieldChanged {
            field_id: id.to_owned(),
            value: PanelValue::Choice(chosen.clone()),
        });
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
    if ui.input_text(&display, value).build() {
        events.push(PropertyPanelEvent::FieldChanged {
            field_id: id.to_owned(),
            value: PanelValue::Text(value.clone()),
        });
    }
}

pub(super) fn draw_diagnostics(ui: &Ui, diagnostics: &[Diagnostic]) {
    if diagnostics.is_empty() {
        return;
    }
    ui.separator();
    for diag in diagnostics {
        let color = match diag.severity {
            Severity::Error => [0.95, 0.36, 0.36, 1.0],
            Severity::Warning => [0.96, 0.72, 0.22, 1.0],
            Severity::Info => ui.style_color(StyleColor::TextDisabled),
        };
        let _col = crate::widget_abi::push_style_color(ui, StyleColor::Text, color);
        ui.text_wrapped(&diag.message);
    }
}

pub(super) fn draw_lifecycle_actions(
    ui: &Ui,
    spec: &PropertyPanelSpec,
    diagnostics: &[Diagnostic],
    events: &mut Vec<PropertyPanelEvent>,
) {
    let valid = !diagnostics.iter().any(|d| d.severity == Severity::Error);
    {
        let _dis = ui.begin_disabled(!spec.actions.can_ok || !valid);
        if ui.button("OK##panel-ok") {
            events.push(PropertyPanelEvent::Ok);
        }
    }
    ui.same_line();
    {
        let _dis = ui.begin_disabled(!spec.actions.can_apply || !valid);
        if ui.button("Apply##panel-apply") {
            events.push(PropertyPanelEvent::Apply);
        }
    }
    ui.same_line();
    {
        let _dis = ui.begin_disabled(!spec.actions.can_cancel);
        if ui.button("Cancel##panel-cancel") {
            events.push(PropertyPanelEvent::Cancel);
        }
    }
}
