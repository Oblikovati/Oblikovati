// SPDX-License-Identifier: GPL-2.0-only
//! Steps that make and edit a Combine of a block and one cylinder (`solid-model/combine`, #4305,
//! #4432).

use crate::{
    steps::{
        expect,
        part::{panel, patterns_work_group::ops::body_volume_cm3, shared::open_part_fixture},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

/// Put the block and the first `tools` cylinders in the two selection fields.
pub(super) fn select_block_and_tools(world: &mut BddWorld, tools: usize) {
    let (block, cylinders) = panel::block_and_cylinders(world);
    panel::pick_bodies(world, "Base", &[block]);
    panel::pick_bodies(world, "Toolbody", &cylinders[..tools]);
}

pub(super) fn open_combine_with(world: &mut BddWorld, tools: usize) {
    panel::open(world, "Part.Combine", "Combine");
    select_block_and_tools(world, tools);
}

pub(super) fn accept_healthy(world: &mut BddWorld) {
    panel::accept(world, "Combine");
    panel::healthy(world, "Combine1");
    world.part.last_volume_cm3 = Some(body_volume_cm3(world, 0));
}

#[given(expr = "the native fixture {string} is open")]
fn native_fixture_is_open(world: &mut BddWorld, relative: String) {
    open_part_fixture(world, &relative);
}

#[given("the block and cylindrical tool body are available for selection")]
fn block_and_cylinder_available(world: &mut BddWorld) {
    let (_, cylinders) = panel::block_and_cylinders(world);
    assert_eq!(cylinders.len(), 1, "cylindrical bodies");
}

#[given("the user opens Combine")]
#[when("I open Combine")]
fn open_combine(world: &mut BddWorld) {
    panel::open(world, "Part.Combine", "Combine");
}

#[then("Basebody and Toolbodies require selections and OK is unavailable")]
fn base_and_tool_require_selections(world: &mut BddWorld) {
    expect::field_value(world, "Base", "0/1");
    expect::field_value(world, "Toolbody", "0 (min 1)");
    expect::widget_enabled(world, &["OK"], false);
}

#[when("I select the block as base and the cylindrical body as tool")]
fn select_block_and_cylinder(world: &mut BddWorld) {
    select_block_and_tools(world, 1);
}

#[then("each selector shows 1 Solid and OK becomes available")]
fn each_selector_shows_one_solid_and_ok_available(world: &mut BddWorld) {
    expect::field_value(world, "Base", "1/1");
    expect::field_value(world, "Toolbody", "1 (min 1)");
    expect::widget_enabled(world, &["OK"], true);
}

#[given("Combine is open with the block as base and the cylindrical body as tool")]
fn combine_open_with_block_and_cylinder(world: &mut BddWorld) {
    open_combine_with(world, 1);
}

#[when("I select the first Boolean option and enable Keep Toolbodies")]
fn select_join_and_keep_toolbodies(world: &mut BddWorld) {
    panel::press(world, "Join", "radio button");
    panel::press(world, "Keep Toolbody", "check box");
    expect::widget_checked(world, &["Join", "Keep Toolbody"], true);
}

#[when("I accept Combine")]
fn accept_combine(world: &mut BddWorld) {
    accept_healthy(world);
}

#[then("Combine1 appears in the browser")]
fn combine1_appears_in_browser(world: &mut BddWorld) {
    expect::browser_rows(world, &["Combine1"], true);
}

#[then("the browser still shows two solid bodies")]
fn browser_still_shows_two_solid_bodies(world: &mut BddWorld) {
    expect::solid_count(world, 2);
}

#[given(
    "the user creates Combine1 using the first Boolean option, the block as base, the cylindrical body as tool and Keep Toolbodies enabled"
)]
fn create_combine1_first_option_keep_tools(world: &mut BddWorld) {
    open_combine_with(world, 1);
    select_join_and_keep_toolbodies(world);
    accept_healthy(world);
}

#[when("I double-click Combine1 in the browser")]
#[given("Combine1 is open for editing")]
fn combine1_open_for_editing(world: &mut BddWorld) {
    panel::reopen(world, "Combine1", "Combine");
}

#[then(
    "the Combine1 properties open with one base body, one tool body, and Keep Toolbodies checked"
)]
fn verify_combine1_reopened_properties(world: &mut BddWorld) {
    each_selector_shows_one_solid_and_ok_available(world);
    expect::widget_checked(world, &["Join", "Keep Toolbody"], true);
}

#[when("I select the second Boolean option and accept")]
fn select_cut_and_accept(world: &mut BddWorld) {
    panel::press(world, "Cut", "radio button");
    panel::press(world, "OK", "button");
}

#[then("the MCAD Software reports problems executing the Edit Combine Feature command")]
#[then("the MCAD Software reports a problem executing Edit Combine Feature")]
fn reports_edit_combine_feature_error(world: &mut BddWorld) {
    panel::refused(world, "Combine");
}

#[when("I cancel the error")]
fn cancel_combine_error(world: &mut BddWorld) {
    panel::cancel(world, "Combine");
}

#[then("the model and Combine1 return to view")]
#[then("the previous Combine1 result returns to view")]
fn previous_combine1_returns_to_view(world: &mut BddWorld) {
    panel::healthy(world, "Combine1");
    panel::volume_near(world, world.part.last_volume_cm3.expect("accepted volume"));
    expect::solid_visible(world);
}
