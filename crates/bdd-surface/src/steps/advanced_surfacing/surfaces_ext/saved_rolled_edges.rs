// SPDX-License-Identifier: GPL-2.0-only
//! Fillet flanges and tube flanges whose Edit Feature panel must show the same settings after a
//! save, a close and a reopen of the document (#4405).

use super::{
    panel_settings::{
        Setting::{self, Choice, On, Section, Size},
        assert_settings, enter_settings,
    },
    rolled_bodies::{common_edge, free_edge, new_surfaces},
    tubes::preview_with,
};
use crate::{
    steps::{
        advanced_surfacing::{
            audit::{
                collections::add_flat_patch,
                notes::{recall, remember},
            },
            edit_panel::{set_open_choice, show_field},
            geometry_probe::distance,
            table_cells::{add_row, row_cell},
            tool_picks::{accept, begin, made, new_features, pick_edge_near},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const STATION: [&str; 2] = ["Position", "Value"];
/// The size at the middle, which is not the size at the two ends.
const MIDDLE_LENGTH: &str = "12 mm";
const MIDDLE_RADIUS: &str = "4 mm";

/// The note with the place in `SIZES` of the size that has the stations.
const VARIABLE: &str = "flange-variable";
/// The sizes at the two ends and at the middle, for each choice of the variable.
const SIZES: [(&str, [&str; 2]); 3] = [
    ("Radius", ["3 mm", "5 mm"]),
    ("Length", ["10 mm", "14 mm"]),
    ("Angle", ["90 deg", "60 deg"]),
];

const DRAFT_WALL: [Setting; 4] = [
    Choice("Wall Type", "Draft"),
    Size("Wall Angle", "5 deg"),
    On("Flip Wall"),
    Choice("Shift Method", "Flange+Fillet"),
];
const SMALL_FILLET: [Setting; 4] = [
    Size("Radius", "3 mm"),
    On("Flip Fillet"),
    Size("Sweep Angle", "60 deg"),
    Size("Length", "12 mm"),
];
const FILLET_RANGE: [Setting; 4] = [
    Section("Fillet Flange Range", "Modify Range"),
    On("Modify Range"),
    Size("Range Start", "0.1"),
    Size("Range End", "0.8"),
];
const WALL_AND_TRIM: [Setting; 2] = [On("Show Wall"), On("Auto Trim")];
const TUBE_SETTINGS: [Setting; 6] = [
    Size("Radius", "2 mm"),
    On("Flip Tube"),
    Choice("Flange Type", "Sweep angle"),
    Size("Sweep Angle", "60 deg"),
    On("Flip Flange"),
    Size("Length", "8 mm"),
];
const TUBE_RANGE: [Setting; 4] = [
    Section("Tube Flange Range", "Modify Range"),
    On("Modify Range"),
    Size("Range Start", "0.2"),
    Size("Range End", "0.9"),
];

/// A flat panel, with the panel of the tool open and one side of the flat panel picked.
fn preview_fillet(world: &mut BddWorld) {
    add_flat_patch(world, "SavedPanel", [0.0, 10.0], [0.0, 10.0]);
    begin(world, "Fillet Flange");
    pick_edge_near(world, "Edges", [10.0, 5.0, 0.0]);
}

fn preview_tube(world: &mut BddWorld) {
    preview_with(world, "Tube Flange", "Curves");
}

fn finish_with(world: &mut BddWorld, settings: &[Setting]) {
    enter_settings(world, settings);
    accept(world);
}

/// Add a station with the size `value` at the middle of the curve.
fn add_middle_station(world: &mut BddWorld, value: &str) {
    add_row(world, "Add Station", STATION, ["0.5", value]);
}

fn assert_stations(world: &mut BddWorld, [end, middle]: [&str; 2]) {
    show_field(world, "Add Station");
    for (at, size) in [("0", end), ("0.5", middle), ("1", end)] {
        row_cell(world, STATION, at, |shown| shown == size);
    }
}

/// A flipped fillet is on the other side of the wall, where the panel has no part at its boundary.
/// Thus the wall is on a curve inside the panel.
#[given(
    "a committed fillet flange with Wall Type Draft, Angle 5 degrees, wall Flip on, Shift Method Flange+Fillet, Radius 3 mm, fillet Flip on, Sweep Angle 60 degrees and Length 12 mm"
)]
fn given_fillet_with_settings(world: &mut BddWorld) {
    preview_with(world, "Fillet Flange", "Edges");
    enter_settings(world, &DRAFT_WALL[..1]);
    enter_settings(world, &[Choice("Draft Vector", "Z")]);
    enter_settings(world, &DRAFT_WALL[1..]);
    finish_with(world, &SMALL_FILLET);
}

#[then(
    "Wall Type shows Draft, Angle shows 5 degrees, wall Flip is on and Shift Method shows Flange+Fillet"
)]
fn then_wall_is_kept(world: &mut BddWorld) {
    assert_settings(world, &DRAFT_WALL);
}

#[then("Radius shows 3 mm, fillet Flip is on, Sweep Angle shows 60 degrees and Length shows 12 mm")]
fn then_fillet_is_kept(world: &mut BddWorld) {
    assert_settings(world, &SMALL_FILLET);
}

#[given(
    regex = "^a committed fillet flange with Variable \"(Radius|Length|Angle)\" and three stations at the start, the middle and the end of the boundary$"
)]
fn given_fillet_with_stations(world: &mut BddWorld, variable: String) {
    preview_fillet(world);
    enter_settings(world, &[Size("Radius", "3 mm")]);
    let index = SIZES.iter().position(|(name, _)| *name == variable);
    let index = index.expect("Radius, Length or Angle");
    remember(world, VARIABLE, &[index as f64]);
    let [_, middle] = SIZES[index].1;
    choose_variable(world, &variable);
    add_middle_station(world, middle);
    accept(world);
}

