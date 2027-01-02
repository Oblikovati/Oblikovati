// SPDX-License-Identifier: GPL-2.0-only
//! The flipped state of an offset plane and of a plane at an angle (#4432).
//!
//! A flipped plane keeps `-(10 mm)` as its size, thus the plane still follows a parameter in it.
//! The panel shows the size and the direction separately.
use super::super::spec::InitialPanelValues;
use crate::features::PartFeatureKind;
use oblikovati_command_core::PanelValue;

const DIRECTION: &str = "direction";

/// The field of the size, and the two directions; the first one has no sign.
fn sized_direction(kind: PartFeatureKind) -> Option<(&'static str, [&'static str; 2])> {
    match kind {
        PartFeatureKind::WorkPlaneOffset => Some(("distance", ["Positive", "Flip"])),
        PartFeatureKind::WorkPlaneAtAngleAboutAxis => {
            Some(("angle", ["CounterClockwise", "Clockwise"]))
        }
        _ => None,
    }
}

/// The opposite size as text; example: `opposite("10 mm")` is `-(10 mm)`.
pub(crate) fn opposite(size: &str) -> String {
    format!("-({size})")
}

/// The size with the opposite sign; a second change of the direction gives the first text again.
pub(crate) fn turned(size: &str) -> String {
    without_sign(size).map_or_else(|| opposite(size), str::to_owned)
}

/// The size in `-(size)`; `-(a) + (b)` is not such a text.
fn without_sign(text: &str) -> Option<&str> {
    let inner = text.trim().strip_prefix("-(")?.strip_suffix(')')?;
    let mut depth = 0i32;
    let closes_early = inner.chars().any(|letter| {
        depth += i32::from(letter == '(') - i32::from(letter == ')');
        depth < 0
    });
    (!closes_early).then_some(inner)
}

fn put(values: &mut InitialPanelValues, field: &str, size: String, direction: &str) {
    values.insert(field.to_owned(), PanelValue::Expression(size));
    let direction = PanelValue::Choice(direction.to_owned());
    values.insert(DIRECTION.to_owned(), direction);
}

/// Change the stored values of a plane to the values that its panel shows.
pub(crate) fn show(kind: PartFeatureKind, values: &mut InitialPanelValues) {
    let Some((field, [plain, flipped])) = sized_direction(kind) else {
        return;
    };
    let Some(PanelValue::Expression(text)) = values.get(field) else {
        return;
    };
    match without_sign(text).map(str::to_owned) {
        Some(size) => put(values, field, size, flipped),
        None => {
            let direction = PanelValue::Choice(plain.to_owned());
            values.insert(DIRECTION.to_owned(), direction);
        }
    }
}

/// The opposite of [`show`]: the direction goes into the size.
pub(crate) fn store(kind: PartFeatureKind, values: &mut InitialPanelValues) {
    let Some((field, [plain, flipped])) = sized_direction(kind) else {
        return;
    };
    let is_flipped = matches!(values.get(DIRECTION), Some(PanelValue::Choice(it)) if it == flipped);
    let size = match values.get(field) {
        Some(PanelValue::Expression(text)) if is_flipped => text.trim().to_owned(),
        Some(PanelValue::Quantity(quantity)) if is_flipped => quantity.format_expr(),
        _ => return,
    };
    put(values, field, turned(&size), plain);
}

#[cfg(test)]
#[path = "direction_tests.rs"]
mod tests;
