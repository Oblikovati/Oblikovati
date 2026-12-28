// SPDX-License-Identifier: GPL-2.0-only
//! Live UI helpers for Overall Slot, Center Point Slot, and Arc Slot variants (#4430).

use super::{
    super::{
        dimensions_group::round_tool,
        pick,
        primitives_group::{
            rect_shape::{CHANGE_TIME, ROUNDED_MM},
            rect_tool,
        },
    },
    slot_tool,
};
use crate::{steps::expect, wait::wait_for, world::BddWorld};

type Place = [f64; 2];

const START: Place = [-0.5, -0.4];
const END: Place = [0.6, 0.2];

/// Start one of the Slot flyout variants (`Overall Slot`, `Center Point Slot`,
/// `Three Point Arc Slot`, `Center Point Arc Slot`) from the ribbon and wait for `prompt`.
pub(super) fn start_variant(world: &mut BddWorld, menu_label: &str, prompt: &str) {
    slot_tool::prepare_area(world);
    rect_tool::choose_beside(world, "Slot", menu_label);
    expect::status(world, &[prompt]);
}

pub(super) fn click_first(world: &mut BddWorld, next_prompt: &str) {
    let at = slot_tool::in_area(world, START);
    pick::click(world, at);
    expect::status(world, &[next_prompt]);
}

pub(super) fn click_second(world: &mut BddWorld, next_prompt: &str) {
    let at = slot_tool::in_area(world, END);
    pick::click(world, at);
    expect::status(world, &[next_prompt]);
}

pub(super) fn draw_overall(world: &mut BddWorld) {
    start_variant(world, "Overall Slot", "Select start point");
    click_first(world, "Select end point");
    click_second(world, "Select point on slot");
    slot_tool::click_side(world);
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
    slot_tool::asks_for_width(world);
    rect_tool::keys(world, &[width, "Return"]);
    expect::status(world, &["Select start point"]);
}

pub(super) fn draw_center_point(world: &mut BddWorld) {
    start_variant(world, "Center Point Slot", "Select center");
    click_first(world, "Select second point");
    click_second(world, "Select point on slot");
    slot_tool::click_side(world);
    expect::status(world, &["Select center"]);
}

pub(super) fn draw_center_point_with_width(world: &mut BddWorld, width: &str) {
    start_variant(world, "Center Point Slot", "Select center");
    click_first(world, "Select second point");
    click_second(world, "Select point on slot");
    rect_tool::keys(world, &[width, "Return"]);
    expect::status(world, &["Select center"]);
}

pub(super) fn draw_center_point_typed(
    world: &mut BddWorld,
    length: &str,
    angle: &str,
    width: &str,
) {
    start_variant(world, "Center Point Slot", "Select center");
    click_first(world, "Select second point");
    rect_tool::keys(world, &[length, "Tab", angle, "Return"]);
    slot_tool::asks_for_width(world);
    rect_tool::keys(world, &[width, "Return"]);
    expect::status(world, &["Select center"]);
}

/// Click the last visible dimension annotation matching `text` (useful when longitudinal and width
/// share the same numeric text, since width is created after longitudinal).
pub(super) fn open_last_dimension(world: &mut BddWorld, text: &str) {
    round_tool::press_d(world);
    let nodes = world.query_widgets().expect("query widgets");
    let found = nodes
        .iter()
        .rev()
        .find(|n| n.name == text && n.bounds.is_some())
        .and_then(|n| n.bounds);
    let [x, y, w, h] = found.unwrap_or_else(|| panic!("dimension {text:?}: not found in view"));
    world
        .click_at([x + w / 2, y + h / 2])
        .expect("click the dimension");
    expect::text_shown(world, &["Edit Dimension"]);
}

/// Cap-to-cap center distance in millimeters.
pub(super) fn has_center_distance(world: &BddWorld, expected_mm: f64) {
    slot_tool::has_caps(world);
    let fits = wait_for(CHANGE_TIME, || {
        let [(a, _), (b, _)] = slot_tool::caps(world);
        ((slot_tool::gap_mm(a, b) - expected_mm).abs() < ROUNDED_MM).then_some(())
    });
    let [(a, _), (b, _)] = slot_tool::caps(world);
    let actual = slot_tool::gap_mm(a, b);
    assert!(
        fits.is_some(),
        "slot center distance: expected {expected_mm} mm, got {actual} mm"
    );
}

pub(super) fn no_warning_and_nothing_new_for(world: &BddWorld, panel: &str) {
    expect::no_dialog_except(world, &[panel]);
    slot_tool::nothing_new(world);
}
