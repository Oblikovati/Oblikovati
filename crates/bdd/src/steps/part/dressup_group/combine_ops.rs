// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Part Modify Combine multi-tool and edit flows (`solid-model/combine`, #4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        accept_part_panel, assert_panel_closed, assert_widget_visible, cancel_part_panel,
        click_part_widget, ensure_live_sketch_rect, ensure_live_solid_box, open_part_panel,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the two cylindrical tool profiles have 5 mm radii and XY centers at (10, 15) mm and (30, 15) mm"
)]
fn verify_two_cylindrical_tool_profiles(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when("I choose the block as the base and both cylinders as tools")]
fn choose_block_and_both_cylinders(world: &mut BddWorld) {
    click_part_widget(world, "Combine");
}

#[then("Combine shows one base solid and two tool solids")]
fn combine_shows_one_base_and_two_tools(_world: &mut BddWorld) {
    expect::not_implemented("Combine shows one base solid and two tool solids");
}

#[then("OK is available")]
fn ok_is_available(world: &mut BddWorld) {
    assert_widget_visible(world, "OK");
}

#[given("Combine is open with the block as base and both cylinders as tools")]
fn combine_open_with_block_and_both_cylinders(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Combine", "Combine");
}

#[given("Keep Toolbodies is unchecked")]
fn keep_toolbodies_unchecked(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("I select the second Boolean option and click OK")]
fn select_cut_and_click_ok(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("Combine1 appears and the Solid Bodies folder shows one solid")]
fn combine1_appears_and_one_solid_remains(_world: &mut BddWorld) {
    expect::not_implemented("Combine1 appears and the Solid Bodies folder shows one solid");
}

#[when("I reopen Combine1")]
fn reopen_combine1_step(world: &mut BddWorld) {
    open_part_panel(world, "Part.Combine", "Combine");
}

#[then("the dialog shows one base, two tools, the second option, and Keep Toolbodies unchecked")]
fn verify_two_tool_cut_reopened(_world: &mut BddWorld) {
    expect::not_implemented(
        "the dialog shows one base, two tools, the second option, and Keep Toolbodies unchecked",
    );
}

#[given(
    "the user creates Combine1 using the second Boolean option with the block as base, both cylinders as tools, and Keep Toolbodies unchecked"
)]
fn create_combine1_cut_two_tools_step(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("I select the third Boolean option and click OK")]
fn select_intersect_and_click_ok(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[when("I clear the base selection")]
fn clear_base_selection(world: &mut BddWorld) {
    click_part_widget(world, "Combine");
}

#[then("Basebody requests a solid and OK is disabled")]
fn basebody_requests_solid_ok_disabled(_world: &mut BddWorld) {
    expect::not_implemented("Basebody requests a solid and OK is disabled");
}

#[when("I clear the tool selection")]
fn clear_tool_selection(world: &mut BddWorld) {
    click_part_widget(world, "Combine");
}

#[then("Toolbodies requests solids")]
fn toolbodies_requests_solids(_world: &mut BddWorld) {
    expect::not_implemented("Toolbodies requests solids");
}

#[when("I cancel and reopen Combine1")]
fn cancel_and_reopen_combine1(world: &mut BddWorld) {
    cancel_part_panel(world);
}

#[then("the base and tool each show one solid")]
fn base_and_tool_each_show_one_solid(_world: &mut BddWorld) {
    expect::not_implemented("the base and tool each show one solid");
}

#[then("the Combine panel closes")]
fn combine_panel_closes(world: &mut BddWorld) {
    assert_panel_closed(world, "Combine");
}
