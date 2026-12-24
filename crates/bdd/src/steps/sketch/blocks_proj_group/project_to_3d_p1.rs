// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-to-3d-sketch` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user projects Sketch3 onto the circular target face at Z -9.617 mm and finishes the sketch"
)]
fn given_project_sketch3_and_finish(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("3D Sketch2 is expanded")]
fn given_3d_sketch2_expanded(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user hides `Sketch3` and `Solid1` and enlarges the remaining curves")]
fn when_hide_sketch3_and_solid1_and_enlarge(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[given("the user hides `Sketch3` and `Solid1`")]
fn given_hide_sketch3_and_solid1(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user selects `Project from Sketch3`")]
fn when_select_project_from_sketch3(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[then("both remaining circular outlines highlight")]
fn then_both_circular_outlines_highlight(_world: &mut BddWorld) {
    expect::not_implemented("both remaining circular outlines highlight");
}

#[when("the user measures the outer and inner curves")]
fn when_measure_outer_and_inner_curves(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[then("their diameters are 8.000 mm and 4.000 mm")]
fn then_diameters_8_and_4(world: &mut BddWorld) {
    expect::text_shown(world, &["8.000 mm", "4.000 mm"]);
}

#[then("both global centers are (5.000, 6.200, -9.617) mm within displayed precision")]
fn then_global_centers_match(_world: &mut BddWorld) {
    expect::not_implemented(
        "both global centers are (5.000, 6.200, -9.617) mm within displayed precision",
    );
}

#[then("center distance is 0.000 mm and minimum curve distance is 2.000 mm")]
fn then_center_and_min_distance(_world: &mut BddWorld) {
    expect::not_implemented("center distance is 0.000 mm and minimum curve distance is 2.000 mm");
}

#[given("the user is editing 3D Sketch2")]
fn given_editing_3d_sketch2(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("its `Project from Sketch3` child is present")]
fn given_project_from_sketch3_present(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user chooses Break Link from that child's context menu")]
fn when_choose_break_link_from_context_menu(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[then("the child disappears and both circular curves remain visible")]
#[then("the child disappears again while the curves remain visible")]
fn then_child_disappears_curves_remain(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user undoes the change")]
fn when_undo_change(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the projection child returns")]
#[then("`Project from Sketch3` is present again")]
fn then_projection_child_returns(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user undoes the change and expands `3D Sketch2`")]
fn when_undo_and_expand_3d_sketch2(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the restored linked output remains visible with the source sketch and body hidden")]
fn then_restored_linked_output_visible_with_sources_hidden(_world: &mut BddWorld) {
    expect::not_implemented(
        "the restored linked output remains visible with the source sketch and body hidden",
    );
}
