// SPDX-License-Identifier: GPL-2.0-only
//! Mouse and keyboard work with the text of a dimension in the live window (#4430).
//!
//! A step names a dimension by the text that the user reads, such as "(15)". A step fails if the
//! window does not show that text.

use crate::a11y::A11yNode;
use crate::steps::sketch::pick;
use crate::steps::sketch::shared::tap_key;
use crate::steps::sketch::shared_asserts::active_sketch_entities;
use crate::wait::wait_for;
use crate::world::BddWorld;
use std::time::Duration;

pub const LABEL_TIME: Duration = Duration::from_millis(3000);

/// One Escape must end its action before the next one: the first closes the editor only.
pub const ESCAPE_TIME: Duration = Duration::from_millis(500);

/// The place in the scenario state for the shape before an action.
pub const SHAPE_BEFORE: &str = "shape_before";

/// Signs that the application writes before the number of a radius or a diameter.
pub const SIZE_SIGNS: [char; 3] = ['\u{2300}', '\u{00D8}', 'R'];

/// The number and the parentheses of a label, without the unit and the sign of a diameter.
///
/// # Example
/// `plain_text("\u{2300}40 mm") == "40"`
pub fn plain_text(label: &str) -> &str {
    let is_unit = |c: char| c.is_alphabetic() || c == '\u{00B0}';
    let text = label.trim().trim_end_matches(is_unit).trim_end();
    text.trim_start_matches(SIZE_SIGNS).trim()
}

pub fn is_label(node: &A11yNode, text: &str) -> bool {
    node.role != "button" && plain_text(&node.name) == text && node.center().is_some()
}

/// The position on the screen of the dimension with the text `text`.
///
/// # Example
/// `annotation::place(world, "(15)")`
pub fn place(world: &BddWorld, text: &str) -> [i16; 2] {
    pick::clear_place(world, bounds(world, text))
}

/// The left, the top, the width, and the height of the text `text` on the screen.
pub fn bounds(world: &BddWorld, text: &str) -> [i16; 4] {
    let found = wait_for(LABEL_TIME, || {
        let nodes = world.query_widgets().ok()?;
        nodes.iter().find(|node| is_label(node, text))?.bounds
    });
    found.unwrap_or_else(|| {
        let nodes = world.query_widgets().unwrap_or_default();
        let with_digit = |name: &String| name.contains(|c: char| c.is_ascii_digit());
        let names = nodes.into_iter().map(|node| node.name);
        let shown: Vec<_> = names.filter(with_digit).collect();
        panic!("dimension {text:?}: expected its text in the view, found {shown:?}")
    })
}

/// The view shows each dimension text of `texts`.
///
/// # Example
/// `annotation::shown(world, &["40", "(20)"])`
pub fn shown(world: &BddWorld, texts: &[&str]) {
    for text in texts {
        place(world, text);
    }
}

/// The text of the dimension `text` has the color of the selection, or a different one.
///
/// # Example
/// `annotation::has_selection_color(world, "10", true)`
pub fn has_selection_color(world: &mut BddWorld, text: &str, chosen: bool) {
    let area = bounds(world, text);
    pick::area_has_selection_color(world, area, chosen);
}

/// Press Escape `times` times, each time as a separate action.
///
/// # Example
/// `annotation::escape(world, 2)`
pub fn escape(world: &mut BddWorld, times: usize) {
    for _ in 0..times {
        tap_key(world, "Escape");
        std::thread::sleep(ESCAPE_TIME);
    }
}

/// Keep the positions and the radii of the sketch, to compare them after an action.
///
/// # Example
/// `annotation::note_shape(world); annotation::shape_unmoved(world)`
pub fn note_shape(world: &mut BddWorld) {
    let shape = serde_json::to_string(&shape(world)).expect("shape as JSON");
    world.sketch.kv.insert(SHAPE_BEFORE.into(), shape);
}

pub fn shape(world: &BddWorld) -> Vec<f64> {
    let rows = active_sketch_entities(world).into_iter();
    let numbers = |row: oblikovati_api::wire::SketchEntityInfo| {
        let points = row.points.unwrap_or_default().into_iter().flatten();
        points.flatten().chain([row.radius]).collect::<Vec<f64>>()
    };
    rows.flat_map(numbers).collect()
}
