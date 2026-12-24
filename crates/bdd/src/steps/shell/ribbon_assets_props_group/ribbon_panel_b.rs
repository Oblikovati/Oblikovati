// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_panel_b` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{then, when};

#[then("the Modify additional command area remains visible with keyboard tips displayed")]
fn expansion_with_key_tips(_world: &mut BddWorld) {
    expect::not_implemented(
        "the Modify additional command area remains visible with keyboard tips displayed",
    );
}

#[then("the keyboard tips and Modify additional command area close")]
fn expansion_and_key_tips_closed(_world: &mut BddWorld) {
    expect::not_implemented("the keyboard tips and Modify additional command area close");
}

#[then("the clicked face is visibly selected")]
fn selected_face_is_visible(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[when("the user opens the Work Features expansion")]
fn open_work_features(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[when("the user presses Alt, then M, then Y")]
fn open_modify_by_keys(world: &mut BddWorld) {
    tap_live_key(world, "Alt");
}

#[then("the additional command area closes and keyboard tips disappear")]
fn expansion_and_tips_close(_world: &mut BddWorld) {
    expect::not_implemented("the additional command area closes and keyboard tips disappear");
}

#[when(regex = r#"^the user enters "([^"]*)"$"#)]
fn enter_quoted_input(world: &mut BddWorld, text: String) {
    type_live_text(world, &text);
}

#[then("the Modify additional command area opens with key tips for its commands")]
fn modify_tips_visible(_world: &mut BddWorld) {
    expect::not_implemented(
        "the Modify additional command area opens with key tips for its commands",
    );
}
