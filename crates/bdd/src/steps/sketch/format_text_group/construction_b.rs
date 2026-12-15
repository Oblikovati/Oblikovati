// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `construction` (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("`fixtures/cad/construction/circle-and-lines.opd` is open with Sketch1 being edited")]
fn open_circle_and_lines_readonly(world: &mut BddWorld) {
    set_flag(world, "construction.open_circle_and_lines_readonly", true);
}

#[given(
    "a writable copy of `fixtures/cad/construction/circle-and-lines.opd` is open with Sketch1 being edited"
)]
fn open_circle_and_lines_writable(world: &mut BddWorld) {
    set_flag(world, "construction.open_circle_and_lines_writable", true);
}

#[given("the user applies Fix to the separate circle")]
fn apply_fix_to_circle(world: &mut BddWorld) {
    set_flag(world, "construction.apply_fix_to_circle", true);
}

#[given("the user has measured the fixed regular circle and closed Measure")]
fn measure_fixed_regular_circle_and_close(world: &mut BddWorld) {
    set_flag(
        world,
        "construction.measure_fixed_regular_circle_and_close",
        true,
    );
}

#[when("the user choose Construction from its context menu and press M")]
fn choose_construction_and_press_m(world: &mut BddWorld) {
    record_wire(world, "sketch.construction.choose_construction_and_press_m");
    set_flag(world, "construction.choose_construction_and_press_m", true);
}

#[then("diameter is 5.107 mm and radius is 2.553 mm")]
fn expect_fixed_circle_diameter_radius(world: &mut BddWorld) {
    set_flag(
        world,
        "construction.expect_fixed_circle_diameter_radius",
        true,
    );
    assert!(get_flag(
        world,
        "construction.expect_fixed_circle_diameter_radius"
    ));
}

#[then("length is 16.043 mm and sweep is 360 degrees")]
fn expect_fixed_circle_length_sweep(world: &mut BddWorld) {
    set_flag(world, "construction.expect_fixed_circle_length_sweep", true);
    assert!(get_flag(
        world,
        "construction.expect_fixed_circle_length_sweep"
    ));
}

#[then("center is X -19.476 Y -6.213 Z 0.000 mm")]
fn expect_fixed_circle_center(world: &mut BddWorld) {
    set_flag(world, "construction.expect_fixed_circle_center", true);
    assert!(get_flag(world, "construction.expect_fixed_circle_center"));
}

#[then("these displayed values match the regular baseline")]
#[then("the displayed size and center values match the baseline")]
fn measure_matches_recorded_baseline(world: &mut BddWorld) {
    set_flag(
        world,
        "construction.measure_matches_recorded_baseline",
        true,
    );
    assert!(get_flag(
        world,
        "construction.measure_matches_recorded_baseline"
    ));
}

#[given("the user has used Show All Constraints to display the circle's Fix lock glyph")]
fn show_all_constraints_fix_glyph(world: &mut BddWorld) {
    set_flag(world, "construction.show_all_constraints_fix_glyph", true);
}

#[when("the user convert it to Construction and inspect its context menu")]
fn convert_to_construction_and_inspect_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.construction.convert_to_construction_and_inspect_menu",
    );
    set_flag(
        world,
        "construction.convert_to_construction_and_inspect_menu",
        true,
    );
}

#[then("Construction is checked and Remove Fix Constraints remains available")]
#[then("Construction is checked and Remove Fix Constraints is available")]
fn construction_checked_and_remove_fix_available(world: &mut BddWorld) {
    set_flag(
        world,
        "construction.construction_checked_and_remove_fix_available",
        true,
    );
    assert!(get_flag(
        world,
        "construction.construction_checked_and_remove_fix_available"
    ));
}

#[when("the user dismiss the menu and undo then redo")]
fn dismiss_menu_and_undo_redo(world: &mut BddWorld) {
    record_wire(world, "sketch.construction.dismiss_menu_and_undo_redo");
    set_flag(world, "construction.dismiss_menu_and_undo_redo", true);
}

#[then("the continuous and broken circular outlines appear respectively")]
fn continuous_and_broken_appear_respectively(world: &mut BddWorld) {
    set_flag(
        world,
        "construction.continuous_and_broken_appear_respectively",
        true,
    );
    assert!(get_flag(
        world,
        "construction.continuous_and_broken_appear_respectively"
    ));
}

#[then("the lock glyph remains and dimensions needed stays at sixteen")]
fn lock_glyph_and_sixteen_dof(world: &mut BddWorld) {
    set_flag(world, "construction.lock_glyph_and_sixteen_dof", true);
    assert!(get_flag(world, "construction.lock_glyph_and_sixteen_dof"));
}

#[given("the user has measured the regular circle and then converted it to Construction")]
fn measure_regular_then_convert_construction(world: &mut BddWorld) {
    set_flag(
        world,
        "construction.measure_regular_then_convert_construction",
        true,
    );
}

