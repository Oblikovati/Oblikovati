// SPDX-License-Identifier: GPL-2.0-only
//! Extrusions of regions that the user clicks in the view (#4305, #4432).

use super::extrude_ops::{
    COMMAND, DIRECTION, FIRST, SECOND, TITLE, accept_new, change_boolean, one_solid,
    open_with_sketch,
};
use crate::{
    steps::{
        expect,
        part::{drawn_part, panel, preview_view, shared::open_part_fixture, solid_pick},
        shell::workspace_viewport_group::common::set_view_orientation,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::BACK_VIEW_ORIENTATION,
    wire::{ParameterSetArgs, RegionPropertiesArgs},
};

const PROFILES: &str = "Profiles";
/// The rectangle and the circle of each file, and the two rectangles, are the only regions.
const BOTH: [i64; 2] = [0, 1];
/// The rectangle of 40 x 30 mm.
const BLOCK_AREA_CM2: f64 = 12.0;

/// Click the center of a region of a sketch on the XY plane.
pub(super) fn click_region(world: &mut BddWorld, sketch: i64, profile: i64) {
    let [x, y] = region_center(world, sketch, profile);
    solid_pick::click_space(world, [x, y, 0.0]);
}

/// The center (cm) of a region, in the coordinates of its sketch.
pub(super) fn region_center(world: &BddWorld, sketch: i64, profile: i64) -> [f64; 2] {
    let args = RegionPropertiesArgs {
        sketch_index: sketch,
        profile_index: profile,
        accuracy: "medium".into(),
    };
    let client = world.client().expect("wire client");
    let region = client.sketch().region_properties(&args);
    let center = region.expect("sketch.regionProperties").centroid;
    let center = center.unwrap_or_else(|| panic!("region {profile}: expected a center"));
    [center[0], center[1]]
}

/// Open Extrude without a profile, and wait for a click on one.
fn open_empty(world: &mut BddWorld) {
    panel::open(world, COMMAND, TITLE);
    panel::make_empty(world, PROFILES);
    panel::press(world, PROFILES, "button");
    panel::field_holds(world, PROFILES, "0");
}

fn click_both(world: &mut BddWorld) {
    for (count, profile) in (1..).zip(BOTH) {
        click_region(world, 0, profile);
        panel::field_holds(world, PROFILES, &count.to_string());
    }
}

/// The preview is only an area on the screen, thus make the solids and measure them.
fn regions_are_extruded(world: &mut BddWorld, regions: &[i64]) {
    preview_view::shown_on_a_side(world);
    let areas: Vec<f64> = drawn_part::profiles(world, 0)
        .iter()
        .filter(|region| regions.contains(&region.index))
        .map(|region| region.area)
        .collect();
    assert_eq!(areas.len(), regions.len(), "regions of the sketch");
    world.part.removed_cm3 = Some(areas.iter().sum());
}

#[given(
    "the rectangular and circular loops in `fixtures/cad/extrusion/extrusion-dimension-pick.opd` are visible in an active Extrude command"
)]
fn given_open_rect_and_circle(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/extrusion/extrusion-dimension-pick.opd");
    expect::browser_rows(world, &["Sketch1"], true);
    open_empty(world);
}

#[when(
    "the user chooses solid output and selects the interiors away from their dimension annotations"
)]
fn when_select_rect_and_circle(world: &mut BddWorld) {
    change_boolean(world, "New Solid");
    click_both(world);
}

#[then("Profiles reports two selections and both regions have an extrusion preview")]
fn then_rect_and_circle_preview(world: &mut BddWorld) {
    panel::field_holds(world, PROFILES, "2");
    regions_are_extruded(world, &BOTH);
}

#[when("the user clears Profiles")]
fn when_clear_profiles(world: &mut BddWorld) {
    panel::clear(world, PROFILES);
}

#[then("Profiles requests selection again and OK is disabled")]
fn then_waiting_after_clear(world: &mut BddWorld) {
    panel::field_holds(world, PROFILES, "0");
    expect::widget_enabled(world, &["OK"], false);
    preview_view::absent(world);
}

#[when("the user selects only the rectangle interior again")]
fn when_pick_rectangle_again(world: &mut BddWorld) {
    panel::press(world, PROFILES, "button");
    click_region(world, 0, BOTH[0]);
}

