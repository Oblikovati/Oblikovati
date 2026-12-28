// SPDX-License-Identifier: GPL-2.0-only
//! The command Center to Center Slot in the live window (#4430). Each step uses the ribbon, the
//! mouse, and the keys, and then compares the curves of the sketch.

use super::super::{
    measure_tool,
    pick::{self, Target},
    primitives_group::{
        rect_shape::{self, CHANGE_TIME, ROUNDED_MM, ends_of, lines, moves, note_lines, noted},
        rect_tool::{self, EMPTY_VIEW},
    },
    shared::{active_sketch_index, open_ribbon_tool},
    shared_asserts::active_sketch_entities,
};
use crate::{steps::expect, wait::wait_for, world::BddWorld};
use oblikovati_api::wire::{SketchArgs, SketchEntityInfo};

type Place = [f64; 2];

/// The picks from the middle of the free area, in centimeters.
const START: Place = [-0.5, -0.4];
const END: Place = [0.6, 0.2];
const SIDE: Place = [-0.1, 0.25];
/// A place without geometry in the fixtures that are not empty, in centimeters.
const FREE_AREA: Place = [-20.0, -20.0];
/// The scenario state has the middle of the area for the picks.
const AREA: &str = "slot_area";
/// The scenario state has the number of free directions before the command.
const NEEDED_BEFORE: &str = "slot_needed_before";
/// The two ends of a slot.
const CAPS: usize = 2;
/// A pick between the middle and an end of a cap, as a part of a full turn.
const BESIDE_MIDDLE: f64 = 0.1;

fn arcs(world: &BddWorld) -> Vec<SketchEntityInfo> {
    let rows = active_sketch_entities(world).into_iter();
    rows.filter(|row| row.kind == "arc").collect()
}

/// The center of each cap of the newest slot, with its radius.
fn caps(world: &BddWorld) -> [(Place, f64); CAPS] {
    let arcs = arcs(world);
    let newest = &arcs[arcs.len().saturating_sub(CAPS)..];
    let cap = |arc: &SketchEntityInfo| {
        let center = arc.points.iter().flatten().flatten().next();
        let center = center.and_then(|center| Place::try_from(center.as_slice()).ok());
        (center.expect("the center of an arc"), arc.radius)
    };
    let caps: Vec<_> = newest.iter().map(cap).collect();
    <[(Place, f64); CAPS]>::try_from(caps)
        .unwrap_or_else(|found| panic!("caps of the slot: expected two, got {found:?}"))
}

/// A place on the cap `number`, a part `turn` of a full turn away from its middle.
fn on_cap(world: &BddWorld, number: usize, turn: f64) -> Place {
    let caps = caps(world);
    let ((center, radius), (other, _)) = (caps[number], caps[1 - number]);
    let outward = (center[1] - other[1]).atan2(center[0] - other[0]);
    let angle = outward + turn * std::f64::consts::TAU;
    [
        center[0] + radius * angle.cos(),
        center[1] + radius * angle.sin(),
    ]
}

/// Start Center to Center Slot from the ribbon, and look at a free area.
///
/// # Example
/// `slot_tool::start(world)`
pub(super) fn start(world: &mut BddWorld) {
    prepare_area(world);
    open_ribbon_tool(world, "Sketch", "Slot");
    asks_for_start(world);
}

/// Start one of the Slot flyout variants (`Overall Slot`, `Center Point Slot`,
/// `Three Point Arc Slot`, `Center Point Arc Slot`) from the ribbon and wait for `prompt`.
pub(super) fn start_variant(world: &mut BddWorld, menu_label: &str, prompt: &str) {
    prepare_area(world);
    rect_tool::choose_beside(world, "Slot", menu_label);
    expect::status(world, &[prompt]);
}

fn prepare_area(world: &mut BddWorld) {
    // Each new sketch has a point at its origin.
    let is_empty = active_sketch_entities(world).len() <= 1;
    let area = if is_empty { [0.0; 2] } else { FREE_AREA };
    pick::look_at_area(world, area, EMPTY_VIEW);
    let area = serde_json::to_string(&area).expect("a place as JSON");
    world.sketch.kv.insert(AREA.into(), area);
    note_lines(world);
    note_needed(world);
}

