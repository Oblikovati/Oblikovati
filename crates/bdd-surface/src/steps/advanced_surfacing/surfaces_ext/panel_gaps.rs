// SPDX-License-Identifier: GPL-2.0-only
//! Panel gap along a curve on a panel (#4304, #4405).

use super::{
    panel_settings::{
        Setting::{self, Choice, On, Section, Size},
        assert_settings, enter_settings,
    },
    rolled_bodies::{assert_on_body, common_edge, new_surfaces},
    tubes::{CURVE_Y, preview_with},
};
use crate::{
    steps::{
        advanced_surfacing::{
            audit::notes::recall,
            edit_panel::show_field,
            geometry_probe::{Point3, distance, dot, minus},
            joints::assert_body_tangent,
            tool_picks::{accept, assert_value_refused, begin, made},
            tool_windows::fill_field,
            visible_region::assert_drawn_at,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::BodyInfo;

const PANEL_GAP: &str = "Panel Gap";
/// The selection of the curves that divide a panel.
pub(super) const GAP_CURVES: &str = "Primary Curves";
/// The note with the place on the split curve that the user picked.
pub(super) const SPLIT_PLACE: &str = "split-place";
/// Largest difference in cm between a measured distance and its value in a step (0.01 mm).
const GAP_CM: f64 = 1e-3;
const FLANGES: [Setting; 2] = [On("Create Primary Flange"), On("Create Secondary Flange")];
const RANGES: Setting = Section("Fillet-Flange Range", "Modify Primary Range");

const FIRST_VALUES: [Setting; 11] = [
    Choice("Gap Position", "Primary Side"),
    Size("Gap distance", "5 mm"),
    Size("Primary Center radius", "5 mm"),
    Size("Primary Form factor", "0.5"),
    Size("Secondary Center radius", "5 mm"),
    Size("Secondary Form factor", "0.5"),
    Size("Primary Sweep angle", "90 deg"),
    Size("Primary Length", "10 mm"),
    Size("Secondary Sweep angle", "90 deg"),
    Size("Secondary Length", "10 mm"),
    Choice("Trim Type", "Automatic"),
];
const CHANGED: [Setting; 4] = [
    Choice("Gap Position", "Centre line"),
    Size("Gap distance", "4 mm"),
    Choice("Primary Section Type", "G2 Curvature"),
    On("Closeout Flanges"),
];
const PRIMARY_RANGE: [Setting; 4] = [
    RANGES,
    On("Modify Primary Range"),
    Size("Primary Range Start", "0.2"),
    Size("Primary Range End", "0.8"),
];

fn preview_gap(world: &mut BddWorld) {
    preview_with(world, PANEL_GAP, GAP_CURVES);
}

fn build_gap(world: &mut BddWorld, settings: &[Setting]) {
    preview_gap(world);
    enter_settings(world, settings);
    accept(world);
}

#[given("Panel Gap is active with Gap Position Centre line and Gap distance 4 mm")]
fn given_panel_gap_active(world: &mut BddWorld) {
    begin(world, PANEL_GAP);
    enter_settings(world, &CHANGED[..2]);
}

#[given("Panel Gap is active with Create flange on for both sides and Closeout Flanges off")]
fn given_gap_without_closeout(world: &mut BddWorld) {
    begin(world, PANEL_GAP);
    assert_settings(world, &FLANGES);
    show_field(world, "Closeout Flanges");
    expect::widget_checked(world, &["Closeout Flanges"], false);
}

#[given("a panel gap preview")]
fn given_panel_gap_preview(world: &mut BddWorld) {
    preview_gap(world);
}

#[given("a panel gap preview with both flanges enabled")]
fn given_panel_gap_with_flanges(world: &mut BddWorld) {
    preview_gap(world);
    assert_settings(world, &FLANGES);
}

/// The walls of the two flanges are `width` cm apart, and the picked curve is in the middle between
/// them. The distance is across the gap, thus a curved panel does not change it.
fn assert_centred_gap(world: &BddWorld, sides: [[&BodyInfo; 2]; 2], width: f64) {
    let curve = recall(world, SPLIT_PLACE);
    let [first, second] = sides.map(|[roll, flange]| common_edge(world, flange, roll)[4]);
    let across = minus(second, first);
    let found = distance(first, second);
    let to_curve = minus([curve[0], curve[1], curve[2]], first);
    let middle = dot(to_curve, across) / found;
    assert!(
        (found - width).abs() <= GAP_CM && (middle - width / 2.0).abs() <= GAP_CM,
        "expected {width} cm with the curve in the middle, got {found} cm and {middle} cm"
    );
}

/// Each rolled edge is tangent to the panel and to its flange, and the panel is open at the curve.
#[then("rolled edges are built on both sides with a 4 mm minimum gap centred on the curve")]
fn then_rolled_edges_4mm_gap(world: &mut BddWorld) {
    let [first, first_flange, second, second_flange] = &new_surfaces(world);
    assert_body_tangent(world, first, 2);
    assert_body_tangent(world, second, 2);
    assert_centred_gap(world, [[first, first_flange], [second, second_flange]], 0.4);
    let at = recall(world, SPLIT_PLACE);
    assert_drawn_at(world, &made(world), &[], &[[at[0], at[1]]]);
}

#[when("I enable Closeout Flanges")]
fn when_enable_closeout_flanges(world: &mut BddWorld) {
    enter_settings(world, &[On("Closeout Flanges")]);
    accept(world);
}

/// The closeout surface is straight across the gap, thus its middle is between the two flanges.
#[then("a ruled surface joins the bottom edges of the two flanges")]
fn then_closeout_joins_flanges(world: &mut BddWorld) {
    let [_, first, _, second, closeout] = new_surfaces(world);
    let ends = [first, second].map(|flange| common_edge(world, &closeout, &flange)[4]);
    let middle: Point3 = std::array::from_fn(|axis| (ends[0][axis] + ends[1][axis]) / 2.0);
    assert_on_body(world, &closeout, &[middle]);
    let [low, side] = [middle[2], middle[1] - CURVE_Y];
    assert!(
        low < 0.0 && side.abs() <= 0.5,
        "expected it below the curve, got {middle:?}"
    );
}

#[when(regex = r"^I enter a section Radius of ([0-9.]+) mm$")]
fn when_enter_section_radius(world: &mut BddWorld, radius: String) {
    set_radius(world, &radius);
}

/// The first size of a section is its center radius, thus the user selects the radius.
fn set_radius(world: &mut BddWorld, radius: &str) {
    enter_settings(world, &[Choice("Primary Specify", "Radius")]);
    show_field(world, "Primary Radius");
    fill_field(world, "Primary Radius", &format!("{radius} mm"));
}

#[then("the value is refused because the range is 0.1 to 100 mm")]
fn then_section_radius_refused(world: &mut BddWorld) {
    assert_value_refused(world, &["0.1", "100"]);
}

#[then(
    "the result has a primary rolled edge, a primary flange, a secondary rolled edge and a secondary flange"
)]
fn then_gap_has_four_surfaces(world: &mut BddWorld) {
    let [first, first_flange, second, second_flange] = new_surfaces(world);
    common_edge(world, &first, &first_flange);
    common_edge(world, &second, &second_flange);
}

/// A closeout surface would be a fifth surface.
#[then("the result has no closeout surface")]
fn then_gap_has_no_closeout(world: &mut BddWorld) {
    let _four = new_surfaces::<4>(world);
}

#[given(
    "a panel gap built with Gap Position Primary Side, Gap distance 5 mm, Center radius 5 mm, Form factor 0.5, Sweep angle 90 degrees, Length 10 mm and Trim Type Automatic"
)]
fn given_gap_with_first_values(world: &mut BddWorld) {
    preview_gap(world);
    assert_settings(world, &FIRST_VALUES);
    accept(world);
}

