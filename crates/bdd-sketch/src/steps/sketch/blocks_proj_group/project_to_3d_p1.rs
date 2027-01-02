// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-to-3d-sketch` (#4306).

use super::{ops, spatial_projection_tool as tool};
use crate::steps::expect;
use crate::steps::shell::browser_tree::tree;
use crate::steps::sketch::measure_tool;
use crate::steps::sketch::model_checks;
use crate::steps::sketch::panel_checks;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user projects Sketch3 onto the circular target face at Z -9.617 mm and finishes the sketch"
)]
fn given_project_sketch3_and_finish(world: &mut BddWorld) {
    tool::project(world);
}

#[given("3D Sketch2 is expanded")]
fn given_3d_sketch2_expanded(world: &mut BddWorld) {
    tool::show_link(world);
}

#[when("the user hides `Sketch3` and `Solid1` and enlarges the remaining curves")]
fn when_hide_sketch3_and_solid1_and_enlarge(world: &mut BddWorld) {
    tool::isolate(world);
    tool::enlarge(world);
}

#[given("the user hides `Sketch3` and `Solid1`")]
fn given_hide_sketch3_and_solid1(world: &mut BddWorld) {
    tool::isolate(world);
}

#[when("the user selects `Project from Sketch3`")]
fn when_select_project_from_sketch3(world: &mut BddWorld) {
    tree::choose(world, tool::LINK);
}

#[then("both remaining circular outlines highlight")]
fn then_both_circular_outlines_highlight(world: &mut BddWorld) {
    expect::widget_checked(world, &[tool::LINK], true);
    tool::circles_are_highlighted(world);
}

#[when("the user measures the outer and inner curves")]
fn when_measure_outer_and_inner_curves(world: &mut BddWorld) {
    tool::measure_circles(world);
}

#[then("their diameters are 8.000 mm and 4.000 mm")]
fn then_diameters_8_and_4(world: &mut BddWorld) {
    measure_tool::reports(world, &["Diameter 8.000 mm", "Diameter 4.000 mm"]);
}

#[then("both global centers are (5.000, 6.200, -9.617) mm within displayed precision")]
fn then_global_centers_match(world: &mut BddWorld) {
    measure_tool::reports_times(world, "Center Point (5.000, 6.200, -9.617) mm", 2);
}

#[then("center distance is 0.000 mm and minimum curve distance is 2.000 mm")]
fn then_center_and_min_distance(world: &mut BddWorld) {
    measure_tool::reports_parts(
        world,
        &["Center Distance 0.000 mm", "Minimum Distance 2.000 mm"],
    );
}

#[given("the user is editing 3D Sketch2")]
fn given_editing_3d_sketch2(world: &mut BddWorld) {
    tool::edit_result(world);
}

#[given("its `Project from Sketch3` child is present")]
fn given_project_from_sketch3_present(world: &mut BddWorld) {
    tool::show_link(world);
}

#[when("the user chooses Break Link from that child's context menu")]
fn when_choose_break_link_from_context_menu(world: &mut BddWorld) {
    tree::choose_in_menu(world, tool::LINK, "Break Link");
}

#[then("the child disappears and both circular curves remain visible")]
#[then("the child disappears again while the curves remain visible")]
fn then_child_disappears_curves_remain(world: &mut BddWorld) {
    panel_checks::browser_has(world, "Project from Sketch3", false);
    model_checks::has_3d_curves(world, 2);
}

#[when("the user undoes the change")]
fn when_undo_change(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the projection child returns")]
#[then("`Project from Sketch3` is present again")]
fn then_projection_child_returns(world: &mut BddWorld) {
    expect::browser_rows(world, &["Project from Sketch3"], true);
}

#[when("the user undoes the change and expands `3D Sketch2`")]
fn when_undo_and_expand_3d_sketch2(world: &mut BddWorld) {
    ops::undo(world);
    tool::show_link(world);
}

#[then("the restored linked output remains visible with the source sketch and body hidden")]
fn then_restored_linked_output_visible_with_sources_hidden(world: &mut BddWorld) {
    model_checks::bodies_are_shown(world, false);
    model_checks::sketch_is_shown(world, "Sketch3", false);
    model_checks::has_3d_curves(world, 2);
    expect::browser_rows(world, &[tool::LINK], true);
}
