// SPDX-License-Identifier: GPL-2.0-only
//! The sliders of a captured panel, and a second field that only shows the value of the first one
//! (#4405).

use super::captured_panel::{Captured, same};
use crate::a11y::A11yNode;

/// The words after a number that has more than its field.
const WITH_SLIDER: &str = ", with a slider";
const SECOND_GREYED: &str = " and a second greyed ";

/// A captured line that tells about a slider.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum SliderLine {
    /// All number fields of the panel have one.
    Each,
    /// The captured field with its number, and whether a second field with its name is disabled.
    One { field: String, has_second: bool },
}

/// Read "Each value has a slider", or "Tolerance 0.01, with a slider and a second greyed Tolerance
/// field". A line with other words about a slider gives nothing.
///
/// # Example
/// `assert_eq!(slider_line("Each value has a slider"), Some(SliderLine::Each));`
pub(super) fn slider_line(line: &str) -> Option<SliderLine> {
    if line == "Each value has a slider" {
        return Some(SliderLine::Each);
    }
    let (field, rest) = line.split_once(WITH_SLIDER)?;
    let name = field.rsplit_once(' ')?.0;
    let has_second = match rest.strip_prefix(SECOND_GREYED) {
        Some(second) if second == format!("{name} field") => true,
        None if rest.is_empty() => false,
        _ => return None,
    };
    let field = field.into();
    Some(SliderLine::One { field, has_second })
}

/// The name of a field with a number.
pub(super) fn number_name(field: &Captured) -> Option<String> {
    match field {
        Captured::Number { name, .. } => Some(name.clone()),
        _ => None,
    }
}

/// A slider for each number of `fields`.
pub(super) fn sliders(fields: &[Captured]) -> Vec<Captured> {
    let slider = |field: &Captured| match field {
        Captured::Number { name, value } => Some(Captured::Slider {
            name: name.clone(),
            value: *value,
        }),
        _ => None,
    };
    fields.iter().filter_map(slider).collect()
}

/// The slider of the field `name` is absent, disabled, or at another number than the field.
pub(super) fn slider_difference(shown: &[A11yNode], name: &str, expected: f64) -> Option<String> {
    let wanted = format!("{name} Slider");
    let slider = shown
        .iter()
        .find(|node| node.role == "slider" && same(&node.name, &wanted));
    let Some(slider) = slider else {
        return Some(format!("{name:?}: expected a slider, found none"));
    };
    let at = slider.value.parse::<f64>().ok();
    let is_same = at.is_some_and(|at| (at - expected).abs() < 1e-6) && slider.enabled;
    let value = &slider.value;
    (!is_same).then(|| format!("{name:?}: expected an enabled slider at {expected}, got {value:?}"))
}

/// The panel does not have exactly one enabled and one disabled field with the name `name`.
pub(super) fn second_difference(shown: &[A11yNode], name: &str) -> Option<String> {
    let is_field =
        |node: &&A11yNode| node.role != "label" && !node.value.is_empty() && same(&node.name, name);
    let states: Vec<bool> = shown.iter().filter(is_field).map(|it| it.enabled).collect();
    (states != [true, false]).then(|| {
        format!("{name:?}: expected an enabled and then a disabled field, got enabled = {states:?}")
    })
}

#[cfg(test)]
#[path = "captured_slider_tests.rs"]
mod tests;
