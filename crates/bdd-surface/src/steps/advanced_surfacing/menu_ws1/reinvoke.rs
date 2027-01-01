// SPDX-License-Identifier: GPL-2.0-only
//! Steps of Reinvoke Last. The user starts the command again, and the steps read its panel and its
//! result (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            audit::collections::{add_flat_patch, body_box},
            domain_checks::assert_active_tool_running,
            nav_pick::view_pick::{assert_reported, pick_with},
            shared::{click_ui_widget, list_model_features, send_key, start_named_tool},
            tool_picks::{accept, begin, made},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const SURFACES: [&str; 2] = ["FirstPicked", "SecondPicked"];
const COMMAND: &str = "Reinvoke Last";

/// Two level surfaces beside each other: the size of the second one shows which one has a copy.
fn add_surfaces(world: &mut BddWorld) {
    add_flat_patch(world, SURFACES[0], [0.0, 10.0], [0.0, 10.0]);
    add_flat_patch(world, SURFACES[1], [15.0, 22.0], [0.0, 4.0]);
}

/// Duplicate Object makes a copy of the first surface, and then the second surface is picked.
#[given("the last command was Duplicate Object")]
fn given_last_command_was_duplicate(world: &mut BddWorld) {
    add_surfaces(world);
    click_ui_widget(world, SURFACES[0]);
    begin(world, "Duplicate Object");
    accept(world);
    let copy = made(world);
    assert_eq!(size(world, &copy), size(world, SURFACES[0]));
    click_ui_widget(world, SURFACES[1]);
}

/// The Pick tool and its picks come after Round, which the user left without a result.
#[given("I ran Round and then picked objects with the Pick tool")]
fn given_round_and_then_picks(world: &mut BddWorld) {
    add_surfaces(world);
    begin(world, "Round");
    send_key(world, "Escape");
    expect::dialog_open(world, false);
    pick_with(world, "Pick Object", SURFACES[0]);
    assert_reported(world, &SURFACES[..1]);
}

#[when("I reinvoke last")]
fn when_reinvoke_last(world: &mut BddWorld) {
    start_named_tool(world, COMMAND);
    expect::dialog_open(world, true);
}

#[then("Duplicate Object runs again on the current selection")]
fn then_second_surface_has_a_copy(world: &mut BddWorld) {
    let before = list_model_features(world).len();
    accept(world);
    let features = list_model_features(world);
    assert_eq!(features.len(), before + 1, "one new copy in {features:?}");
    let copy = &features.last().expect("the copy").name;
    assert_eq!(size(world, copy), size(world, SURFACES[1]));
}

/// The size in mm along X and Y.
fn size(world: &BddWorld, name: &str) -> [i64; 2] {
    let [low, high] = body_box(world, name);
    [0, 1].map(|axis: usize| ((high[axis] - low[axis]) * 10.0).round() as i64)
}

/// The command of Round has the name of its result, a fillet.
#[then("Round starts again")]
fn then_round_starts_again(world: &mut BddWorld) {
    assert_active_tool_running(world, Some("Surface.Fillet"));
}
