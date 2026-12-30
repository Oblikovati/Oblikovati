// SPDX-License-Identifier: GPL-2.0-only
//! Draft flanges whose settings the Edit Feature panel must show after a save, a close and a
//! reopen of the document (#4405). The Given makes the flange with the API arguments that exist,
//! and sets the other options in its Edit Feature panel, thus an absent option fails by its name.

use super::super::{
    domain_checks::create_keypoint_line,
    edit_panel,
    geometry_probe::edge_key,
    shared::{add_named_feature, click_ui_widget},
    tool_windows::fill_field,
};
use crate::{steps::expect, world::BddWorld};
use cucumber::{given, then};
use serde_json::json;

/// Name of the flange that the step "choose Edit Feature on the draft flange" opens.
pub(super) const FLANGE: &str = "DraftFlange";
const EDGE: &str = "DraftEdge";
const ANGLE_STATIONS: [(&str, f64); 2] = [("Start Angle", 0.0), ("End Angle", 10.0)];
const LENGTH_STATIONS: [(&str, f64); 2] = [("Start Length", 10.0), ("End Length", 20.0)];

/// Add a flange of 15 mm and 3 degrees along `direction` on a line of 10 cm.
///
/// # Example
/// `add_draft_flange(world, [0.0, 1.0, 0.0]);`
pub(super) fn add_draft_flange(world: &mut BddWorld, direction: [f64; 3]) {
    create_keypoint_line(world, EDGE, [0.0, 0.0, 0.0], [10.0, 0.0, 0.0]);
    let args = json!({
        "sketchIndex": 0, "profileIndex": 0, "edgeRefs": [edge_key(world, EDGE, 0)],
        "type": "sweep", "direction": direction, "distance": "15 mm", "draftAngle": "3 deg"
    });
    add_named_feature(world, "ruledSurface", args, FLANGE);
}

/// Set the check boxes `names` of the open panel.
fn turn_on(world: &mut BddWorld, names: &[&str]) {
    for name in names {
        click_ui_widget(world, name);
        expect::widget_checked(world, &[name], true);
    }
}

fn assert_on(world: &mut BddWorld, names: &[&str]) {
    for name in names {
        expect::widget_checked(world, &[name], true);
    }
}

fn assert_number(world: &mut BddWorld, field: &str, expected: f64) {
    let shown = expect::number_in_field(world, field);
    assert!(
        (shown - expected).abs() < 1e-6,
        "{field}: expected {expected}, got {shown}"
    );
}

#[given(
    "a committed draft flange with Type Draft, Draft Angle 3 degrees, Length 15 mm, Length Mode Projected, Radial on and Flip Surface on"
)]
fn given_flange_with_length_mode(world: &mut BddWorld) {
    add_draft_flange(world, [0.0, 0.0, -1.0]);
    edit_panel::open(world, FLANGE);
    edit_panel::set_open_choice(world, "Length Mode", "Projected");
    turn_on(world, &["Radial", "Flip"]);
    edit_panel::close_with(world, "OK");
}

/// The panel names the type of a drafted flange "Sweep".
#[then(
    "Type shows Draft, Draft Angle shows 3 degrees, Length shows 15 mm and Length Mode shows Projected"
)]
fn then_length_settings_are_kept(world: &mut BddWorld) {
    expect::field_value(world, "Type", "Sweep");
    assert_number(world, "Angle", 3.0);
    assert_number(world, "Distance", 15.0);
    expect::field_value(world, "Length Mode", "Projected");
}

#[then("Radial is on and Flip Surface is on")]
fn then_radial_and_flip_are_on(world: &mut BddWorld) {
    assert_on(world, &["Radial", "Flip"]);
}

/// Enter the values of the stations in the panel of the flange.
fn enter_stations(world: &mut BddWorld, stations: [(&str, f64); 2], unit: &str) {
    edit_panel::open(world, FLANGE);
    for (field, value) in stations {
        fill_field(world, field, &format!("{value} {unit}"));
    }
    edit_panel::close_with(world, "OK");
}

#[given(
    "a committed draft flange on one curve with angle stations of 0 degrees at the start and 10 degrees at the end"
)]
fn given_flange_with_angle_stations(world: &mut BddWorld) {
    add_draft_flange(world, [0.0, 0.0, -1.0]);
    enter_stations(world, ANGLE_STATIONS, "deg");
}

#[given("length stations of 10 mm at the start and 20 mm at the end")]
fn given_length_stations(world: &mut BddWorld) {
    enter_stations(world, LENGTH_STATIONS, "mm");
}

#[then("the angle stations show 0 degrees at the start and 10 degrees at the end")]
fn then_angle_stations_are_kept(world: &mut BddWorld) {
    for (field, value) in ANGLE_STATIONS {
        assert_number(world, field, value);
    }
}

#[then("the length stations show 10 mm at the start and 20 mm at the end")]
fn then_length_stations_are_kept(world: &mut BddWorld) {
    for (field, value) in LENGTH_STATIONS {
        assert_number(world, field, value);
    }
}

#[given("a committed draft flange with Double Sided on and Intersect Flanges on")]
fn given_double_sided_flange(world: &mut BddWorld) {
    add_draft_flange(world, [0.0, 0.0, -1.0]);
    edit_panel::open(world, FLANGE);
    turn_on(world, &["Double Sided", "Intersect Flanges"]);
    edit_panel::close_with(world, "OK");
}

#[then("Double Sided is on and Intersect Flanges is on")]
fn then_double_sided_is_kept(world: &mut BddWorld) {
    assert_on(world, &["Double Sided", "Intersect Flanges"]);
}

#[given(
    "a committed draft flange with Crown Mode Proportional, a crown value of 0.2 and Crown Flip on"
)]
fn given_crowned_flange(world: &mut BddWorld) {
    add_draft_flange(world, [0.0, 0.0, -1.0]);
    edit_panel::open(world, FLANGE);
    edit_panel::set_open_choice(world, "Crown Mode", "Proportional");
    fill_field(world, "Crown Value", "0.2");
    turn_on(world, &["Crown Flip"]);
    edit_panel::close_with(world, "OK");
}

#[then("Crown Mode shows Proportional, the crown value shows 0.2 and Crown Flip is on")]
fn then_crown_is_kept(world: &mut BddWorld) {
    expect::field_value(world, "Crown Mode", "Proportional");
    assert_number(world, "Crown Value", 0.2);
    assert_on(world, &["Crown Flip"]);
}
