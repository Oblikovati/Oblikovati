// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `appearance_01` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "`fixtures/cad/workspace-layout-native.opd` is open and active with the full 3D Model ribbon selected in the MCAD Software"
)]
fn saved_part_with_model_ribbon(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/workspace-layout-native.opd");
}

#[when(
    "the user cycles the ribbon through panel buttons, panel titles, and tabs only back to the full ribbon"
)]
fn cycle_to_full(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("its command icons remain visible without their text labels")]
fn expanded_icons_without_labels(_world: &mut BddWorld) {
    expect::not_implemented("its command icons remain visible without their text labels");
}

#[then("the expanded area becomes narrower")]
fn expanded_area_narrows(_world: &mut BddWorld) {
    expect::not_implemented("the expanded area becomes narrower");
}

#[then("the Modify panel title remains visible")]
fn modify_title_visible(_world: &mut BddWorld) {
    expect::not_implemented("the Modify panel title remains visible");
}

#[then("its command labels are visible again")]
fn expanded_labels_restored(_world: &mut BddWorld) {
    expect::not_implemented("its command labels are visible again");
}

#[then("the expanded area returns to its wider layout")]
fn expanded_area_restored(_world: &mut BddWorld) {
    expect::not_implemented("the expanded area returns to its wider layout");
}

#[then("the normal mixed-size command layout is restored")]
fn sketch_normal_restored(_world: &mut BddWorld) {
    expect::not_implemented("the normal mixed-size command layout is restored");
}