fn choose_variable(world: &mut BddWorld, variable: &str) {
    set_open_choice(world, "Variable", variable);
}

#[then(regex = "^Variable shows \"(Radius|Length|Angle)\"$")]
fn then_variable_is_kept(world: &mut BddWorld, variable: String) {
    show_field(world, "Variable");
    expect::field_value(world, "Variable", &variable);
}

#[then("the three stations show the same positions and values as before the save")]
fn then_stations_are_kept(world: &mut BddWorld) {
    let index = recall(world, VARIABLE)[0] as usize;
    assert_stations(world, SIZES[index].1);
}

#[given("a committed fillet flange with Modify Range on, start 0.1 and end 0.8")]
fn given_fillet_with_range(world: &mut BddWorld) {
    preview_fillet(world);
    finish_with(world, &FILLET_RANGE);
}

#[then("Modify Range is on with start 0.1 and end 0.8")]
fn then_fillet_range_is_kept(world: &mut BddWorld) {
    assert_settings(world, &FILLET_RANGE);
}

#[given("a committed fillet flange with Show Wall on and Auto Trim on")]
fn given_fillet_with_wall(world: &mut BddWorld) {
    preview_fillet(world);
    finish_with(world, &WALL_AND_TRIM);
}

#[then("Show Wall is on and Auto Trim is on")]
fn then_wall_and_trim_are_kept(world: &mut BddWorld) {
    assert_settings(world, &WALL_AND_TRIM);
}

#[then(regex = "^the feature owns a (?:fillet|tube) surface and a separate flange surface$")]
fn then_feature_has_two_surfaces(world: &mut BddWorld) {
    let [roll, flange] = new_surfaces(world);
    common_edge(world, &roll, &flange);
}

/// The tool adds one feature, and the two bodies have its name in the list of bodies.
#[then("both surfaces are listed together under the feature")]
fn then_surfaces_are_one_group(world: &mut BddWorld) {
    assert_eq!(new_features(world).len(), 1, "features of the tool");
    let feature = made(world);
    let bodies = new_surfaces::<2>(world);
    assert!(
        bodies.iter().all(|body| body.feature_name == feature),
        "expected two surfaces of {feature:?}, got {bodies:?}"
    );
}

#[given(
    "a committed tube flange with Radius 2 mm, tube Flip on, Type Sweep angle, Sweep Angle 60 degrees, flange Flip on and Length 8 mm"
)]
fn given_tube_with_settings(world: &mut BddWorld) {
    preview_tube(world);
    finish_with(world, &TUBE_SETTINGS);
}

#[then(
    "Radius shows 2 mm, tube Flip is on, Type shows Sweep angle, Sweep Angle shows 60 degrees, flange Flip is on and Length shows 8 mm"
)]
fn then_tube_is_kept(world: &mut BddWorld) {
    assert_settings(world, &TUBE_SETTINGS);
}

#[given(
    "a committed tube flange with Variable Radius and the stations 2 mm at the start, 4 mm at the middle and 2 mm at the end of the curve"
)]
fn given_tube_with_stations(world: &mut BddWorld) {
    preview_tube(world);
    enter_settings(world, &TUBE_SETTINGS[..1]);
    add_middle_station(world, MIDDLE_RADIUS);
    accept(world);
}

#[then("the radius stations show 2 mm at the start, 4 mm at the middle and 2 mm at the end")]
fn then_tube_stations_are_kept(world: &mut BddWorld) {
    assert_stations(world, ["2 mm", MIDDLE_RADIUS]);
}

#[given(
    "a tube flange preview with Variable Radius and a radius station of 4 mm at the middle of the curve"
)]
fn given_tube_preview_with_station(world: &mut BddWorld) {
    preview_tube(world);
    enter_settings(world, &TUBE_SETTINGS[..1]);
    add_middle_station(world, MIDDLE_RADIUS);
}

#[when("I set Variable to Length and add a length station of 12 mm at the middle of the curve")]
fn when_add_length_station(world: &mut BddWorld) {
    choose_variable(world, "Length");
    add_middle_station(world, MIDDLE_LENGTH);
}

#[when("I set Variable back to Radius")]
fn when_choose_radius_again(world: &mut BddWorld) {
    choose_variable(world, "Radius");
}

#[then("the radius station of 4 mm at the middle is still present")]
fn then_radius_station_stays(world: &mut BddWorld) {
    row_cell(world, STATION, "0.5", |shown| shown == MIDDLE_RADIUS);
}

/// The flange is straight across the curve, thus its length is the distance between the middles of
/// its two edges along the curve.
#[then("the flange is 12 mm long at the middle of the curve")]
fn then_flange_has_station_length(world: &mut BddWorld) {
    accept(world);
    let [tube, flange] = new_surfaces(world);
    let length = distance(
        common_edge(world, &flange, &tube)[4],
        free_edge(world, &flange, &tube)[4],
    );
    assert!((length - 1.2).abs() < 1e-3, "expected 1.2 cm, got {length}");
}

#[given("a committed tube flange whose Tube Flange Range is on with start 0.2 and end 0.9")]
fn given_tube_with_range(world: &mut BddWorld) {
    preview_tube(world);
    finish_with(world, &TUBE_RANGE);
}

#[then("the range is on with start 0.2 and end 0.9")]
fn then_tube_range_is_kept(world: &mut BddWorld) {
    assert_settings(world, &TUBE_RANGE);
}
