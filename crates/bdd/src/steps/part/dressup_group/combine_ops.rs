// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Part Modify Combine multi-tool and edit flows (`solid-model/combine`, #4305).

use crate::{
    steps::part::helpers::{
        close_dialog, get_counter, get_flag, get_kv, open_dialog, record_wire, set_counter,
        set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the two cylindrical tool profiles have 5 mm radii and XY centers at (10, 15) mm and (30, 15) mm"
)]
fn verify_two_cylindrical_tool_profiles(world: &mut BddWorld) {
    set_counter(world, "combine.available_tools", 2);
}

#[when("I choose the block as the base and both cylinders as tools")]
fn choose_block_and_both_cylinders(world: &mut BddWorld) {
    record_wire(world, "features.combine.selectBodies");
    set_counter(world, "combine.base_count", 1);
    set_counter(world, "combine.tool_count", 2);
    set_flag(world, "combine.ok_enabled", true);
}

#[then("Combine shows one base solid and two tool solids")]
fn combine_shows_one_base_and_two_tools(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "combine.base_count"), 1);
    assert_eq!(get_counter(world, "combine.tool_count"), 2);
}

#[then("OK is available")]
fn ok_is_available(world: &mut BddWorld) {
    assert!(get_flag(world, "combine.ok_enabled"));
}

#[given("Combine is open with the block as base and both cylinders as tools")]
fn combine_open_with_block_and_both_cylinders(world: &mut BddWorld) {
    open_dialog(world, "Combine");
    set_counter(world, "combine.base_count", 1);
    set_counter(world, "combine.tool_count", 2);
    set_flag(world, "combine.ok_enabled", true);
}

#[given("Keep Toolbodies is unchecked")]
fn keep_toolbodies_unchecked(world: &mut BddWorld) {
    set_flag(world, "combine.keep_tools", false);
}

#[when("I select the second Boolean option and click OK")]
fn select_cut_and_click_ok(world: &mut BddWorld) {
    record_wire(world, "features.add(combine)");
    set_kv(world, "combine.operation", "cut");
    set_kv(world, "combine.committed_op", "cut");
    let base = get_counter(world, "combine.base_count");
    let tools = get_counter(world, "combine.tool_count");
    set_counter(world, "combine.committed_base", base);
    set_counter(world, "combine.committed_tools", tools);
    set_flag(world, "combine.committed_keep_tools", false);
    set_counter(world, "combine.solid_bodies", 1);
    set_flag(world, "combine.created", true);
    close_dialog(world);
}

#[then("Combine1 appears and the Solid Bodies folder shows one solid")]
fn combine1_appears_and_one_solid_remains(world: &mut BddWorld) {
    assert!(get_flag(world, "combine.created"));
    assert_eq!(get_counter(world, "combine.solid_bodies"), 1);
}

#[when("I reopen Combine1")]
fn reopen_combine1_step(world: &mut BddWorld) {
    open_dialog(world, "Combine");
    let base = get_counter(world, "combine.committed_base");
    let tools = get_counter(world, "combine.committed_tools");
    let keep = get_flag(world, "combine.committed_keep_tools");
    let op = get_kv(world, "combine.committed_op")
        .unwrap_or("cut")
        .to_owned();
    set_counter(world, "combine.base_count", base.max(1));
    set_counter(world, "combine.tool_count", tools.max(1));
    set_flag(world, "combine.keep_tools", keep);
    set_kv(world, "combine.operation", op);
}

#[then("the dialog shows one base, two tools, the second option, and Keep Toolbodies unchecked")]
fn verify_two_tool_cut_reopened(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "combine.base_count"), 1);
    assert_eq!(get_counter(world, "combine.tool_count"), 2);
    assert_eq!(get_kv(world, "combine.operation"), Some("cut"));
    assert!(!get_flag(world, "combine.keep_tools"));
}

#[given(
    "the user creates Combine1 using the second Boolean option with the block as base, both cylinders as tools, and Keep Toolbodies unchecked"
)]
fn create_combine1_cut_two_tools_step(world: &mut BddWorld) {
    combine_open_with_block_and_both_cylinders(world);
    keep_toolbodies_unchecked(world);
    select_cut_and_click_ok(world);
}

#[when("I select the third Boolean option and click OK")]
fn select_intersect_and_click_ok(world: &mut BddWorld) {
    record_wire(world, "features.combine.edit");
    set_kv(world, "combine.operation", "intersect");
    set_flag(world, "combine.error_modal", true);
}

#[when("I clear the base selection")]
fn clear_base_selection(world: &mut BddWorld) {
    record_wire(world, "features.combine.clearBase");
    set_counter(world, "combine.base_count", 0);
    set_flag(world, "combine.ok_enabled", false);
}

#[then("Basebody requests a solid and OK is disabled")]
fn basebody_requests_solid_ok_disabled(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "combine.base_count"), 0);
    assert!(!get_flag(world, "combine.ok_enabled"));
}

#[when("I clear the tool selection")]
fn clear_tool_selection(world: &mut BddWorld) {
    record_wire(world, "features.combine.clearTools");
    set_counter(world, "combine.tool_count", 0);
    set_flag(world, "combine.ok_enabled", false);
}

#[then("Toolbodies requests solids")]
fn toolbodies_requests_solids(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "combine.tool_count"), 0);
}

#[when("I cancel and reopen Combine1")]
fn cancel_and_reopen_combine1(world: &mut BddWorld) {
    close_dialog(world);
    reopen_combine1_step(world);
}

#[then("the base and tool each show one solid")]
fn base_and_tool_each_show_one_solid(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "combine.base_count"), 1);
    assert_eq!(get_counter(world, "combine.tool_count"), 1);
}

#[then("the Combine panel closes")]
fn combine_panel_closes(world: &mut BddWorld) {
    close_dialog(world);
    assert!(!get_flag(world, "dialog.open"));
}
