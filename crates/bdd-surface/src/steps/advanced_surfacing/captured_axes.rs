// SPDX-License-Identifier: GPL-2.0-only
//! The fields of a vector in a captured panel, one for each axis (#4405).

use super::{
    captured_number::number,
    captured_panel::{Captured, control, split_remark},
    captured_presets::short_form,
};

/// The words after the name of a vector that has one field for each axis.
const EACH_AXIS: &str = " x/y/z";

/// "Eye x/y/z and Up x/y/z (mm)" has six fields, whose values change with the camera. "View Point
/// X/Y/Z: 0.0000, 0.0000, 0.0000 (mm)" has three fields with their values.
///
/// # Example
/// `assert_eq!(axis_fields("Trim on"), None);`
pub(super) fn axis_fields(part: &str) -> Option<Vec<Captured>> {
    if let Some(read) = short_form(part) {
        return Some(read);
    }
    let (text, _) = split_remark(part);
    let (names, values) = text.split_once(": ").unwrap_or((text.as_str(), ""));
    let names = names.replace(" and ", ", ");
    let names = names.split(", ").filter_map(vector_name);
    let names: Vec<_> = names
        .flat_map(|name| ["X", "Y", "Z"].map(|axis| format!("{name} {axis}")))
        .collect();
    let values: Vec<_> = values.split(", ").filter_map(number).collect();
    if values.len() == names.len() {
        let fields = names.into_iter().zip(values);
        let fields = fields.map(|(name, value)| Captured::Number { name, value });
        return Some(fields.collect()).filter(|fields: &Vec<_>| !fields.is_empty());
    }
    (!names.is_empty()).then(|| names.iter().map(|name| control(name)).collect())
}

fn vector_name(text: &str) -> Option<&str> {
    let end = text.len().checked_sub(EACH_AXIS.len())?;
    let (name, axes) = text.split_at_checked(end)?;
    axes.eq_ignore_ascii_case(EACH_AXIS).then_some(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_numbers_are_the_values_of_the_three_fields() {
        let read = axis_fields("View Point X/Y/Z: 0.0000, 1.5, -2 (mm)").unwrap();
        let fields = [("X", 0.0), ("Y", 1.5), ("Z", -2.0)];
        let expected = fields.map(|(axis, value)| Captured::Number {
            name: format!("View Point {axis}"),
            value,
        });
        assert_eq!(read, expected);
        assert_eq!(axis_fields("Trim on"), None);
    }
}