pub(super) fn click_first(world: &mut BddWorld, next_prompt: &str) {
    let at = in_area(world, START);
    pick::click(world, at);
    expect::status(world, &[next_prompt]);
}

pub(super) fn click_second(world: &mut BddWorld, next_prompt: &str) {
    let at = in_area(world, END);
    pick::click(world, at);
    expect::status(world, &[next_prompt]);
}

pub(super) fn draw_overall(world: &mut BddWorld) {
    start_variant(world, "Overall Slot", "Select start point");
    click_first(world, "Select end point");
    click_second(world, "Select point on slot");
    click_side(world);
    expect::status(world, &["Select start point"]);
}

pub(super) fn draw_overall_with_width(world: &mut BddWorld, width: &str) {
    start_variant(world, "Overall Slot", "Select start point");
    click_first(world, "Select end point");
    click_second(world, "Select point on slot");
    rect_tool::keys(world, &[width, "Return"]);
    expect::status(world, &["Select start point"]);
}

pub(super) fn draw_overall_typed(world: &mut BddWorld, length: &str, angle: &str, width: &str) {
    start_variant(world, "Overall Slot", "Select start point");
    click_first(world, "Select end point");
    rect_tool::keys(world, &[length, "Tab", angle, "Return"]);
    asks_for_width(world);
    rect_tool::keys(world, &[width, "Return"]);
    expect::status(world, &["Select start point"]);
}

pub(super) fn no_warning_and_nothing_new_for(world: &BddWorld, panel: &str) {
    expect::no_dialog_except(world, &[panel]);
    nothing_new(world);
}

fn in_area(world: &BddWorld, place: Place) -> Target {
    let area = world.sketch.kv.get(AREA);
    let area = area.expect("a slot command: expected an earlier step that starts it");
    let area: Place = serde_json::from_str(area).expect("a place as JSON");
    Target::At([area[0] + place[0], area[1] + place[1]])
}

/// Click the center of the first cap.
///
/// # Example
/// `slot_tool::click_start(world)`
pub(super) fn click_start(world: &mut BddWorld) {
    let at = in_area(world, START);
    pick::click(world, at);
    asks_for_end(world);
}

/// Click the center of the first cap at the origin of the sketch.
///
/// # Example
/// `slot_tool::click_origin(world)`
pub(super) fn click_origin(world: &mut BddWorld) {
    pick::click(world, Target::At([0.0; 2]));
    asks_for_end(world);
}

/// Click the center of the second cap.
///
/// # Example
/// `slot_tool::click_end(world)`
pub(super) fn click_end(world: &mut BddWorld) {
    let at = in_area(world, END);
    pick::click(world, at);
    asks_for_width(world);
}

/// Click a place on the side of the slot.
///
/// # Example
/// `slot_tool::click_side(world)`
pub(super) fn click_side(world: &mut BddWorld) {
    let at = in_area(world, SIDE);
    pick::click(world, at);
}

/// Draw one slot with the mouse only.
///
/// # Example
/// `slot_tool::draw(world)`
pub(super) fn draw(world: &mut BddWorld) {
    start(world);
    click_start(world);
    click_end(world);
    click_side(world);
    asks_for_start(world);
}

/// Draw one slot with two clicks and the typed width `width`.
///
/// # Example
/// `slot_tool::draw_with_width(world, "3")`
pub(super) fn draw_with_width(world: &mut BddWorld, width: &str) {
    start(world);
    click_start(world);
    click_end(world);
    rect_tool::keys(world, &[width, "Return"]);
    asks_for_start(world);
}

/// Press Escape until no command is active.
///
/// # Example
/// `slot_tool::leave(world)`
pub(super) fn leave(world: &mut BddWorld) {
    rect_tool::leave(world);
}

/// # Example
/// `slot_tool::asks_for_start(world)`
pub(super) fn asks_for_start(world: &BddWorld) {
    expect::status(world, &["Select start center point"]);
}

/// # Example
/// `slot_tool::asks_for_end(world)`
pub(super) fn asks_for_end(world: &BddWorld) {
    expect::status(world, &["Select end center point"]);
}

