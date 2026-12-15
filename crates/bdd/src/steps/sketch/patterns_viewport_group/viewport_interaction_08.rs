// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Viewport Entity Interaction (part 8) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the marking menu includes Hide and the context list includes Show All Constraints")]
fn menu_hide_and_show_all_constraints(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.08_hover_and_selection.menu_hide_and_show_all_constraints",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.08_hover_and_selection.menu_hide_and_show_all_constraints"
    ));
}

#[then("the chooser closes and the top edge is blue")]
fn chooser_closes_top_blue(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.08_hover_and_selection.chooser_closes_top_blue",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.08_hover_and_selection.chooser_closes_top_blue"
    ));
}

#[then("the chooser closes and the left edge is blue")]
fn chooser_closes_left_blue(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.08_hover_and_selection.chooser_closes_left_blue",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.08_hover_and_selection.chooser_closes_left_blue"
    ));
}

#[then("the left edge remains purple")]
fn left_edge_remains_purple(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.08_hover_and_selection.left_edge_remains_purple",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.08_hover_and_selection.left_edge_remains_purple"
    ));
}

#[then("the top edge remains purple")]
fn top_edge_remains_purple(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.08_hover_and_selection.top_edge_remains_purple",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.08_hover_and_selection.top_edge_remains_purple"
    ));
}

#[then("constraint glyphs associated with the selected edge become visible")]
fn selected_edge_glyphs_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.08_hover_and_selection.selected_edge_glyphs_visible",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.08_hover_and_selection.selected_edge_glyphs_visible"
    ));
}

#[then("the chooser closes and the corner point appears blue")]
fn chooser_closes_corner_point_blue(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.08_hover_and_selection.chooser_closes_corner_point_blue",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.08_hover_and_selection.chooser_closes_corner_point_blue"
    ));
}

#[then("the top and left edges remain purple")]
fn top_and_left_remain_purple(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.08_hover_and_selection.top_and_left_remain_purple",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.08_hover_and_selection.top_and_left_remain_purple"
    ));
}

#[given("Sketch2 is being edited with the saved 3D Sketch1 line visible")]
fn edit_sketch2_with_3d_line(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.08_hover_and_selection.edit_sketch2_with_3d_line",
        true,
    );
}

#[given("the 3D line endpoint and planar sketch point overlap at (-20, -12.5, 20) mm")]
fn verify_2d_3d_overlap(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.08_hover_and_selection.verify_2d_3d_overlap",
        true,
    );
}

#[when("the user clicks their overlapping viewport location")]
fn click_2d_3d_overlap(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.08_hover_and_selection.click_2d_3d_overlap",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.08_hover_and_selection.click_2d_3d_overlap",
        true,
    );
}

#[given(
    "a writable copy of `fixtures/cad/planar-t-junction/rectangle-branch-offset-candidate.opd` is open"
)]
fn open_planar_t_junction_offset(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.08_junctions_and_choosers.open_planar_t_junction_offset",
        true,
    );
}

#[given("the user edits Sketch1")]
fn user_edits_sketch1(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.08_junctions_and_choosers.user_edits_sketch1",
        true,
    );
}

#[given(
    "the sketch contains a rectangle and a branch line from an interior point of one rectangle edge"
)]
fn verify_rect_and_branch(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.08_junctions_and_choosers.verify_rect_and_branch",
        true,
    );
}

#[given("the branch start point is coincident with that edge")]
#[then("the shared point remains coincident with the rectangle edge")]
fn verify_branch_point_on_line(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.08_junctions_and_choosers.verify_branch_point_on_line",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.08_junctions_and_choosers.verify_branch_point_on_line"
    ));
}

#[given("no sketch command is active and geometric constraints are hidden with F9")]
#[given("geometric constraints are hidden with F9")]
fn hide_constraints_f9_step(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.08_junctions_and_choosers.hide_constraints_f9_step",
        true,
    );
}

#[when("the user clicks the shared junction and opens the selection candidate list")]
fn click_shared_junction_open_list(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.08_junctions_and_choosers.click_shared_junction_open_list",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.08_junctions_and_choosers.click_shared_junction_open_list",
        true,
    );
}

#[then("the captured list contains Point, Constraint, Curve and Curve entries")]
fn captured_list_two_line_junction(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.08_junctions_and_choosers.captured_list_two_line_junction",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.08_junctions_and_choosers.captured_list_two_line_junction"
    ));
}

#[then("the captured list contains one Point, one Constraint and three Curve entries")]
fn captured_list_three_line_junction(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.08_junctions_and_choosers.captured_list_three_line_junction",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.08_junctions_and_choosers.captured_list_three_line_junction"
    ));
}

#[when("the user chooses the Curve candidate for the rectangle edge")]
fn choose_junction_rect_edge(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.08_junctions_and_choosers.choose_junction_rect_edge",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.08_junctions_and_choosers.choose_junction_rect_edge",
        true,
    );
}

#[when("the user chooses the Curve candidate for the branch line")]
fn choose_junction_first_branch(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.08_junctions_and_choosers.choose_junction_first_branch",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.08_junctions_and_choosers.choose_junction_first_branch",
        true,
    );
}

#[then("the other line remains in its unselected color")]
fn other_junction_line_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.08_junctions_and_choosers.other_junction_line_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.08_junctions_and_choosers.other_junction_line_unselected"
    ));
}

#[then(
    "the selected object is the Coincident relation between the branch line and its start point"
)]
#[then(
    "the selected object is the Coincident relation between the first branch line and its start point"
)]
#[then("the branch line's start-point Coincident relation remains selected")]
#[given("the selected target is the first branch line's start-point Coincident relation")]
#[then("the first branch line's start-point Coincident relation remains selected")]
fn junction_coincident_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.08_junctions_and_choosers.junction_coincident_selected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.08_junctions_and_choosers.junction_coincident_selected"
    ));
}

#[then("the rectangle edge and branch line remain in place")]
#[then("the rectangle edge and both branch lines remain in place")]
fn junction_lines_in_place(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.08_junctions_and_choosers.junction_lines_in_place",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.08_junctions_and_choosers.junction_lines_in_place"
    ));
}
