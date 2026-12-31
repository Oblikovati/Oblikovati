// SPDX-License-Identifier: GPL-2.0-only
//! What a locator or a report shows: a value with its unit, or a label beside a place of the model.

use super::{audit::drawn_panels::pixel_of, geometry_probe::Point3};
use crate::{
    a11y::A11yNode,
    steps::shell::live_controls::{eventually, nodes},
    world::BddWorld,
};

/// Spellings of the units of a length and of an angle.
pub(crate) const MM: &[&str] = &["mm"];
pub(crate) const DEGREES: &[&str] = &["deg", "degrees", "°"];
/// A label is at most this many pixels from the place that it describes.
const LABEL_REACH: f64 = 90.0;

/// Numbers in `text` that one of `units` follows.
fn values_with_unit(text: &str, units: &[&str]) -> Vec<f64> {
    let is_number = |c: char| c.is_ascii_digit() || c == '.' || c == '-';
    let mut values = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find(is_number) {
        let after = &rest[start..];
        let end = after.find(|c| !is_number(c)).unwrap_or(after.len());
        let (number, tail) = after.split_at(end);
        let unit = tail.trim_start();
        let word_end = unit.find(|c: char| c.is_whitespace() || c == ',');
        let word = &unit[..word_end.unwrap_or(unit.len())];
        if units.contains(&word) {
            values.extend(number.parse::<f64>());
        }
        rest = tail;
    }
    values
}

/// The browser has a row for each value and each place of a locator. A check of a label in the view
/// must not accept such a row (#4405).
fn is_browser_row(node: &A11yNode) -> bool {
    node.role == "tree item"
}

/// Text and value of each visible node that is not a row of the browser.
fn shown_values(nodes: &[A11yNode], units: &[&str]) -> Vec<f64> {
    let on_screen = nodes.iter().filter(|node| node.bounds.is_some());
    let on_screen = on_screen.filter(|node| !is_browser_row(node));
    let texts = on_screen.flat_map(|node| [&node.name, &node.value]);
    texts
        .flat_map(|text| values_with_unit(text, units))
        .collect()
}

/// The values with one of `units` that the window shows now.
///
/// # Example
/// `let before = shown_with_unit(world, MM);`
pub(crate) fn shown_with_unit(world: &BddWorld, units: &[&str]) -> Vec<f64> {
    shown_values(&nodes(world), units)
}

/// The window shows `expected` with one of `units`. The difference is at most 0.01.
///
/// # Example
/// `assert_value_shown(world, 31.42, MM);`
pub(crate) fn assert_value_shown(world: &BddWorld, expected: f64, units: &[&str]) {
    eventually("a measured value", || {
        let shown = shown_with_unit(world, units);
        let found = shown.iter().any(|value| (value - expected).abs() <= 0.01);
        let message = || format!("expected {expected} {}, got {shown:?}", units[0]);
        found.then_some(()).ok_or_else(message)
    });
}

/// Middle in pixels of each visible node whose text has `words`.
fn labels(nodes: &[A11yNode], words: &str) -> Vec<[f64; 2]> {
    let has_words = |node: &&A11yNode| {
        !is_browser_row(node) && node.name.to_lowercase().contains(&words.to_lowercase())
    };
    let found = nodes.iter().filter(has_words).filter_map(A11yNode::center);
    found.map(|middle| middle.map(f64::from)).collect()
}

/// A label with `words` is beside the place `at` of the model.
///
/// # Example
/// `assert_label_at(world, "Max", [5.0, 0.0, 2.0]);`
pub(crate) fn assert_label_at(world: &BddWorld, words: &str, at: Point3) {
    let place = pixel_of(world, at).map(f64::from);
    eventually("a label in the view", || {
        let found = labels(&nodes(world), words);
        let near =
            |label: &[f64; 2]| (label[0] - place[0]).hypot(label[1] - place[1]) <= LABEL_REACH;
        let message = || format!("expected {words:?} near the pixel {place:?}, got {found:?}");
        found.iter().any(near).then_some(()).ok_or_else(message)
    });
}

/// No label with `words` is beside the place `at` of the model. The status bar can have the words.
///
/// # Example
/// `assert_no_label_at(world, "50 mm", [2.5, 0.0, 0.0]);`
pub(crate) fn assert_no_label_at(world: &BddWorld, words: &str, at: Point3) {
    let place = pixel_of(world, at).map(f64::from);
    eventually("no label in the view", || {
        let mut found = labels(&nodes(world), words).into_iter();
        let near = found.find(|it| (it[0] - place[0]).hypot(it[1] - place[1]) <= LABEL_REACH);
        let message = |at| format!("expected no {words:?} near the pixel {place:?}, got {at:?}");
        near.map_or(Ok(()), |at| Err(message(at)))
    });
}

/// The middle in pixels of the label with `words` that is nearest to the place `at` of the model.
///
/// # Example
/// `let middle = label_middle(world, "50 mm", [2.5, 0.0, 0.0]);`
pub(crate) fn label_middle(world: &BddWorld, words: &str, at: Point3) -> [f64; 2] {
    let place = pixel_of(world, at).map(f64::from);
    let far = |label: &[f64; 2]| (label[0] - place[0]).hypot(label[1] - place[1]);
    eventually("a label in the view", || {
        let found = labels(&nodes(world), words).into_iter();
        let nearest = found.min_by(|a, b| far(a).total_cmp(&far(b)));
        nearest.ok_or_else(|| format!("expected a label with {words:?}, got none"))
    })
}