/// The command asks for the width, and its panel has one size field.
///
/// # Example
/// `slot_tool::asks_for_width(world)`
pub(super) fn asks_for_width(world: &BddWorld) {
    expect::status(world, &["Select point on slot"]);
    expect::text_shown(world, &["Width"]);
    expect::text_absent(world, &["Angle"]);
}

/// One new slot is in the sketch: two equal caps, two sides that touch them, and a construction
/// line between the centers.
///
/// # Example
/// `slot_tool::is_drawn(world)`
pub(super) fn is_drawn(world: &BddWorld) {
    has_caps(world);
    let [(first, radius), (second, other)] = caps(world);
    assert!(
        (radius - other).abs() * 10.0 < ROUNDED_MM,
        "caps: expected equal radii, got {radius} and {other}"
    );
    let rows = lines(world);
    let newest = &rows[rows.len().saturating_sub(3)..];
    let middle = newest.iter().find(|line| line.construction);
    let middle = ends_of(middle.expect("a construction line between the centers"));
    let sides = newest.iter().filter(|line| !line.construction);
    let sides: Vec<_> = sides.map(ends_of).collect();
    assert_eq!(sides.len(), 2, "sides of the slot: got {sides:?}");
    for side in sides {
        let gap = gap_mm(first, side[0]).min(gap_mm(second, side[0]));
        let radius = radius * 10.0;
        assert!(
            (gap - radius).abs() < ROUNDED_MM,
            "side {side:?}: expected {radius} mm to a center, got {gap}"
        );
    }
    let gap = gap_mm(middle[0], first).min(gap_mm(middle[0], second));
    assert!(
        gap < ROUNDED_MM,
        "centerline {middle:?}: is off by {gap} mm"
    );
}

fn gap_mm(a: Place, b: Place) -> f64 {
    rect_shape::length_mm([a, b])
}

/// The sketch has the two caps of a slot.
///
/// # Example
/// `slot_tool::has_caps(world)`
pub(super) fn has_caps(world: &BddWorld) {
    let found = wait_for(CHANGE_TIME, || (arcs(world).len() >= CAPS).then_some(()));
    let count = arcs(world).len();
    assert!(found.is_some(), "arcs: expected {CAPS} caps, got {count}");
}

/// The view shows a mark for a tangent and for a parallel relation.
///
/// # Example
/// `slot_tool::glyphs_are_shown(world)`
pub(super) fn glyphs_are_shown(world: &BddWorld) {
    for relation in ["Tangent constraint", "Parallel constraint"] {
        expect::label_shown(world, relation);
    }
}

/// The sketch has only the point at its origin.
///
/// # Example
/// `slot_tool::is_empty(world)`
pub(super) fn is_empty(world: &BddWorld) {
    let rows = active_sketch_entities(world);
    assert!(rows.len() <= 1, "sketch: expected it empty, got {rows:?}");
}

/// The command drew nothing.
///
/// # Example
/// `slot_tool::nothing_new(world)`
pub(super) fn nothing_new(world: &BddWorld) {
    rect_shape::nothing_new(world);
}

/// No warning is open, and the command drew nothing.
///
/// # Example
/// `slot_tool::no_warning_and_nothing_new(world)`
pub(super) fn no_warning_and_nothing_new(world: &BddWorld) {
    expect::no_dialog_except(world, &["Center to Center Slot"]);
    nothing_new(world);
}

/// The status bar shows this number of needed dimensions.
///
/// # Example
/// `slot_tool::needs(world, 186)`
pub(super) fn needs(world: &BddWorld, count: i64) {
    expect::dimensions_needed(world, count);
    expect::text_shown(world, &[&format!("{count} dimensions needed")]);
}

/// The sketch needs as many dimensions as before the command.
///
/// # Example
/// `slot_tool::needs_as_before(world)`
pub(super) fn needs_as_before(world: &BddWorld) {
    let before = world.sketch.kv.get(NEEDED_BEFORE);
    let before = before.expect("a slot command: expected an earlier step that starts it");
    expect::dimensions_needed(world, before.parse().expect("a count"));
}

