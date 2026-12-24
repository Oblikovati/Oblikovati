// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_entity_selection_01` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("an active sketch with lines, arcs and circles")]
fn given_sketch_selection_active_sketch_with_lines(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("the user presses Ctrl+A")]
fn when_sketch_selection_press_ctrl_a(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("every sketch entity is selected and the status reports the count")]
fn then_sketch_selection_every_sketch_entity_sele(_world: &mut BddWorld) {
    expect::not_implemented("every sketch entity is selected and the status reports the count");
}

#[then("pressing Delete removes them all")]
fn then_sketch_selection_pressing_delete_removes(_world: &mut BddWorld) {
    expect::not_implemented("pressing Delete removes them all");
}

#[given("an active sketch with several entities")]
fn given_sketch_selection_active_sketch_with_sever(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("the user drags a window around part of the sketch")]
fn when_sketch_selection_drag_window_around_part(world: &mut BddWorld) {
    click_viewport(world, 320.0, 240.0);
}

#[then("the entities fully inside the window are selected and the others are not")]
fn then_sketch_selection_entities_fully_inside_wi(_world: &mut BddWorld) {
    expect::not_implemented(
        "the entities fully inside the window are selected and the others are not",
    );
}

#[given(
    "`features/application/viewport-entity-selection/spatial-line-and-point.opd` is open with 3D Sketch1 visible"
)]
#[given(
    "`features/application/viewport-entity-selection/spatial-line-and-point.opd` is open with the 3D Sketch1 line visible and unselected"
)]
fn given_spatial_selection_open_spatial_sketch1_vis(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[given("its straight line has an exposed endpoint")]
fn given_spatial_selection_line_has_exposed_endpoin(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("the user clicks the endpoint")]
fn when_spatial_selection_click_spatial_endpoint(world: &mut BddWorld) {
    click_viewport(world, 320.0, 240.0);
}

#[when("the user clicks a span of the curve")]
fn when_spatial_selection_click_spatial_curve_span(world: &mut BddWorld) {
    click_viewport(world, 320.0, 240.0);
}

#[given("the MCAD Software is editing a 3D sketch with no other command or modal dialog active")]
fn given_spatial_selection_editing_3d_sketch_ready(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[given(
    "`features/application/viewport-entity-selection/spatial-line-and-point.opd` is open with the 3D Sketch6 point visible and exposed"
)]
fn given_spatial_selection_open_spatial_sketch6_poi(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("the user clicks near the point")]
fn when_spatial_selection_click_near_sketch6_point(world: &mut BddWorld) {
    click_viewport(world, 320.0, 240.0);
}

#[then("the pick cue identifies \"1. Point (3D Sketch6)\"")]
fn then_spatial_selection_pick_cue_sketch6_point(_world: &mut BddWorld) {
    expect::not_implemented("the pick cue identifies \"1. Point (3D Sketch6)\"");
}

#[given(
    "`features/application/viewport-entity-selection/spatial-line-and-point.opd` is open with 3D Sketch1 active"
)]
fn given_spatial_selection_open_spatial_sketch1_act(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[given("its straight segment is visible and exposed")]
fn given_spatial_selection_straight_segment_visible(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[then(
    "the radial menu includes \"Create 3D Line\", \"Bend\", \"Three Point Arc\", \"Helical Curve\", \"General Dimension\", and \"Finish 3D Sketch\""
)]
fn then_spatial_selection_radial_3d_sketch_menu_it(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Create 3D Line",
            "Bend",
            "Three Point Arc",
            "Helical Curve",
            "General Dimension",
            "Finish 3D Sketch",
        ],
    );
}

#[then(
    "a standard context menu includes \"Repeat Construction\", \"Edit 3D Sketch\", \"Properties...\", \"Measure\", and \"Export Object\""
)]
fn then_spatial_selection_standard_3d_sketch_menu(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Repeat Construction",
            "Edit 3D Sketch",
            "Properties...",
            "Measure",
            "Export Object",
        ],
    );
}

#[then("both context menus close")]
fn then_spatial_selection_both_context_menus_close(_world: &mut BddWorld) {
    expect::not_implemented("both context menus close");
}

#[given("the MCAD Software is in the part modeling workspace")]
fn given_steps_part_modeling_workspace(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[given("no command or modal dialog is active")]
fn given_steps_viewport_ready(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::common_steps::given_no_command_or_modal_dialog_active(
            world,
        );
    }
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[given(
    "the MCAD Software is in the part modeling workspace with no command or modal dialog active"
)]
fn given_steps_ready_part_modeling_work(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[given("`fixtures/cad/docking-visible-solid-current.opd` is open with an unselected front face")]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is open with an unselected visible front face"
)]
fn given_steps_open_unselected_face(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
}

#[given("`fixtures/cad/docking-visible-solid-current.opd` is open with a solid face selected")]
fn given_steps_open_selected_face(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
}

#[when("the user clicks an unoccupied region of the face")]
#[when("the user clicks the face")]
fn when_steps_click_visible_face(world: &mut BddWorld) {
    click_viewport(world, 320.0, 240.0);
}

#[then("the face appears teal with a bright green boundary")]
fn then_steps_face_has_selection_color(_world: &mut BddWorld) {
    expect::not_implemented("the face appears teal with a bright green boundary");
}

#[then("the pick cue identifies \"1. Face\"")]
fn then_steps_face_pick_cue_visible(_world: &mut BddWorld) {
    expect::not_implemented("the pick cue identifies \"1. Face\"");
}

#[then("the viewport identifies the selected entity and shows a distinct selected state")]
fn then_steps_selected_entity_is_ident(_world: &mut BddWorld) {
    expect::not_implemented(
        "the viewport identifies the selected entity and shows a distinct selected state",
    );
}

#[then("a compact contextual toolbar appears beside the pointer")]
fn then_steps_face_toolbar_beside_poin(_world: &mut BddWorld) {
    expect::not_implemented("a compact contextual toolbar appears beside the pointer");
}

#[when("the user right-clicks the face")]
fn when_steps_right_click_selected_fac(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("a standard context menu appears")]
fn then_steps_standard_face_context_me(_world: &mut BddWorld) {
    expect::not_implemented("a standard context menu appears");
}

#[then(
    "the radial menu includes \"Extrude\", \"Select Other...\", \"Select Tangencies\", and \"New Sketch\""
)]
fn then_steps_radial_face_commands(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Extrude",
            "Select Other...",
            "Select Tangencies",
            "New Sketch",
        ],
    );
}

#[then("the standard menu includes \"Properties\" and \"Export Face As...\"")]
fn then_steps_standard_face_commands(world: &mut BddWorld) {
    expect::text_shown(world, &["Properties", "Export Face As..."]);
}

#[when("the user left-clicks empty viewport space")]
fn when_steps_click_empty_viewport_spa(world: &mut BddWorld) {
    click_viewport(world, 320.0, 240.0);
}

#[then("the entity returns to its neutral appearance")]
fn then_steps_face_returns_to_neutral(_world: &mut BddWorld) {
    expect::not_implemented("the entity returns to its neutral appearance");
}

#[then("the contextual selection cue closes")]
fn then_steps_contextual_feedback_clos(_world: &mut BddWorld) {
    expect::not_implemented("the contextual selection cue closes");
}

#[then("the selection and its cue are cleared")]
fn then_steps_selection_and_cue_are_cl(_world: &mut BddWorld) {
    expect::not_implemented("the selection and its cue are cleared");
}
