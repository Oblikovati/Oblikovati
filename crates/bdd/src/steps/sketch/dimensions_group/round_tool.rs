// SPDX-License-Identifier: GPL-2.0-only
//! The Dimension tool on circles and arcs in the live window (#4430): the choice of the size, the
//! preview at the pointer, the value editor, and the notice for a repeated size.

use super::super::{
    measure_tool,
    pick::{self, Target},
    shared_asserts::active_sketch_entities,
};
use super::{annotation, ops::fetch_active_dimensions};
use crate::KEYSYM_SHIFT_L;
use crate::{steps::expect, wait::wait_for, world::BddWorld};
use std::time::Duration;

const SOLVE_TIME: Duration = Duration::from_millis(3000);
/// Measured sizes have three decimals, in millimeters.
const ROUNDED_MM: f64 = 0.0006;
const EDITOR: &str = "Edit Dimension";

/// Start General Dimension with its key. The application uses Shift with the letter D, because
/// letters without Shift go to the Command Window.
///
/// # Example
/// `round_tool::press_d(world)`
pub(in crate::steps::sketch) fn press_d(world: &mut BddWorld) {
    let pressed = world.key_combo(&[KEYSYM_SHIFT_L], u32::from(b'd'));
    pressed.expect("press Shift+D");
    expect::status(world, &["Select an entity"]);
}

/// Start General Dimension with its key and select the curve at `target`.
///
/// # Example
/// `round_tool::select(world, Target::ArcNearStart)`
pub(in crate::steps::sketch) fn select(world: &mut BddWorld, target: Target) {
    press_d(world);
    pick::click(world, target);
    expect::status(world, &["Click the place of the text"]);
}

/// Open the menu with the sizes of the selected curve.
///
/// # Example
/// `round_tool::open_types(world)`
pub(in crate::steps::sketch) fn open_types(world: &mut BddWorld) {
    pick::right_click(world, Target::Empty);
    expect::text_shown(world, &["Diameter"]);
}

/// The open menu has a check mark at `checked` only, and also offers `others`.
///
/// # Example
/// `round_tool::types_offered(world, "Radius", &["Diameter", "Arc Length"])`
pub(in crate::steps::sketch) fn types_offered(world: &BddWorld, checked: &str, others: &[&str]) {
    expect::widget_checked(world, &[checked], true);
    expect::widget_checked(world, others, false);
    expect::widget_enabled(world, others, true);
}

/// Select the curve at `target` and choose the size `measure` in the menu.
///
/// # Example
/// `round_tool::select_size(world, Target::CirclePerimeter, "Radius")`
pub(in crate::steps::sketch) fn select_size(world: &mut BddWorld, target: Target, measure: &str) {
    select(world, target);
    open_types(world);
    annotation::choose_row(world, measure);
}

/// The size `text` follows the pointer, and the sketch does not have this dimension yet.
///
/// # Example
/// `round_tool::preview_shown(world, "16.771")`
pub(in crate::steps::sketch) fn preview_shown(world: &mut BddWorld, text: &str) {
    let placed = fetch_active_dimensions(world).len();
    pick::hover(world, Target::Empty);
    annotation::shown(world, &[text]);
    let status = "Click the place of the text";
    expect::status(world, &[status]);
    assert_eq!(fetch_active_dimensions(world).len(), placed);
}

/// Select a size of the curve at `target` and click the place of its text.
///
/// # Example
/// `round_tool::place_size(world, Target::ArcNearStart, "Diameter")`
pub(in crate::steps::sketch) fn place_size(world: &mut BddWorld, target: Target, measure: &str) {
    select_size(world, target, measure);
    annotation::place_text(world);
}

/// Place a size, type its new value, and leave the tool.
///
/// # Example
/// `round_tool::make(world, (Target::CirclePerimeter, "Diameter"), "6")`
pub(in crate::steps::sketch) fn make(
    world: &mut BddWorld,
    (target, measure): (Target, &str),
    value: &str,
) {
    place_size(world, target, measure);
    annotation::type_value(world, value);
    leave(world);
}

/// The value editor of the dimension `name` holds `value`.
///
/// # Example
/// `round_tool::editor_holds(world, "d45", "6 mm")`
pub(in crate::steps::sketch) fn editor_holds(world: &BddWorld, name: &str, value: &str) {
    expect::text_shown(world, &[&format!("{EDITOR} : {name}")]);
    let normalized = trim_trailing_mm_zeros(value);
    expect::field_value(world, "Value", &normalized);
}

