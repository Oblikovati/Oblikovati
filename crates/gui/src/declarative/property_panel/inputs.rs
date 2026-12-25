// SPDX-License-Identifier: GPL-2.0-only
//! The typed fields of a property panel: a value, a refused value, or the value of an empty field.

use super::PropertyPanelEvent;
use crate::{
    accessible_controls::AccessibleControls,
    widget_abi::{StyleColorGuard, push_style_color},
};
use imgui::{StyleColor, Ui};
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec};
use std::collections::{BTreeMap, BTreeSet};

const REFUSED_TEXT: [f32; 4] = [0.95, 0.2, 0.2, 1.0];

/// What the owner of the panel says about its fields.
pub(super) struct FieldStates<'a> {
    pub(super) disabled: &'a BTreeSet<String>,
    refused: &'a BTreeSet<String>,
    pub(super) live: &'a BTreeMap<String, String>,
}

impl<'a> FieldStates<'a> {
    pub(super) fn of(spec: &'a PropertyPanelSpec) -> Self {
        Self {
            disabled: &spec.disabled_fields,
            refused: &spec.refused_fields,
            live: &spec.live_values,
        }
    }

    /// Red text while the returned value lives, when the tool refused the value of the field.
    pub(super) fn refusal_color<'ui>(
        &self,
        ui: &'ui Ui,
        field: &str,
    ) -> Option<StyleColorGuard<'ui>> {
        let is_refused = self.refused.contains(field);
        is_refused.then(|| push_style_color(ui, StyleColor::Text, REFUSED_TEXT))
    }
}

/// Draw a text field; false when `control` is a different control. An empty field shows its live
/// value, and the first key replaces it.
pub(super) fn draw_text_input(
    ui: &Ui,
    control: &mut PanelControlSpec,
    live: &BTreeMap<String, String>,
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
    let mark = if *required { " *" } else { "" };
    let live = live.get(id).map_or("", String::as_str);
    ui.set_next_item_width(180.);
    let input = ui.input_text(format!("{label}{mark}##txt-{id}"), value);
    // A click chooses the old value, thus the first key replaces it (#4429).
    let changed = input.hint(live).auto_select_all(true).build();
    let shown = if value.is_empty() {
        live
    } else {
        value.as_str()
    };
    crate::accessibility::record_input(ui, label, shown, true);
    if changed {
        events.push(PropertyPanelEvent::FieldChanged {
            field_id: id.clone(),
            value: PanelValue::Text(value.clone()),
        });
    }
    true
}

pub(super) fn draw_quantity_input(
    ui: &Ui,
    (id, label): (&str, &str),
    expression: &mut String,
    parameter_menu: bool,
    events: &mut Vec<PropertyPanelEvent>,
) {
    ui.set_next_item_width(160.);
    let changed = ui
        .input_text(format!("{label}##qty-{id}"), expression)
        .auto_select_all(true)
        .build();
    crate::accessibility::record_input(ui, label, expression, true);
    if changed {
        events.push(PropertyPanelEvent::FieldChanged {
            field_id: id.to_owned(),
            value: PanelValue::Expression(expression.clone()),
        });
    }
    if parameter_menu {
        draw_parameter_menu(ui, id);
    }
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
