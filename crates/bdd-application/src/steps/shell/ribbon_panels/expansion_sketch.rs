// SPDX-License-Identifier: GPL-2.0-only
//! The additional commands of the Sketch tab, in a sketch and outside of it.

use super::{
    checks::check,
    claims::{Claim, Display},
    setup::establish_claims,
};
use crate::{
    steps::{
        expect,
        shell::{
            live_controls::{click, control},
            shared as ops,
            tabs_docking_frame_group::assert_sketch_environment,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the full Sketch ribbon is visible outside sketch edit")]
#[given("the full Sketch ribbon is selected outside sketch edit")]
fn sketch_tab_without_sketch(world: &mut BddWorld) {
    let claims = vec![Claim::Tab("Sketch", true), Claim::Display(Display::Full)];
    // Only the full Sketch tab has the button that finishes a sketch.
    establish_claims(world, claims.clone());
    if control(world, "button", "Finish Sketch").is_ok_and(|it| it.enabled) {
        finish_sketch(world);
        establish_claims(world, claims);
    }
    check(world, &[Claim::Sketch(false)]);
}

#[when("the user opens the existing sketch for editing")]
#[when("the user enters sketch edit from the model browser")]
fn open_sketch(world: &mut BddWorld) {
    ops::double_click_control(world, "Sketch1");
    assert_sketch_environment(world);
}

#[when("the user finishes the sketch without editing it")]
#[when("the user selects Finish without changing sketch geometry")]
fn finish_sketch(world: &mut BddWorld) {
    click(world, "button", "Finish Sketch");
    check(world, &[Claim::Sketch(false)]);
}

#[when("the user selects the Sketch tab")]
fn show_sketch_tab(world: &mut BddWorld) {
    click(world, "tab", "Sketch");
}

#[given("the Sketch ribbon's Layout panel is hidden")]
fn layout_is_hidden(world: &mut BddWorld) {
    let claims = vec![Claim::Tab("Sketch", true), Claim::Panel("Layout", false)];
    establish_claims(world, claims);
}

/// A narrow window shows the panel as one button, which opens its commands.
#[then("Make Part and Make Components are unavailable")]
#[then("Make Part and Make Components are disabled")]
fn layout_has_no_function(world: &mut BddWorld) {
    if control(world, "button", "Make Part").is_err() {
        click(world, "button", "Layout panel");
    }
    expect::widget_enabled(world, &["Make Part", "Make Components"], false);
}

#[then(
    "the Edit Coordinate System help tooltip appears while the pointer remains over that command"
)]
fn coordinate_help(world: &mut BddWorld) {
    expect::text_shown(world, &["Change the sketch origin and coordinate axes."]);
}
