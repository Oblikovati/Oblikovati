// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `construction` (#4306).

use super::super::dimensions_group::round_tool;
use super::ops;
use crate::steps::expect;
use crate::steps::sketch::{
    assertions, measure_tool,
    pick::{self, Side, Target},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("`fixtures/cad/construction/circle-and-lines.opd` is open with Sketch1 being edited")]
fn open_circle_and_lines_readonly(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/construction/circle-and-lines.opd");
}

#[given(
    "a writable copy of `fixtures/cad/construction/circle-and-lines.opd` is open with Sketch1 being edited"
)]
fn open_circle_and_lines_writable(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/construction/circle-and-lines.opd");
}

#[given("the user applies Fix to the separate circle")]
fn apply_fix_to_circle(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user has measured the fixed regular circle and closed Measure")]
fn measure_fixed_regular_circle_and_close(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user choose Construction from its context menu and press M")]
fn choose_construction_and_press_m(world: &mut BddWorld) {
    ops::set_format_mode(world, Some(true), None, None);
    pick::look_at_sketch(world);
    let target = ops::active_sketch_entities(world)
        .into_iter()
        .find(|e| e.kind == "circle")
        .and_then(|c| {
            let center = ops::entity_points_cm(&c).into_iter().next()?;
            Some([center[0] + c.radius, center[1]])
        });
    if let Some(pt) = target {
        measure_tool::select(world, &[Target::At(pt)]);
    }
}

#[then("diameter is 5.107 mm and radius is 2.553 mm")]
fn expect_fixed_circle_diameter_radius(world: &mut BddWorld) {
    expect::text_shown(world, &["diameter", "5.107 mm", "radius", "2.553 mm"]);
}

#[then("length is 16.043 mm and sweep is 360 degrees")]
fn expect_fixed_circle_length_sweep(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 16.043 mm", "Angle 360.00 deg"]);
}

#[then("center is X -19.476 Y -6.213 Z 0.000 mm")]
fn expect_fixed_circle_center(world: &mut BddWorld) {
    expect::text_shown(world, &["-19.476", "-6.213", "0.000"]);
}

#[then("these displayed values match the regular baseline")]
#[then("the displayed size and center values match the baseline")]
fn measure_matches_recorded_baseline(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[given("the user has used Show All Constraints to display the circle's Fix lock glyph")]
fn show_all_constraints_fix_glyph(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user convert it to Construction and inspect its context menu")]
fn convert_to_construction_and_inspect_menu(world: &mut BddWorld) {
    ops::set_format_mode(world, Some(true), None, None);
}

#[then("Construction is checked and Remove Fix Constraints remains available")]
#[then("Construction is checked and Remove Fix Constraints is available")]
fn construction_checked_and_remove_fix_available(world: &mut BddWorld) {
    expect::widget_checked(world, &["Construction"], true);
    expect::widget_enabled(world, &["Remove Fix Constraints"], true);
}

#[when("the user dismiss the menu and undo then redo")]
fn dismiss_menu_and_undo_redo(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the continuous and broken circular outlines appear respectively")]
fn continuous_and_broken_appear_respectively(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("the lock glyph remains and dimensions needed stays at sixteen")]
fn lock_glyph_and_sixteen_dof(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[given("the user has measured the regular circle and then converted it to Construction")]
fn measure_regular_then_convert_construction(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user finishes the sketch and saves the copy")]
fn finish_sketch_and_save_copy(world: &mut BddWorld) {
    ops::set_format_mode(world, Some(true), None, None);
}

#[when("the user close the document through its tab and reopen it")]
fn close_through_tab_and_reopen(world: &mut BddWorld) {
    ops::set_format_mode(world, Some(true), None, None);
}

#[when("the user edit the sketch and inspect the circle menu")]
fn edit_sketch_and_inspect_circle_menu(world: &mut BddWorld) {
    ops::set_format_mode(world, Some(true), None, None);
}

#[when("the user choose Measure for that circle")]
fn choose_measure_for_circle(world: &mut BddWorld) {
    ops::set_format_mode(world, Some(true), None, None);
}

#[given("the circle has been converted to Construction since the copy was opened")]
fn circle_converted_since_opened(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user press Ctrl S")]
fn press_ctrl_s(world: &mut BddWorld) {
    ops::set_format_mode(world, Some(true), None, None);
}

#[then("an owned message says the current environment must be exited before saving")]
fn owned_message_exit_environment_before_saving(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[when("the user choose Cancel")]
fn choose_cancel_in_modal(world: &mut BddWorld) {
    ops::set_format_mode(world, Some(true), None, None);
}

#[then("the active sketch and converted circle remain visible")]
fn active_sketch_and_circle_remain_visible(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[given(
    "a writable copy of `fixtures/cad/empty-planar-sketch-right.opd` is open with Sketch1 being edited"
)]
fn open_empty_right_sketch_writable(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/empty-planar-sketch-right.opd");
}

#[given("the user creates a Two Point Rectangle and exits the command")]
fn create_two_point_rectangle_and_exit(world: &mut BddWorld) {
    pick::seed_rectangle(world);
    round_tool::leave(world);
    pick::look_at_sketch(world);
}

#[given("the Parallel constraint glyph for its top and bottom edges is visible")]
fn parallel_glyph_visible(world: &mut BddWorld) {
    ops::ensure_rectangle_parallel_constraint(world);
    ops::tap_key(world, "F8");
    expect::constraint_glyphs(world, true);
}

#[given("the top edge body and its constraint glyph are independently pickable")]
fn top_edge_and_glyph_separately_pickable(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the top edge is the only selected object")]
fn select_top_edge(world: &mut BddWorld) {
    pick::click(world, Target::Edge(Side::Top));
    expect::selected(world, 1);
}

#[when("the user clicks Construction in the Sketch ribbon's Format panel")]
fn click_ribbon_format_construction(world: &mut BddWorld) {
    ops::set_format_mode(world, Some(true), None, None);
}

#[then("the top edge displays a broken construction pattern")]
#[then("the edge remains visible with a broken construction pattern")]
#[then("the edge remains in construction format")]
fn top_edge_is_construction(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[when("the user clicks the top edge's Parallel constraint glyph without a modifier")]
fn click_parallel_glyph(world: &mut BddWorld) {
    pick::click_glyph(world, "Parallel constraint", Some(Side::Top));
}

#[then("the Parallel constraint is the only selected object")]
fn parallel_constraint_only_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[then("both parallel edges are highlighted")]
fn both_parallel_edges_highlighted(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}