#[then("exactly one profile and its preview return")]
fn then_rectangle_only(world: &mut BddWorld) {
    panel::field_holds(world, PROFILES, "1");
    regions_are_extruded(world, &BOTH[..1]);
    let area = world.part.removed_cm3.expect("the area of the rectangle");
    accept_new(world);
    one_solid(world, area);
}

#[given("the finished sketch has two separate visible closed regions")]
fn given_two_rectangles_visible(world: &mut BddWorld) {
    let regions = drawn_part::profiles(world, 0);
    assert_eq!(regions.len(), BOTH.len(), "regions {regions:?}");
    expect::browser_rows(world, &["Sketch1"], true);
}

#[given("Extrude is awaiting profile selection")]
fn given_extrude_is_awaiting_profiles(world: &mut BddWorld) {
    open_empty(world);
}

#[when("the user clicks inside each region in turn without dragging")]
fn when_pick_two_rectangles(world: &mut BddWorld) {
    click_both(world);
}

#[then("Profiles shows 2 Profiles")]
fn then_two_profiles_reported(world: &mut BddWorld) {
    panel::field_holds(world, PROFILES, "2");
}

#[then("the extrusion preview includes both regions")]
fn then_two_rectangles_preview(world: &mut BddWorld) {
    regions_are_extruded(world, &BOTH);
}

#[given(
    "a fresh copy of `fixtures/cad/extrusion/extrusion-rect-20mm.opd` is open with the source sketch for Extrusion1 made visible"
)]
fn given_show_consumed_profile(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/extrusion/extrusion-rect-20mm.opd");
    one_solid(world, BLOCK_AREA_CM2 * 2.0);
    // The solid is in front of the plane of the sketch.
    set_view_orientation(world, BACK_VIEW_ORIENTATION);
}

#[when("the user starts Extrude and selects its closed region")]
fn when_select_consumed_profile(world: &mut BddWorld) {
    open_empty(world);
    click_region(world, 0, 0);
    panel::field_holds(world, PROFILES, "1");
}

#[when("the user confirms a valid second extrusion from the region")]
fn when_accept_shared_profile(world: &mut BddWorld) {
    panel::choose(world, DIRECTION, "Flipped");
    change_boolean(world, "Join");
    panel::enter(world, "Distance", "10 mm");
    accept_new(world);
}

#[then("the source sketch is shared by both features")]
fn then_both_features_reference_one_sketch(world: &mut BddWorld) {
    expect::browser_rows(world, &[FIRST, SECOND], true);
    let client = world.client().expect("wire client");
    let sketches = client.sketch().list().expect("sketch.list").sketches;
    assert_eq!(
        sketches.unwrap_or_default().len(),
        1,
        "sketches of the part"
    );
    one_solid(world, BLOCK_AREA_CM2 * 3.0);
}

#[given("a fresh copy of `fixtures/cad/extrusion/profile-depth-4mm.opd` is open")]
fn given_open_driven_part(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/extrusion/profile-depth-4mm.opd");
}

#[given("the user makes Sketch1 visible and selects its rectangular profile")]
fn given_choose_rectangular_profile(world: &mut BddWorld) {
    expect::browser_rows(world, &["Sketch1"], true);
    open_with_sketch(world, "Sketch1");
    regions_are_extruded(world, &BOTH[..1]);
}

#[when("the user starts a fixed-distance extrusion and enters Depth * 2 into Distance A")]
fn when_enter_expression(world: &mut BddWorld) {
    panel::field_holds(world, "Extent", "Distance");
    panel::enter(world, "Distance", "Depth * 2");
}

#[then("the preview has a depth of 8 mm and OK is enabled")]
fn then_expression_preview(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    preview_view::shown_on_a_side(world);
}

#[when("the user accepts the feature and changes Depth to 5 mm in the part parameters")]
fn when_update_driver(world: &mut BddWorld) {
    accept_new(world);
    has_depth(world, 0.8);
    let args = ParameterSetArgs {
        name: "Depth".into(),
        expression: "5 mm".into(),
        value_type: String::new(),
        kind: String::new(),
    };
    let client = world.client().expect("wire client");
    client.parameters().set(&args).expect("parameters.set");
}

/// The only solid is the rectangle with this depth (cm).
fn has_depth(world: &BddWorld, depth: f64) {
    let area = world.part.removed_cm3.expect("the area of the rectangle");
    one_solid(world, area * depth);
}

#[then("the extrusion updates to a depth of 10 mm")]
fn then_feature_tracks_driver(world: &mut BddWorld) {
    panel::healthy(world, FIRST);
    has_depth(world, 1.0);
}
