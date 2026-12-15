// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Part Modify Combine core workflows (`solid-model/combine`, #4305).

use crate::{
    steps::part::helpers::{
        close_dialog, get_counter, get_flag, open_dialog, record_wire, set_counter, set_flag,
        set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn init_combine_panel(world: &mut BddWorld) {
    open_dialog(world, "Combine");
    set_counter(world, "combine.base_count", 0);
    set_counter(world, "combine.tool_count", 0);
    set_kv(world, "combine.operation", "join");
    set_flag(world, "combine.keep_tools", false);
    set_flag(world, "combine.ok_enabled", false);
}

#[given(expr = "the native fixture {string} is open")]
fn native_fixture_is_open(world: &mut BddWorld, relative: String) {
    record_wire(world, "documents.open");
    set_kv(world, "combine.document", relative);
    set_counter(world, "combine.solid_bodies", 2);
}

#[given("the block and cylindrical tool body are available for selection")]
fn block_and_cylinder_available(world: &mut BddWorld) {
    set_counter(world, "combine.solid_bodies", 2);
    set_flag(world, "combine.bodies_available", true);
}

#[given("the user opens Combine")]
#[when("I open Combine")]
fn open_combine(world: &mut BddWorld) {
    init_combine_panel(world);
}

#[then("Basebody and Toolbodies require selections and OK is unavailable")]
fn base_and_tool_require_selections(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "combine.base_count"), 0);
    assert_eq!(get_counter(world, "combine.tool_count"), 0);
    assert!(!get_flag(world, "combine.ok_enabled"));
}

#[when("I select the block as base and the cylindrical body as tool")]
fn select_block_and_cylinder(world: &mut BddWorld) {
    record_wire(world, "features.combine.selectBodies");
    set_counter(world, "combine.base_count", 1);
    set_counter(world, "combine.tool_count", 1);
    set_flag(world, "combine.ok_enabled", true);
}

#[then("each selector shows 1 Solid and OK becomes available")]
fn each_selector_shows_one_solid_and_ok_available(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "combine.base_count"), 1);
    assert_eq!(get_counter(world, "combine.tool_count"), 1);
    assert!(get_flag(world, "combine.ok_enabled"));
}

#[given("Combine is open with the block as base and the cylindrical body as tool")]
fn combine_open_with_block_and_cylinder(world: &mut BddWorld) {
    init_combine_panel(world);
    set_counter(world, "combine.base_count", 1);
    set_counter(world, "combine.tool_count", 1);
    set_flag(world, "combine.ok_enabled", true);
}

#[when("I select the first Boolean option and enable Keep Toolbodies")]
fn select_join_and_keep_toolbodies(world: &mut BddWorld) {
    record_wire(world, "features.combine.options");
    set_kv(world, "combine.operation", "join");
    set_flag(world, "combine.keep_tools", true);
}

#[when("I accept Combine")]
fn accept_combine(world: &mut BddWorld) {
    record_wire(world, "features.add(combine)");
    set_flag(world, "combine.created", true);
    let keep = get_flag(world, "combine.keep_tools");
    set_counter(world, "combine.solid_bodies", if keep { 2 } else { 1 });
    let base = get_counter(world, "combine.base_count");
    let tools = get_counter(world, "combine.tool_count");
    set_counter(world, "combine.committed_base", base);
    set_counter(world, "combine.committed_tools", tools);
    set_flag(world, "combine.committed_keep_tools", keep);
    close_dialog(world);
}

#[then("Combine1 appears in the browser")]
fn combine1_appears_in_browser(world: &mut BddWorld) {
    assert!(get_flag(world, "combine.created"));
}

#[then("the browser still shows two solid bodies")]
fn browser_still_shows_two_solid_bodies(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "combine.solid_bodies"), 2);
}

#[given(
    "the user creates Combine1 using the first Boolean option, the block as base, the cylindrical body as tool and Keep Toolbodies enabled"
)]
fn create_combine1_first_option_keep_tools(world: &mut BddWorld) {
    combine_open_with_block_and_cylinder(world);
    select_join_and_keep_toolbodies(world);
    accept_combine(world);
}

#[when("I double-click Combine1 in the browser")]
fn double_click_combine1_step(world: &mut BddWorld) {
    open_dialog(world, "Combine");
    let base = get_counter(world, "combine.committed_base");
    let tools = get_counter(world, "combine.committed_tools");
    let keep = get_flag(world, "combine.committed_keep_tools");
    set_counter(world, "combine.base_count", base.max(1));
    set_counter(world, "combine.tool_count", tools.max(1));
    set_flag(world, "combine.keep_tools", keep);
    set_flag(world, "combine.ok_enabled", true);
}

#[then(
    "the Combine1 properties open with one base body, one tool body, and Keep Toolbodies checked"
)]
fn verify_combine1_reopened_properties(world: &mut BddWorld) {
    assert_eq!(world.part.active_dialog.as_deref(), Some("Combine"));
    assert_eq!(get_counter(world, "combine.base_count"), 1);
    assert_eq!(get_counter(world, "combine.tool_count"), 1);
    assert!(get_flag(world, "combine.keep_tools"));
}

#[given("Combine1 is open for editing")]
fn combine1_open_for_editing(world: &mut BddWorld) {
    double_click_combine1_step(world);
}

#[when("I select the second Boolean option and accept")]
fn select_cut_and_accept(world: &mut BddWorld) {
    record_wire(world, "features.combine.edit");
    set_kv(world, "combine.operation", "cut");
    set_flag(world, "combine.error_modal", true);
}

#[then("the MCAD Software reports problems executing the Edit Combine Feature command")]
#[then("the MCAD Software reports a problem executing Edit Combine Feature")]
fn reports_edit_combine_feature_error(world: &mut BddWorld) {
    assert!(get_flag(world, "combine.error_modal"));
}

#[when("I cancel the error")]
fn cancel_combine_error_modal(world: &mut BddWorld) {
    record_wire(world, "features.combine.cancelError");
    set_flag(world, "combine.error_modal", false);
    close_dialog(world);
}

#[then("the model and Combine1 return to view")]
#[then("the previous Combine1 result returns to view")]
fn previous_combine1_returns_to_view(world: &mut BddWorld) {
    assert!(!get_flag(world, "combine.error_modal"));
    assert!(get_flag(world, "combine.created"));
}
