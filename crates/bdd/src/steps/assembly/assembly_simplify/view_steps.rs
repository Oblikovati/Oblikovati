// SPDX-License-Identifier: GPL-2.0-only
//! The view and the status bar during Simplify (#4433).

use crate::{
    steps::{
        assembly::{
            component_copy_view::{click_place, solid_is_shown},
            helpers::list_occurrences,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

/// A place on the top face of the two components of the fixture, in cm.
const TOP_FACE: [f64; 3] = [0.6, 0.6, 0.8];

#[when("the user picks the overlapping component in the viewport")]
#[when("the user picks the same viewport location again")]
fn pick_overlapping_component_in_viewport(world: &mut BddWorld) {
    click_place(world, TOP_FACE);
}

#[given("the assembly geometry is visible in the viewport")]
#[then("the assembly geometry is visible in the viewport")]
#[then("the assembly geometry remains visible in the viewport")]
#[then("the assembly geometry is displayed in the viewport")]
#[then("the assembly geometry is displayed in the viewport again")]
#[then("the original assembly geometry is visible in the viewport")]
fn assembly_geometry_visible(world: &mut BddWorld) {
    solid_is_shown(world, TOP_FACE, true);
}

/// The components stay visible in the assembly: only the open command hides them.
#[then("the assembly geometry is no longer displayed in the viewport")]
#[then("the assembly geometry is not displayed in the viewport")]
fn assembly_geometry_not_displayed(world: &mut BddWorld) {
    solid_is_shown(world, TOP_FACE, false);
    let hidden = list_occurrences(world).into_iter().find(|it| !it.visible);
    assert!(hidden.is_none(), "{hidden:?}: expected a visible component");
}

#[then("the status bar shows \"Select parts to exclude\"")]
fn status_bar_select_parts(world: &mut BddWorld) {
    expect::status(world, &["Select parts to exclude"]);
}

#[then("the status bar shows \"Ready\"")]
fn status_bar_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[then("the status bar shows \"Select parts to exclude. 2 parts excluded. 0 included.\"")]
fn status_bar_two_excluded(world: &mut BddWorld) {
    let wanted = "Select parts to exclude. 2 parts excluded. 0 included.";
    expect::status(world, &[wanted]);
}