fn trim_trailing_mm_zeros(value: &str) -> String {
    let Some(num) = value.strip_suffix(" mm") else {
        return value.to_owned();
    };
    if !num.contains('.') {
        return value.to_owned();
    }
    let trimmed = num.trim_end_matches('0').trim_end_matches('.');
    format!("{trimmed} mm")
}

/// Start General Dimension and click the text `text`, which opens its editor.
///
/// # Example
/// `round_tool::reopen(world, "6")`
pub(in crate::steps::sketch) fn reopen(world: &mut BddWorld, text: &str) {
    press_d(world);
    annotation::click(world, text);
    expect::text_shown(world, &[EDITOR]);
}

/// Give the dimension `text` the size `value`, and leave the tool.
///
/// # Example
/// `round_tool::change(world, "40", "50")`
pub(in crate::steps::sketch) fn change(world: &mut BddWorld, text: &str, value: &str) {
    reopen(world, text);
    annotation::type_value(world, value);
    leave(world);
}

/// Close the window that refuses a value; the editor of `name` gets the keys with `value` again.
///
/// # Example
/// `round_tool::back_to_editor(world, "d72", "/")`
pub(in crate::steps::sketch) fn back_to_editor(world: &mut BddWorld, name: &str, value: &str) {
    super::ops::click_ui(world, "OK");
    expect::text_absent(world, &["Failed to edit dimension value"]);
    editor_holds(world, name, value);
}

/// Type into the open editor without accepting.
///
/// # Example
/// `round_tool::type_keys(world, "/")`
pub(in crate::steps::sketch) fn type_keys(world: &mut BddWorld, keys: &str) {
    expect::text_shown(world, &[EDITOR]);
    world.type_text(keys).expect("type into the value editor");
    expect::field_value(world, "Value", keys);
}

/// The editor is closed and its warning is not visible.
///
/// # Example
/// `round_tool::editor_closed(world)`
pub(in crate::steps::sketch) fn editor_closed(world: &BddWorld) {
    expect::text_absent(world, &[EDITOR]);
}

/// The editor is closed, and General Dimension waits for the next geometry.
///
/// # Example
/// `round_tool::asks_for_geometry(world)`
pub(in crate::steps::sketch) fn asks_for_geometry(world: &BddWorld) {
    editor_closed(world);
    expect::status(world, &["Select an entity"]);
}

/// Press Escape until no tool is active.
///
/// # Example
/// `round_tool::leave(world)`
pub(in crate::steps::sketch) fn leave(world: &mut BddWorld) {
    let is_ready = |world: &BddWorld| {
        let status = world.client().expect("wire client").status().text();
        status.expect("status.text").text.contains("Ready")
    };
    for _ in 0..3 {
        if is_ready(world) {
            return;
        }
        annotation::escape(world, 1);
    }
    expect::status(world, &["Ready"]);
}

/// Leave the tool and select the curve at `target` with Measure.
///
/// # Example
/// `round_tool::measure(world, Target::ArcNearStart)`
pub(in crate::steps::sketch) fn measure(world: &mut BddWorld, target: Target) {
    leave(world);
    measure_tool::select(world, &[target]);
}

/// Leave General Dimension, open Measure, and pick either a minor or major arc.
pub(in crate::steps::sketch) fn measure_arc(world: &mut BddWorld) {
    leave(world);
    measure_tool::select_any(world, &[Target::ArcNearStart, Target::MajorArcNearStart]);
}

/// The notice `title` says that the sketch has the size already, and it has a Cancel button.
///
/// # Example
/// `round_tool::exists_already(world, "Create Diameter Dimension")`
pub(in crate::steps::sketch) fn exists_already(world: &BddWorld, title: &str) {
    expect::text_shown(world, &[title, "Sketch dimension already exists", "Cancel"]);
}

/// The first curve of the wire kind `kind` has the radius `millimetres`.
///
/// # Example
/// `round_tool::has_radius(world, "arc", 25.0)`
pub(in crate::steps::sketch) fn has_radius(world: &BddWorld, kind: &str, millimetres: f64) {
    let radius = || {
        let rows = active_sketch_entities(world);
        let curve = rows.iter().find(|row| row.kind == kind);
        curve.map(|curve| curve.radius * 10.0)
    };
    let fits = |found: f64| (found - millimetres).abs() < ROUNDED_MM;
    let settled = wait_for(SOLVE_TIME, || radius().filter(|found| fits(*found)));
    assert!(
        settled.is_some(),
        "radius of the {kind}: expected {millimetres} mm, got {:?} mm",
        radius()
    );
}

