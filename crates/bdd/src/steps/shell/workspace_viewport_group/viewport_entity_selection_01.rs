// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_entity_selection_01` (#4307).

use crate::steps::shell::helpers::{step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("an active sketch with lines, arcs and circles")]
fn given_sketch_selection_active_sketch_with_lines(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_entity_selection",
        "sketch_selection.active_sketch_with_lines_arcs_circles",
    );
}

#[when("the user presses Ctrl+A")]
fn when_sketch_selection_press_ctrl_a(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_entity_selection",
        "sketch_selection.press_ctrl_a",
    );
}

#[then("every sketch entity is selected and the status reports the count")]
fn then_sketch_selection_every_sketch_entity_sele(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_entity_selection",
        "sketch_selection.every_sketch_entity_selected_with_status_count",
    );
}

#[then("pressing Delete removes them all")]
fn then_sketch_selection_pressing_delete_removes(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_entity_selection",
        "sketch_selection.pressing_delete_removes_all",
    );
}

#[given("an active sketch with several entities")]
fn given_sketch_selection_active_sketch_with_sever(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_entity_selection",
        "sketch_selection.active_sketch_with_several_entities",
    );
}

#[when("the user drags a window around part of the sketch")]
fn when_sketch_selection_drag_window_around_part(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_entity_selection",
        "sketch_selection.drag_window_around_part_of_sketch",
    );
}

#[then("the entities fully inside the window are selected and the others are not")]
fn then_sketch_selection_entities_fully_inside_wi(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_entity_selection",
        "sketch_selection.entities_fully_inside_window_selected",
    );
}

#[given(
    "`features/application/viewport-entity-selection/spatial-line-and-point.opd` is open with 3D Sketch1 visible"
)]
#[given(
    "`features/application/viewport-entity-selection/spatial-line-and-point.opd` is open with the 3D Sketch1 line visible and unselected"
)]
fn given_spatial_selection_open_spatial_sketch1_vis(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_entity_selection",
        "spatial_selection.open_spatial_sketch1_visible",
    );
}

#[given("its straight line has an exposed endpoint")]
fn given_spatial_selection_line_has_exposed_endpoin(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_entity_selection",
        "spatial_selection.line_has_exposed_endpoint",
    );
}

#[when("the user clicks the endpoint")]
fn when_spatial_selection_click_spatial_endpoint(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_entity_selection",
        "spatial_selection.click_spatial_endpoint",
    );
}

#[when("the user clicks a span of the curve")]
fn when_spatial_selection_click_spatial_curve_span(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_entity_selection",
        "spatial_selection.click_spatial_curve_span",
    );
}

#[given("the MCAD Software is editing a 3D sketch with no other command or modal dialog active")]
fn given_spatial_selection_editing_3d_sketch_ready(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_entity_selection",
        "spatial_selection.editing_3d_sketch_ready",
    );
}

#[given(
    "`features/application/viewport-entity-selection/spatial-line-and-point.opd` is open with the 3D Sketch6 point visible and exposed"
)]
fn given_spatial_selection_open_spatial_sketch6_poi(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_entity_selection",
        "spatial_selection.open_spatial_sketch6_point",
    );
}

#[when("the user clicks near the point")]
fn when_spatial_selection_click_near_sketch6_point(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_entity_selection",
        "spatial_selection.click_near_sketch6_point",
    );
}

#[then("the pick cue identifies \"1. Point (3D Sketch6)\"")]
fn then_spatial_selection_pick_cue_sketch6_point(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_entity_selection",
        "spatial_selection.pick_cue_sketch6_point",
    );
}

#[given(
    "`features/application/viewport-entity-selection/spatial-line-and-point.opd` is open with 3D Sketch1 active"
)]
fn given_spatial_selection_open_spatial_sketch1_act(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_entity_selection",
        "spatial_selection.open_spatial_sketch1_active",
    );
}

#[given("its straight segment is visible and exposed")]
fn given_spatial_selection_straight_segment_visible(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_entity_selection",
        "spatial_selection.straight_segment_visible",
    );
}

#[then(
    "the radial menu includes \"Create 3D Line\", \"Bend\", \"Three Point Arc\", \"Helical Curve\", \"General Dimension\", and \"Finish 3D Sketch\""
)]
fn then_spatial_selection_radial_3d_sketch_menu_it(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_entity_selection",
        "spatial_selection.radial_3d_sketch_menu_items",
    );
}

