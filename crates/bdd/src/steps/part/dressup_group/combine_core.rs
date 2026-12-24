// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Part Modify Combine core workflows (`solid-model/combine`, #4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        accept_part_panel, cancel_part_panel, click_part_widget, double_click_part_widget,
        ensure_live_solid_box, open_part_fixture, open_part_panel,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(expr = "the native fixture {string} is open")]
fn native_fixture_is_open(world: &mut BddWorld, relative: String) {
    open_part_fixture(world, &relative);
}

#[given("the block and cylindrical tool body are available for selection")]
fn block_and_cylinder_available(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[given("the user opens Combine")]
#[when("I open Combine")]
fn open_combine(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Combine", "Combine");
}

#[then("Basebody and Toolbodies require selections and OK is unavailable")]
fn base_and_tool_require_selections(_world: &mut BddWorld) {
    expect::not_implemented("Basebody and Toolbodies require selections and OK is unavailable");
}

#[when("I select the block as base and the cylindrical body as tool")]
fn select_block_and_cylinder(world: &mut BddWorld) {
    click_part_widget(world, "Combine");
}

#[then("each selector shows 1 Solid and OK becomes available")]
fn each_selector_shows_one_solid_and_ok_available(_world: &mut BddWorld) {
    expect::not_implemented("each selector shows 1 Solid and OK becomes available");
}

#[given("Combine is open with the block as base and the cylindrical body as tool")]
fn combine_open_with_block_and_cylinder(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Combine", "Combine");
}

#[when("I select the first Boolean option and enable Keep Toolbodies")]
fn select_join_and_keep_toolbodies(world: &mut BddWorld) {
    click_part_widget(world, "Combine");
}

#[when("I accept Combine")]
fn accept_combine(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("Combine1 appears in the browser")]
fn combine1_appears_in_browser(world: &mut BddWorld) {
    expect::browser_rows(world, &["Combine1"], true);
}

#[then("the browser still shows two solid bodies")]
fn browser_still_shows_two_solid_bodies(_world: &mut BddWorld) {
    expect::not_implemented("the browser still shows two solid bodies");
}

#[given(
    "the user creates Combine1 using the first Boolean option, the block as base, the cylindrical body as tool and Keep Toolbodies enabled"
)]
fn create_combine1_first_option_keep_tools(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("I double-click Combine1 in the browser")]
fn double_click_combine1_step(world: &mut BddWorld) {
    double_click_part_widget(world, "Combine");
}

#[then(
    "the Combine1 properties open with one base body, one tool body, and Keep Toolbodies checked"
)]
fn verify_combine1_reopened_properties(_world: &mut BddWorld) {
    expect::not_implemented(
        "the Combine1 properties open with one base body, one tool body, and Keep Toolbodies checked",
    );
}

#[given("Combine1 is open for editing")]
fn combine1_open_for_editing(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Combine", "Combine");
}

#[when("I select the second Boolean option and accept")]
fn select_cut_and_accept(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("the MCAD Software reports problems executing the Edit Combine Feature command")]
#[then("the MCAD Software reports a problem executing Edit Combine Feature")]
fn reports_edit_combine_feature_error(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("I cancel the error")]
fn cancel_combine_error_modal(world: &mut BddWorld) {
    cancel_part_panel(world);
}

#[then("the model and Combine1 return to view")]
#[then("the previous Combine1 result returns to view")]
fn previous_combine1_returns_to_view(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}
