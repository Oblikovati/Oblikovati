// SPDX-License-Identifier: GPL-2.0-only
//! Applying [`PanelValue`] updates into matching [`PanelControlSpec`] fields.

use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec};

pub(super) fn apply_value_to_spec(
    spec: &mut PropertyPanelSpec,
    field_id: &str,
    value: &PanelValue,
) -> bool {
    spec.sections
        .iter_mut()
        .flat_map(|s| &mut s.controls)
        .any(|control| apply_value_to_control(control, field_id, value))
}

fn apply_value_to_control(
    control: &mut PanelControlSpec,
    field_id: &str,
    value: &PanelValue,
) -> bool {
    if control_id(control) != Some(field_id) {
        return false;
    }
    apply_scalar_value(control, value) || apply_state_value(control, value)
}

pub(super) fn control_id(control: &PanelControlSpec) -> Option<&str> {
    match control {
        PanelControlSpec::QuantityInput { id, .. }
        | PanelControlSpec::EnumChoice { id, .. }
        | PanelControlSpec::TextInput { id, .. }
        | PanelControlSpec::Selector { id, .. }
        | PanelControlSpec::Toggle { id, .. } => Some(id.as_str()),
        _ => None,
    }
}

fn apply_scalar_value(control: &mut PanelControlSpec, value: &PanelValue) -> bool {
    match (control, value) {
        (PanelControlSpec::QuantityInput { expression, .. }, PanelValue::Expression(expr)) => {
            *expression = expr.clone();
            true
        }
        (PanelControlSpec::EnumChoice { selected, .. }, PanelValue::Choice(choice)) => {
            *selected = choice.clone();
            true
        }
        (PanelControlSpec::TextInput { value: text, .. }, PanelValue::Text(next)) => {
            *text = next.clone();
            true
        }
        _ => false,
    }
}

fn apply_state_value(control: &mut PanelControlSpec, value: &PanelValue) -> bool {
    match (control, value) {
        (PanelControlSpec::Selector { selected_count, .. }, PanelValue::Selection(items)) => {
            *selected_count = items.len();
            true
        }
        (PanelControlSpec::Toggle { checked, .. }, PanelValue::Toggle(on)) => {
            *checked = *on;
            true
        }
        _ => false,
    }
}