fn note_needed(world: &mut BddWorld) {
    let sketch_index = active_sketch_index(world);
    let client = world.client().expect("wire client");
    let status = client
        .sketch()
        .constraint_status(&SketchArgs { sketch_index });
    let needed = status.expect("sketch.constraintStatus").dof.to_string();
    world.sketch.kv.insert(NEEDED_BEFORE.into(), needed);
}

/// The caps are one above the other in the view.
///
/// # Example
/// `slot_tool::is_vertical_in_view(world)`
pub(super) fn is_vertical_in_view(world: &BddWorld) {
    let [(first, _), (second, _)] = caps(world);
    let [right, up] = pick::to_view(world, [second[0] - first[0], second[1] - first[1]]);
    assert!(
        right.abs() < ROUNDED_MM && up.abs() > 1.0,
        "slot in the view: expected it vertical, got {right} mm to the right and {up} mm up"
    );
}

/// Measure `count` caps, away from their middle points and their ends.
///
/// # Example
/// `slot_tool::measure_caps(world, 2)`
pub(super) fn measure_caps(world: &mut BddWorld, count: usize) {
    leave(world);
    pick::look_at_sketch(world);
    let targets: Vec<Target> = (0..count)
        .map(|number| Target::At(on_cap(world, number, BESIDE_MIDDLE)))
        .collect();
    measure_tool::select(world, &targets);
}

/// Each row is in the Measure panel two times, one time for each cap.
///
/// # Example
/// `slot_tool::both_caps_report(world, &["Radius 2.000 mm"])`
pub(super) fn both_caps_report(world: &BddWorld, expected: &[&str]) {
    measure_tool::reports(world, expected);
    let shown = measure_tool::rows(world);
    for row in expected {
        let count = shown.iter().filter(|name| name == row).count();
        assert!(
            count >= CAPS,
            "Measure row {row:?}: expected it for each cap, got {shown:?}"
        );
    }
}

/// Click the middle point of the cap that is lower in the Right view, where the sketch X axis
/// goes up.
///
/// # Example
/// `slot_tool::click_lower_cap_middle(world)`
pub(super) fn click_lower_cap_middle(world: &mut BddWorld) {
    let [(first, _), (second, _)] = caps(world);
    let lower = usize::from(second[0] < first[0]);
    let middle = on_cap(world, lower, 0.0);
    pick::click(world, Target::At(middle));
}

/// Click again near the place of the first center, but too far away for a snap to it.
///
/// # Example
/// `slot_tool::click_beside_start(world)`
pub(super) fn click_beside_start(world: &mut BddWorld) {
    let at = in_area(world, START);
    pick::click(world, at);
}

/// The size field without a typed value shows another length after a movement.
///
/// # Example
/// `slot_tool::length_follows_pointer(world)`
pub(super) fn length_follows_pointer(world: &mut BddWorld) {
    rect_tool::point_at_second(world);
    rect_tool::live_size_follows_pointer(world, "Length");
}

/// The slot has this width, in millimeters.
///
/// # Example
/// `slot_tool::is_wide(world, 4.0)`
pub(super) fn is_wide(world: &BddWorld, width: f64) {
    has_caps(world);
    let widths = || caps(world).map(|(_, radius)| radius * 20.0);
    let fits = || widths().iter().all(|now| (now - width).abs() < ROUNDED_MM);
    let found = wait_for(CHANGE_TIME, || fits().then_some(()));
    let widths = widths();
    assert!(
        found.is_some(),
        "slot: expected {width} mm wide, got {widths:?}"
    );
}

/// The construction line has another place than before the edit.
///
/// # Example
/// `slot_tool::centerline_moved(world)`
pub(super) fn centerline_moved(world: &BddWorld) {
    let rows = lines(world);
    let line = rows.iter().position(|line| line.construction);
    let line = line.expect("a construction line");
    let before = noted(world)[line];
    let shift = || {
        let now = ends_of(&lines(world)[line]);
        gap_mm(before[0], now[0]).max(gap_mm(before[1], now[1]))
    };
    moves("centerline", shift, |moved| moved > 0.1);
}