/// The browser has a row such as "Point Locator at 0 mm, 5 mm, 0 mm" for the place `at` in cm.
/// The pointer stops at a full pixel, thus the difference is at most 1 mm.
///
/// # Example
/// `assert_row_at(world, "Point Locator", [0.0, 0.5, 0.0]);`
pub(crate) fn assert_row_at(world: &BddWorld, kind: &str, at: Point3) {
    let wanted = at.map(|value| value * 10.0);
    eventually("a row of the browser", || {
        let found = row_places(&nodes(world), kind);
        let is_near = |place: &Vec<f64>| {
            let pairs = place.iter().zip(&wanted);
            place.len() == 3 && pairs.map(|(a, b)| (a - b).abs()).all(|gap| gap <= 1.0)
        };
        let message = || format!("expected {kind:?} at {wanted:?} mm, got {found:?}");
        found.iter().any(is_near).then_some(()).ok_or_else(message)
    });
}

/// The places in mm of the browser rows of the ends of the `kind`.
pub(crate) fn row_places(nodes: &[A11yNode], kind: &str) -> Vec<Vec<f64>> {
    let rows = nodes.iter().filter(|node| is_browser_row(node));
    let places = rows.filter_map(|node| node.name.strip_prefix(kind)?.strip_prefix(" at "));
    places.map(|text| values_with_unit(text, MM)).collect()
}

/// The values in mm of the browser row of a locator that starts with `start`.
///
/// # Example
/// `let least = row_values(world, "Min: ")[0];`
pub(crate) fn row_values(world: &BddWorld, start: &str) -> Vec<f64> {
    eventually("a row of the browser", || {
        let shown = nodes(world);
        let mut rows = shown.iter().filter(|node| is_browser_row(node));
        let row = rows.find_map(|node| node.name.strip_prefix(start));
        let values = row.map(|text| values_with_unit(text, MM));
        let found = values.filter(|values| !values.is_empty());
        found.ok_or_else(|| format!("expected a row {start:?} with a length, got none"))
    })
}

/// The number of the browser row of a locator that starts with `start`.
///
/// # Example
/// `let needles = row_count_of(world, "Needles: ");`
pub(crate) fn row_count_of(world: &BddWorld, start: &str) -> usize {
    eventually("a row of the browser", || {
        let shown = nodes(world);
        let mut rows = shown.iter().filter(|node| is_browser_row(node));
        let row = rows.find_map(|node| node.name.strip_prefix(start)?.parse().ok());
        row.ok_or_else(|| format!("expected a row {start:?} with a number, got none"))
    })
}

/// The browser has a row of a locator with exactly this `text`.
///
/// # Example
/// `assert_browser_row(world, "G0: pass");`
pub(crate) fn assert_browser_row(world: &BddWorld, text: &str) {
    eventually("a row of the browser", || {
        let shown = nodes(world);
        let rows = shown.iter().filter(|node| is_browser_row(node));
        let rows: Vec<_> = rows.map(|node| node.name.as_str()).collect();
        let message = || format!("expected the row {text:?}, got {rows:?}");
        rows.contains(&text).then_some(()).ok_or_else(message)
    });
}

/// Number of the rows of the browser whose text starts with `start`.
///
/// # Example
/// `let checks = count_browser_rows(world, "SurfaceContinuity");`
pub(crate) fn count_browser_rows(world: &BddWorld, start: &str) -> usize {
    let shown = nodes(world);
    let rows = shown.iter().filter(|node| is_browser_row(node));
    rows.filter(|node| node.name.starts_with(start)).count()
}

/// The window shows `count` labels with `words`.
///
/// # Example
/// `assert_label_count(world, "constant", 1);`
pub(crate) fn assert_label_count(world: &BddWorld, words: &str, count: usize) {
    eventually("the labels in the view", || {
        let found = labels(&nodes(world), words);
        let message = || format!("expected {count} labels with {words:?}, got them at {found:?}");
        (found.len() == count).then_some(()).ok_or_else(message)
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_needs_its_unit() {
        assert_eq!(values_with_unit("Length: 31.42 mm", MM), [31.42]);
        assert_eq!(values_with_unit("min -0.5 mm, max 2 mm", MM), [-0.5, 2.0]);
        assert_eq!(values_with_unit("90.0° at 3 points", DEGREES), [90.0]);
        assert!(values_with_unit("Radius 5 cm of 10 items", MM).is_empty());
        assert!(values_with_unit("a - b", MM).is_empty());
    }

    #[test]
    fn a_label_is_found_by_its_words() {
        let node = |name: &str, x: i16| A11yNode {
            name: name.into(),
            role: "label".into(),
            bounds: Some([x, 0, 20, 10]),
            enabled: true,
            checked: false,
            focused: false,
            value: String::new(),
            modal: false,
        };
        let shown = [node("Constant 0.1", 40), node("Radius", 0)];
        assert_eq!(labels(&shown, "constant"), [[50.0, 5.0]]);
        let row = A11yNode {
            role: "tree item".into(),
            ..node("Point Locator at 50 mm, -5.5 mm, 0 mm", 0)
        };
        assert!(labels(std::slice::from_ref(&row), "mm").is_empty());
        assert!(shown_values(std::slice::from_ref(&row), MM).is_empty());
        assert_eq!(row_places(&[row], "Point Locator"), [[50.0, -5.5, 0.0]]);
    }
}
