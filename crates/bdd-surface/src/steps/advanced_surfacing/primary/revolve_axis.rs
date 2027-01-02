// SPDX-License-Identifier: GPL-2.0-only
//! A revolve about a vector object, and a periodic revolve (#4405).

use super::revolve::{PROFILE, commit_revolve, given_planar_profile_beside_z, open_with_profile};
use crate::{
    steps::{
        advanced_surfacing::{
            curves_ext::project_inputs::{
                AXIS_ROW, GUIDE, GUIDE_DIRECTION, GUIDE_START, add_vector_object, pick_row,
            },
            edit_panel::{open, show_field},
            geometry_probe::{Point3, distance, edit_arguments, nearest_on_edge, surface_at},
            shared::click_ui_widget,
            tool_picks::{accept, made},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const NEW_DIRECTION: Point3 = [1.0, 0.1, -0.3];
/// The profile and the turn are exact, and the probe adds its own error.
const CLOSE_CM: f64 = 1e-5;
const TURN_STEPS: u32 = 8;

#[given("a committed revolve with Sweep Angle 360, Pitch 0 and Periodic on")]
fn given_periodic_revolve(world: &mut BddWorld) {
    commit_revolve(world, &[("Sweep Angle", "360 deg"), ("Pitch", "0 mm")]);
    let name = made(world);
    open(world, &name);
    show_field(world, "Periodic");
    click_ui_widget(world, "Periodic");
    accept(world);
}

#[then("Periodic is on")]
fn then_periodic_is_on(world: &mut BddWorld) {
    show_field(world, "Periodic");
    expect::widget_checked(world, &["Periodic"], true);
}

#[given("a committed revolve whose axis is a picked vector object")]
fn given_revolve_about_vector(world: &mut BddWorld) {
    given_planar_profile_beside_z(world);
    add_vector_object(world);
    open_with_profile(world, PROFILE);
    pick_row(world, "Axis", AXIS_ROW);
    accept(world);
    assert_turned_about(world, GUIDE_DIRECTION);
}

/// The vector object follows its line, thus a new end of the line turns it.
#[when("I change the direction of the vector object")]
fn when_turn_vector(world: &mut BddWorld) {
    let end: Point3 = std::array::from_fn(|i| GUIDE_START[i] + 5.0 * NEW_DIRECTION[i]);
    edit_arguments(world, GUIDE, &json!({ "points": [GUIDE_START, end] }));
}

#[then("the revolve rebuilds about the new direction")]
fn then_revolve_follows_vector(world: &mut BddWorld) {
    assert_turned_about(world, NEW_DIRECTION);
}

/// Each place turns about the line with one distance from it, and the turn starts at the profile.
fn assert_turned_about(world: &BddWorld, direction: Point3) {
    let name = made(world);
    for across in [0.25, 0.5, 1.0] {
        let place = |step: u32| {
            let part = f64::from(step) / f64::from(TURN_STEPS);
            surface_at(world, &name, [part, across]).0
        };
        let places: Vec<Point3> = (0..=TURN_STEPS).map(place).collect();
        let start = nearest_on_edge(world, PROFILE, 0, &places[..1]).distances[0];
        assert!(start < CLOSE_CM, "{start} cm from the profile");
        let first = on_line(places[0], direction);
        for at in &places {
            let found = on_line(*at, direction);
            let gap = (found[0] - first[0]).hypot(found[1] - first[1]);
            assert!(gap < CLOSE_CM, "{at:?}: {gap} cm from its circle");
        }
        let across_turn = distance(places[0], places[TURN_STEPS as usize / 2]);
        assert!(
            (across_turn - 2.0 * first[1]).abs() < CLOSE_CM,
            "{across_turn} cm"
        );
    }
}

/// The place along the line through the start of the guide, and the distance from it.
fn on_line(at: Point3, direction: Point3) -> [f64; 2] {
    let size = direction.iter().map(|part| part * part).sum::<f64>().sqrt();
    let along = (0..3).map(|i| (at[i] - GUIDE_START[i]) * direction[i] / size);
    let along: f64 = along.sum();
    let foot = std::array::from_fn(|i| GUIDE_START[i] + along * direction[i] / size);
    [along, distance(at, foot)]
}