/// The view shows `text`, and the first curve of the kind `kind` has the radius `millimetres`.
///
/// # Example
/// `round_tool::shows_size(world, "50", ("arc", 25.0))`
pub(in crate::steps::sketch) fn shows_size(
    world: &BddWorld,
    text: &str,
    (kind, millimetres): (&str, f64),
) {
    annotation::shown(world, &[text]);
    has_radius(world, kind, millimetres);
}

/// The view does not show `text`, and the sketch still has a curve of the kind `kind`.
///
/// # Example
/// `round_tool::text_gone(world, "50", "arc")`
pub(in crate::steps::sketch) fn text_gone(world: &BddWorld, text: &str, kind: &str) {
    annotation::absent(world, text);
    expect::sketch_has(world, kind, 1);
}

/// No size follows the pointer, and no tool is active.
///
/// # Example
/// `round_tool::preview_gone(world)`
pub(in crate::steps::sketch) fn preview_gone(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    let placed = numbers_in_view(world);
    pick::hover(world, Target::Empty);
    assert_eq!(numbers_in_view(world), placed, "texts of the sketch");
    let sizes = fetch_active_dimensions(world).len();
    assert_eq!(placed, sizes, "each text belongs to a dimension");
}

/// How many texts of the view are the size of a dimension.
///
/// # Example
/// `round_tool::numbers_in_view(world)`
pub(in crate::steps::sketch) fn numbers_in_view(world: &BddWorld) -> usize {
    let nodes = world.query_widgets().expect("query widgets");
    let is_size = |name: &str| {
        let text = annotation::plain_text(name);
        text.trim_matches(['(', ')']).parse::<f64>().is_ok()
    };
    let labels = nodes.iter().filter(|node| node.role == "label");
    labels.filter(|node| is_size(&node.name)).count()
}

/// The text of the radius that the first arc has now follows the pointer.
///
/// # Example
/// `round_tool::radius_preview_shown(world)`
pub(in crate::steps::sketch) fn radius_preview_shown(world: &mut BddWorld) {
    let rows = active_sketch_entities(world);
    let arc = rows.iter().find(|row| row.kind == "arc").expect("an arc");
    let millimetres = (arc.radius * 10.0 * 1000.0).round() / 1000.0;
    preview_shown(world, &millimetres.to_string());
}

/// The sketch has an arc, and no dimension sets its radius.
///
/// # Example
/// `round_tool::radius_is_free(world)`
pub(in crate::steps::sketch) fn radius_is_free(world: &BddWorld) {
    expect::sketch_has(world, "arc", 1);
    let sizes = fetch_active_dimensions(world);
    let radius = sizes.iter().find(|size| size.kind == "radius");
    assert!(radius.is_none(), "expected a free radius, got {radius:?}");
}

/// The sketch has no dimension at all.
///
/// # Example
/// `round_tool::has_no_size(world)`
pub(in crate::steps::sketch) fn has_no_size(world: &BddWorld) {
    let sizes = fetch_active_dimensions(world);
    assert!(sizes.is_empty(), "expected no dimension, got {sizes:?}");
}

/// The sketch has an arc without a dimension of its length.
///
/// # Example
/// `round_tool::length_is_free(world)`
pub(in crate::steps::sketch) fn length_is_free(world: &BddWorld) {
    expect::sketch_has(world, "arc", 1);
    let sizes = fetch_active_dimensions(world);
    let length = sizes.iter().find(|size| size.kind == "arcLength");
    assert!(length.is_none(), "expected no arc length, got {length:?}");
}

/// The view shows the driving radius that the sketch already has.
///
/// # Example
/// `round_tool::radius_text_shown(world)`
pub(in crate::steps::sketch) fn radius_text_shown(world: &BddWorld) {
    let sizes = fetch_active_dimensions(world);
    let radius = sizes.iter().find(|size| size.kind == "radius");
    let radius = radius.expect("a radius dimension").value * 10.0;
    let text = ((radius * 1000.0).round() / 1000.0).to_string();
    annotation::shown(world, &[&text]);
}
