// SPDX-License-Identifier: GPL-2.0-only
//! The direction of a draft: a principal axis, or the direction of the camera.
use super::{
    super::{
        panel_parts::choice,
        view_vector::{
            REFRESH, VIEW_DIRECTION, VIEW_FIELD, head_button, shown_view, view_direction,
        },
    },
    chosen,
};
use crate::features::{panel_input::PanelInput, spec::prelude::*};
use serde_json::{Value, json};

pub(super) const DRAFT_VECTOR: &str = "draftVector";
const VIEW: &str = "View";
const AXES: [(&str, [f64; 3]); 3] = [
    ("X", [1.0, 0.0, 0.0]),
    ("Y", [0.0, 1.0, 0.0]),
    ("Z", [0.0, 0.0, 1.0]),
];
const VECTORS: &[&str] = &[VIEW, AXES[0].0, AXES[1].0, AXES[2].0];

/// The choice of the vector, the field that `head` fills, and the button that fills it again.
pub(super) const fn vector_fields(label: &'static str) -> [FieldBlueprint; 3] {
    [
        choice(DRAFT_VECTOR, label, VECTORS, VIEW),
        VIEW_FIELD,
        head_button(REFRESH, "Refresh Vector"),
    ]
}

/// Nothing for a field that is not one of the vector. `is_used` is true when the tool needs it.
pub(super) fn is_shown(field: &str, is_used: bool, values: &InitialPanelValues) -> Option<bool> {
    match field {
        DRAFT_VECTOR => Some(is_used),
        VIEW_DIRECTION => Some(false),
        REFRESH => Some(is_used && chosen(values, DRAFT_VECTOR, VIEW) == VIEW),
        _ => None,
    }
}

/// The vector as an argument; null when the tool does not need it.
pub(super) fn vector_arg(input: &mut PanelInput<'_>, is_used: bool) -> Result<Value, DomainError> {
    input.not_applicable(&[DRAFT_VECTOR, VIEW_DIRECTION]);
    if !is_used {
        return Ok(Value::Null);
    }
    let choice = input.choice(DRAFT_VECTOR)?;
    match AXES.iter().find(|(name, _)| *name == choice) {
        Some((_, axis)) => Ok(json!(axis)),
        None => Ok(json!(view_direction(input)?)),
    }
}

/// A vector along no principal axis is that of a view.
pub(super) fn shown_vector(vector: [f64; 3]) -> InitialPanelValues {
    match AXES.iter().find(|(_, axis)| *axis == vector) {
        Some((name, _)) => panel_map([(DRAFT_VECTOR, choice_value(name))]),
        None => panel_map([
            (DRAFT_VECTOR, choice_value(VIEW)),
            (VIEW_DIRECTION, shown_view(vector)),
        ]),
    }
}

#[cfg(test)]
#[path = "directions_tests.rs"]
mod tests;
