// SPDX-License-Identifier: GPL-2.0-only
//! Mouse and keyboard work with the text of a dimension in the live window (#4430).
//!
//! A step names a dimension by the text that the user reads, such as "(15)". A step fails if the
//! window does not show that text.

use super::super::{
    pick::{self, Target},
    shared::{open_ribbon_tool, tap_key},
    shared_asserts::active_sketch_entities,
};
use super::ops::fetch_active_dimensions;
use crate::{a11y::A11yNode, steps::expect, wait::wait_for, world::BddWorld};
use std::time::Duration;

const LABEL_TIME: Duration = Duration::from_millis(3000);
/// One Escape must end its action before the next one: the first closes the editor only.
const ESCAPE_TIME: Duration = Duration::from_millis(500);
/// The place in the scenario state for the shape before an action.
const SHAPE_BEFORE: &str = "shape_before";
/// The place in the scenario state for the text of the dimension in work.
const TEXT_IN_WORK: &str = "text_in_work";
/// A movement below this length, in centimeters, is not visible.
const VISIBLE_MOVE_CM: f64 = 0.001;
/// Signs that the application writes before the number of a radius or a diameter.
const SIZE_SIGNS: [char; 3] = ['\u{2300}', '\u{00D8}', 'R'];

/// The number and the parentheses of a label, without the unit and the sign of a diameter.
///
/// # Example
/// `plain_text("\u{2300}40 mm") == "40"`
pub(in crate::steps::sketch) fn plain_text(label: &str) -> &str {
    let is_unit = |c: char| c.is_alphabetic() || c == '\u{00B0}';
    let text = label.trim().trim_end_matches(is_unit).trim_end();
    text.trim_start_matches(SIZE_SIGNS).trim()
}

fn is_label(node: &A11yNode, text: &str) -> bool {
    node.role != "button" && plain_text(&node.name) == text && node.center().is_some()
}

/// The position on the screen of the dimension with the text `text`.
///
/// # Example
/// `annotation::place(world, "(15)")`
pub(in crate::steps::sketch) fn place(world: &BddWorld, text: &str) -> [i16; 2] {
    pick::clear_place(world, bounds(world, text))
}