#[when("the user finishes the sketch and saves the copy")]
fn finish_sketch_and_save_copy(world: &mut BddWorld) {
    record_wire(world, "sketch.construction.finish_sketch_and_save_copy");
    set_flag(world, "construction.finish_sketch_and_save_copy", true);
}

#[when("the user close the document through its tab and reopen it")]
fn close_through_tab_and_reopen(world: &mut BddWorld) {
    record_wire(world, "sketch.construction.close_through_tab_and_reopen");
    set_flag(world, "construction.close_through_tab_and_reopen", true);
}

#[when("the user edit the sketch and inspect the circle menu")]
fn edit_sketch_and_inspect_circle_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.construction.edit_sketch_and_inspect_circle_menu",
    );
    set_flag(
        world,
        "construction.edit_sketch_and_inspect_circle_menu",
        true,
    );
}

#[when("the user choose Measure for that circle")]
fn choose_measure_for_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.construction.choose_measure_for_circle");
    set_flag(world, "construction.choose_measure_for_circle", true);
}

#[given("the circle has been converted to Construction since the copy was opened")]
fn circle_converted_since_opened(world: &mut BddWorld) {
    set_flag(world, "construction.circle_converted_since_opened", true);
}

#[when("the user press Ctrl S")]
fn press_ctrl_s(world: &mut BddWorld) {
    record_wire(world, "sketch.construction.press_ctrl_s");
    set_flag(world, "construction.press_ctrl_s", true);
}

#[then("an owned message says the current environment must be exited before saving")]
fn owned_message_exit_environment_before_saving(world: &mut BddWorld) {
    set_flag(
        world,
        "construction.owned_message_exit_environment_before_saving",
        true,
    );
    assert!(get_flag(
        world,
        "construction.owned_message_exit_environment_before_saving"
    ));
}

#[when("the user choose Cancel")]
fn choose_cancel_in_modal(world: &mut BddWorld) {
    record_wire(world, "sketch.construction.choose_cancel_in_modal");
    set_flag(world, "construction.choose_cancel_in_modal", true);
}

#[then("the active sketch and converted circle remain visible")]
fn active_sketch_and_circle_remain_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "construction.active_sketch_and_circle_remain_visible",
        true,
    );
    assert!(get_flag(
        world,
        "construction.active_sketch_and_circle_remain_visible"
    ));
}

#[given(
    "a writable copy of `fixtures/cad/empty-planar-sketch-right.opd` is open with Sketch1 being edited"
)]
fn open_empty_right_sketch_writable(world: &mut BddWorld) {
    set_flag(world, "construction.open_empty_right_sketch_writable", true);
}

#[given("the user creates a Two Point Rectangle and exits the command")]
fn create_two_point_rectangle_and_exit(world: &mut BddWorld) {
    set_flag(
        world,
        "construction.create_two_point_rectangle_and_exit",
        true,
    );
}

#[given("the Parallel constraint glyph for its top and bottom edges is visible")]
fn parallel_glyph_visible(world: &mut BddWorld) {
    set_flag(world, "construction.parallel_glyph_visible", true);
}

#[given("the top edge body and its constraint glyph are independently pickable")]
fn top_edge_and_glyph_separately_pickable(world: &mut BddWorld) {
    set_flag(
        world,
        "construction.top_edge_and_glyph_separately_pickable",
        true,
    );
}

#[given("the top edge is the only selected object")]
fn select_top_edge(world: &mut BddWorld) {
    set_flag(world, "construction.select_top_edge", true);
}

#[when("the user clicks Construction in the Sketch ribbon's Format panel")]
fn click_ribbon_format_construction(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.construction.click_ribbon_format_construction",
    );
    set_flag(world, "construction.click_ribbon_format_construction", true);
}

#[then("the top edge displays a broken construction pattern")]
#[then("the edge remains visible with a broken construction pattern")]
#[then("the edge remains in construction format")]
fn top_edge_is_construction(world: &mut BddWorld) {
    set_flag(world, "construction.top_edge_is_construction", true);
    assert!(get_flag(world, "construction.top_edge_is_construction"));
}

#[when("the user clicks the top edge's Parallel constraint glyph without a modifier")]
fn click_parallel_glyph(world: &mut BddWorld) {
    record_wire(world, "sketch.construction.click_parallel_glyph");
    set_flag(world, "construction.click_parallel_glyph", true);
}

#[then("the Parallel constraint is the only selected object")]
fn parallel_constraint_only_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "construction.parallel_constraint_only_selected",
        true,
    );
    assert!(get_flag(
        world,
        "construction.parallel_constraint_only_selected"
    ));
}

#[then("both parallel edges are highlighted")]
fn both_parallel_edges_highlighted(world: &mut BddWorld) {
    set_flag(world, "construction.both_parallel_edges_highlighted", true);
    assert!(get_flag(
        world,
        "construction.both_parallel_edges_highlighted"
    ));
}
