// SPDX-License-Identifier: GPL-2.0-only
//! The direction of the camera in the hidden field of a panel (#4405). `head` writes the direction
//! from the target to the eye, and the tools go from the eye into the view.
use crate::features::{
    panel_input::PanelInput,
    spec::{FieldBlueprint, prelude::DomainError},
};
use oblikovati_command_core::PanelValue;

pub(super) const VIEW_DIRECTION: &str = "viewDirection";
/// The button that reads the camera again.
pub(super) const REFRESH: &str = "refreshVector";

/// `head` fills this field, thus the panel hides it.
pub(super) const VIEW_FIELD: FieldBlueprint = FieldBlueprint::Text {
    id: VIEW_DIRECTION,
    label: "View Direction",
    required: false,
};

/// A button for the camera, the scene or the history, which only `head` has.
pub(super) const fn head_button(id: &'static str, label: &'static str) -> FieldBlueprint {
    FieldBlueprint::Button {
        id,
        label,
        press: |_| (),
    }
}

/// The direction from the eye into the view.
pub(super) fn view_direction(input: &mut PanelInput<'_>) -> Result<Vec<f64>, DomainError> {
    let text = input.note(VIEW_DIRECTION)?.unwrap_or_default();
    let numbers = text.split(',').map(|part| part.trim().parse::<f64>());
    numbers
        .map(|number| number.map(|part| -part))
        .collect::<Result<Vec<f64>, _>>()
        .map_err(|_| input.refuse(VIEW_DIRECTION, "the direction of a view; choose View again"))
}

/// The field for a direction from the eye into the view.
pub(super) fn shown_view(direction: [f64; 3]) -> PanelValue {
    let [x, y, z] = direction.map(|part| -part);
    PanelValue::Text(format!("{x},{y},{z}"))
}

#[cfg(test)]
#[path = "view_vector_tests.rs"]
mod tests;