/// The left, the top, the width, and the height of the text `text` on the screen.
fn bounds(world: &BddWorld, text: &str) -> [i16; 4] {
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

fn middle([x, y, width, height]: [i16; 4]) -> [i16; 2] {
    [x + width / 2, y + height / 2]
}

/// Drag the text `moved` until its middle is on the middle of the text `below`. The text keeps
/// its distance to the pointer, thus the path starts and ends in the middle of a text.
///
/// # Example
/// `annotation::drag_onto(world, "(67.082)", "fx:60")`
pub(in crate::steps::sketch) fn drag_onto(world: &mut BddWorld, moved: &str, below: &str) {
    let [from, to] = [moved, below].map(|text| middle(bounds(world, text)));
    let dragged = world.drag_between(from, to, 8);
    dragged.expect("drag a text on a different text");
    let settled = wait_for(LABEL_TIME, || {
        let [first, second] = [moved, below].map(|text| bounds(world, text));
        overlap(first, second).then_some(())
    });
    assert!(
        settled.is_some(),
        "text {moved:?}: expected it on the text {below:?}"
    );
}

/// Each of the two areas has the middle of the other one.
fn overlap(first: [i16; 4], second: [i16; 4]) -> bool {
    let has = |[x, y, width, height]: [i16; 4], [at_x, at_y]: [i16; 2]| {
        (x..=x + width).contains(&at_x) && (y..=y + height).contains(&at_y)
    };
    has(first, middle(second)) && has(second, middle(first))
}

/// Click the middle of the text of a dimension, where a different text can also be.
///
/// # Example
/// `annotation::click_middle(world, "(67.082)")`
pub(in crate::steps::sketch) fn click_middle(world: &mut BddWorld, text: &str) {
    let at = middle(bounds(world, text));
    world.click_at(at).expect("click the dimension");
}

/// The text that the view writes for the first dimension of the sketch.
///
/// # Example
/// `annotation::first_text(world) == "(15)"`
pub(in crate::steps::sketch) fn first_text(world: &BddWorld) -> String {
    let rows = fetch_active_dimensions(world);
    let first = rows.first().expect("a dimension in the sketch");
    let number = match first.kind.as_str() {
        // The view writes an angle in degrees with two decimals.
        "angle" => format!("{:.2}", first.value.to_degrees()),
        _ => ((first.value * 10.0 * 1000.0).round() / 1000.0).to_string(),
    };
    match first.driven {
        true => format!("({number})"),
        false => number,
    }
}

/// True when the view shows the dimension `text` now.
///
/// # Example
/// `annotation::is_shown(world, "(20)")`
pub(in crate::steps::sketch) fn is_shown(world: &BddWorld, text: &str) -> bool {
    let nodes = world.query_widgets().expect("query widgets");
    nodes.iter().any(|node| is_label(node, text))
}

/// The view shows each dimension text of `texts`.
///
/// # Example
/// `annotation::shown(world, &["40", "(20)"])`
pub(in crate::steps::sketch) fn shown(world: &BddWorld, texts: &[&str]) {
    for text in texts {
        place(world, text);
    }
}

/// The text of the dimension `text` has the color of the selection, or a different one.
///
/// # Example
/// `annotation::has_selection_color(world, "10", true)`
pub(in crate::steps::sketch) fn has_selection_color(
    world: &mut BddWorld,
    text: &str,
    chosen: bool,
) {
    let area = bounds(world, text);
    pick::area_has_selection_color(world, area, chosen);
}

/// The view does not show the dimension `text`.
///
/// # Example
/// `annotation::absent(world, "(20)")`
pub(in crate::steps::sketch) fn absent(world: &BddWorld, text: &str) {
    let gone = wait_for(LABEL_TIME, || (!is_shown(world, text)).then_some(()));
    assert!(gone.is_some(), "dimension {text:?}: expected no such text");
}

/// Click the text of a dimension, as with the active Dimension tool.
///
/// # Example
/// `annotation::click(world, "(15)")`
pub(in crate::steps::sketch) fn click(world: &mut BddWorld, text: &str) {
    let at = place(world, text);
    world.click_at(at).expect("click the dimension");
}

/// Right-click the text of a dimension.
///
/// # Example
/// `annotation::right_click(world, "8")`
pub(in crate::steps::sketch) fn right_click(world: &mut BddWorld, text: &str) {
    let at = place(world, text);
    world.right_click_at(at).expect("right-click the dimension");
}

/// Right-click the dimension `text` and choose `row` in its menu.
///
/// # Example
/// `annotation::choose_in_menu(world, "15", "Driven Dimension")`
pub(in crate::steps::sketch) fn choose_in_menu(world: &mut BddWorld, text: &str, row: &str) {
    right_click(world, text);
    choose_row(world, row);
}

/// Choose `row` in the open menu.
///
/// # Example
/// `annotation::choose_row(world, "Aligned")`
pub(in crate::steps::sketch) fn choose_row(world: &mut BddWorld, row: &str) {
    expect::text_shown(world, &[row]);
    let clicked = world.click_widget(row);
    clicked.unwrap_or_else(|cause| panic!("menu row {row:?}: {cause}"));
    expect::menu_open(world, false);
}

/// Choose the row of the open list whose name starts with `start`.
///
/// # Example
/// `annotation::choose_starting_with(world, "d78: ")`
pub(in crate::steps::sketch) fn choose_starting_with(world: &mut BddWorld, start: &str) {
    let found = wait_for(LABEL_TIME, || {
        let nodes = world.query_widgets().ok()?;
        let node = nodes.iter().find(|node| node.name.starts_with(start))?;
        node.center()
    });
    let at = found.unwrap_or_else(|| panic!("list: expected a row {start:?}"));
    world.click_at(at).expect("click the row");
}

/// Start General Dimension from the ribbon.
///
/// # Example
/// `annotation::start_tool(world)`
pub(in crate::steps::sketch) fn start_tool(world: &mut BddWorld) {
    open_ribbon_tool(world, "Constrain", "Dimension");
    expect::status(world, &["Select an entity"]);
}

/// Pick `target` with the active tool and choose what the dimension measures.
///
/// # Example
/// `annotation::pick_and_measure(world, Target::Line, "Aligned")`
pub(in crate::steps::sketch) fn pick_and_measure(
    world: &mut BddWorld,
    target: Target,
    measure: &str,
) {
    pick::click(world, target);
    expect::status(world, &["Click the place of the text"]);
    pick::right_click(world, Target::Empty);
    choose_row(world, measure);
}

/// Click a free place: the active tool puts the text of the dimension there.
///
/// # Example
/// `annotation::place_text(world)`
pub(in crate::steps::sketch) fn place_text(world: &mut BddWorld) {
    pick::click(world, Target::Empty);
}

/// Type `value` in the open value editor and accept it with Return.
///
/// # Example
/// `annotation::type_value(world, "40")`
pub(in crate::steps::sketch) fn type_value(world: &mut BddWorld, value: &str) {
    expect::text_shown(world, &["Edit Dimension"]);
    world.type_text(value).expect("type the size");
    tap_key(world, "Return");
    expect::text_absent(world, &["Edit Dimension"]);
}

/// Press Escape `times` times, each time as a separate action.
///
/// # Example
/// `annotation::escape(world, 2)`
pub(in crate::steps::sketch) fn escape(world: &mut BddWorld, times: usize) {
    for _ in 0..times {
        tap_key(world, "Escape");
        std::thread::sleep(ESCAPE_TIME);
    }
}

/// Keep the text of the dimension that later steps call "the annotation".
///
/// # Example
/// `annotation::note_text(world, "45"); annotation::noted_text(world)`
pub(in crate::steps::sketch) fn note_text(world: &mut BddWorld, text: &str) {
    shown(world, &[text]);
    world.sketch.kv.insert(TEXT_IN_WORK.into(), text.into());
}

/// The text that [`note_text`] keeps.
///
/// # Example
/// `annotation::noted_text(world)`
pub(in crate::steps::sketch) fn noted_text(world: &BddWorld) -> String {
    let text = world.sketch.kv.get(TEXT_IN_WORK).cloned();
    text.expect("the annotation: expected an earlier step that names it")
}

/// Keep the positions and the radii of the sketch, to compare them after an action.
///
/// # Example
/// `annotation::note_shape(world); annotation::shape_unmoved(world)`
pub(in crate::steps::sketch) fn note_shape(world: &mut BddWorld) {
    let shape = serde_json::to_string(&shape(world)).expect("shape as JSON");
    world.sketch.kv.insert(SHAPE_BEFORE.into(), shape);
}

/// No point and no radius of the sketch changed visibly after [`note_shape`].
///
/// # Example
/// `annotation::shape_unmoved(world)`
pub(in crate::steps::sketch) fn shape_unmoved(world: &BddWorld) {
    let same = wait_for(LABEL_TIME, || same_shape(world).then_some(()));
    let (before, now) = (noted_shape(world), shape(world));
    assert!(
        same.is_some(),
        "sketch shape: expected {before:?}, got {now:?}"
    );
}

fn noted_shape(world: &BddWorld) -> Vec<f64> {
    let before = world.sketch.kv.get(SHAPE_BEFORE);
    let before = before.expect("shape before the action: expected a step that keeps it");
    serde_json::from_str(before).expect("shape as JSON")
}

fn same_shape(world: &BddWorld) -> bool {
    let (before, now) = (noted_shape(world), shape(world));
    let mut pairs = before.iter().zip(&now);
    before.len() == now.len() && pairs.all(|(a, b)| (a - b).abs() < VISIBLE_MOVE_CM)
}

/// A point or a radius of the sketch changed visibly after [`note_shape`].
///
/// # Example
/// `annotation::note_shape(world); annotation::shape_changed(world)`
pub(in crate::steps::sketch) fn shape_changed(world: &BddWorld) {
    let changed = wait_for(LABEL_TIME, || (!same_shape(world)).then_some(()));
    assert!(changed.is_some(), "sketch shape: expected a visible change");
}

/// The first circle of the sketch has the radius `millimetres`.
///
/// # Example
/// `annotation::circle_has_radius(world, 20.0)`
pub(in crate::steps::sketch) fn circle_has_radius(world: &BddWorld, millimetres: f64) {
    let rows = active_sketch_entities(world);
    let circle = rows.iter().find(|row| row.kind == "circle");
    let radius = circle.expect("a circle in the sketch").radius * 10.0;
    let same = (radius - millimetres).abs() < VISIBLE_MOVE_CM;
    assert!(
        same,
        "circle radius: expected {millimetres} mm, got {radius} mm"
    );
}

fn shape(world: &BddWorld) -> Vec<f64> {
    let rows = active_sketch_entities(world).into_iter();
    let numbers = |row: oblikovati_api::wire::SketchEntityInfo| {
        let points = row.points.unwrap_or_default().into_iter().flatten();
        points.flatten().chain([row.radius]).collect::<Vec<f64>>()
    };
    rows.flat_map(numbers).collect()
}