#[given(
    "a panel gap built with Gap Position Centre line, Gap distance 4 mm, Primary Section Type G2 Curvature and Closeout Flanges on"
)]
fn given_gap_with_changed_values(world: &mut BddWorld) {
    build_gap(world, &CHANGED);
}

/// The tool does not trim a panel along a part of a curve, thus the trim is off here.
#[given(
    "a panel gap built with the primary range from 0.2 to 0.8 and the secondary range from 0 to 1"
)]
fn given_gap_with_range(world: &mut BddWorld) {
    preview_gap(world);
    enter_settings(world, &PRIMARY_RANGE);
    enter_settings(world, &[Choice("Trim Type", "Off")]);
    accept(world);
}

#[then("Gap Position is Primary Side and Gap distance is 5 mm")]
fn then_first_gap_is_kept(world: &mut BddWorld) {
    assert_settings(world, &FIRST_VALUES[..2]);
}

#[then("Center radius is 5 mm and Form factor is 0.5 on both sides")]
fn then_first_sections_are_kept(world: &mut BddWorld) {
    assert_settings(world, &FIRST_VALUES[2..6]);
}

#[then("Sweep angle is 90 degrees and Length is 10 mm on both sides")]
fn then_first_flanges_are_kept(world: &mut BddWorld) {
    assert_settings(world, &FIRST_VALUES[6..10]);
}

#[then("Trim Type is Automatic")]
fn then_trim_is_automatic(world: &mut BddWorld) {
    assert_settings(world, &FIRST_VALUES[10..]);
}

#[then("Gap Position is Centre line and Gap distance is 4 mm")]
fn then_changed_gap_is_kept(world: &mut BddWorld) {
    assert_settings(world, &CHANGED[..2]);
}

#[then("Primary Section Type is G2 Curvature")]
fn then_changed_section_is_kept(world: &mut BddWorld) {
    assert_settings(world, &CHANGED[2..3]);
}

#[then("Closeout Flanges is on")]
fn then_closeout_is_kept(world: &mut BddWorld) {
    assert_settings(world, &CHANGED[3..]);
}

#[then("the primary range is from 0.2 to 0.8")]
fn then_primary_range_is_kept(world: &mut BddWorld) {
    assert_settings(world, &PRIMARY_RANGE);
}

/// A side with its complete range has no change of the range.
#[then("the secondary range is from 0 to 1")]
fn then_secondary_range_is_complete(world: &mut BddWorld) {
    assert_settings(world, &[RANGES]);
    expect::widget_checked(world, &["Modify Secondary Range"], false);
}