#[then(
    "a standard context menu includes \"Repeat Construction\", \"Edit 3D Sketch\", \"Properties...\", \"Measure\", and \"Export Object\""
)]
fn then_spatial_selection_standard_3d_sketch_menu(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_entity_selection",
        "spatial_selection.standard_3d_sketch_menu_items",
    );
}

#[then("both context menus close")]
fn then_spatial_selection_both_context_menus_close(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_entity_selection",
        "spatial_selection.both_context_menus_close",
    );
}

#[given("the MCAD Software is in the part modeling workspace")]
fn given_steps_part_modeling_workspace(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_entity_selection",
        "steps.part_modeling_workspace",
    );
}

#[given("no command or modal dialog is active")]
fn given_steps_viewport_ready(world: &mut BddWorld) {
    step_op(world, "viewport_entity_selection", "steps.viewport_ready");
}

#[given(
    "the MCAD Software is in the part modeling workspace with no command or modal dialog active"
)]
fn given_steps_ready_part_modeling_work(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_entity_selection",
        "steps.ready_part_modeling_workspace",
    );
}

#[given("`fixtures/cad/docking-visible-solid-current.opd` is open with an unselected front face")]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is open with an unselected visible front face"
)]
fn given_steps_open_unselected_face(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_entity_selection",
        "steps.open_unselected_face",
    );
}

#[given("`fixtures/cad/docking-visible-solid-current.opd` is open with a solid face selected")]
fn given_steps_open_selected_face(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_entity_selection",
        "steps.open_selected_face",
    );
}

#[when("the user clicks an unoccupied region of the face")]
#[when("the user clicks the face")]
fn when_steps_click_visible_face(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_entity_selection",
        "steps.click_visible_face",
    );
}

#[then("the face appears teal with a bright green boundary")]
fn then_steps_face_has_selection_color(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_entity_selection",
        "steps.face_has_selection_colors",
    );
}

#[then("the pick cue identifies \"1. Face\"")]
fn then_steps_face_pick_cue_visible(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_entity_selection",
        "steps.face_pick_cue_visible",
    );
}

#[then("the viewport identifies the selected entity and shows a distinct selected state")]
fn then_steps_selected_entity_is_ident(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_entity_selection",
        "steps.selected_entity_is_identified",
    );
}

#[then("a compact contextual toolbar appears beside the pointer")]
fn then_steps_face_toolbar_beside_poin(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_entity_selection",
        "steps.face_toolbar_beside_pointer",
    );
}

#[when("the user right-clicks the face")]
fn when_steps_right_click_selected_fac(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_entity_selection",
        "steps.right_click_selected_face",
    );
}

#[then("a standard context menu appears")]
fn then_steps_standard_face_context_me(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_entity_selection",
        "steps.standard_face_context_menu",
    );
}

#[then("a radial shortcut menu appears near the pointer")]
fn then_steps_radial_face_context_menu(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_entity_selection",
        "steps.radial_face_context_menu",
    );
}

#[then(
    "the radial menu includes \"Extrude\", \"Select Other...\", \"Select Tangencies\", and \"New Sketch\""
)]
fn then_steps_radial_face_commands(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_entity_selection",
        "steps.radial_face_commands",
    );
}

#[then("the standard menu includes \"Properties\" and \"Export Face As...\"")]
fn then_steps_standard_face_commands(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_entity_selection",
        "steps.standard_face_commands",
    );
}

#[when("the user left-clicks empty viewport space")]
fn when_steps_click_empty_viewport_spa(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_entity_selection",
        "steps.click_empty_viewport_space",
    );
}

#[then("the entity returns to its neutral appearance")]
fn then_steps_face_returns_to_neutral(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_entity_selection",
        "steps.face_returns_to_neutral",
    );
}

#[then("the contextual selection cue closes")]
fn then_steps_contextual_feedback_clos(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_entity_selection",
        "steps.contextual_feedback_closes",
    );
}

#[then("the selection and its cue are cleared")]
fn then_steps_selection_and_cue_are_cl(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_entity_selection",
        "steps.selection_and_cue_are_cleared",
    );
}
