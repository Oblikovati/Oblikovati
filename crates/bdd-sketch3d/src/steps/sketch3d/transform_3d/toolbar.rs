// SPDX-License-Identifier: GPL-2.0-only
//! Setup, toolbar mode/space, and lifecycle steps for 3D Sketch -> 3D Transform (#4303).

use crate::{
    steps::sketch3d::shared_live::{
        active_sketch3d_index, add_line_3d, assert_accessible_contains, assert_widget_visible,
        click_viewport_offset, ensure_active_sketch3d, sketch3d_entities, status_text,
    },
    wait::wait_until_or_last,
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{types::SKETCH3_D_ENTITY_POINT, wire::AddSketch3DEntityArgs};
use oblikovati_bdd_core::steps::sketch3d::shared_live::is_idle_text;

const COMMAND_TIME: std::time::Duration = std::time::Duration::from_secs(5);

pub(super) fn start_3d_transform(world: &mut BddWorld) {
    ensure_active_sketch3d(world, None);
    world
        .click_widget("3D Transform")
        .expect("click 3D Transform in Modify panel");
}

#[given(
    "the user creates connected straight segments through (-20, 0, 0), (0, 0, 0), (0, 20, 10), and (20, 20, 0) mm"
)]
fn create_connected_segments(world: &mut BddWorld) {
    let sid = ensure_active_sketch3d(world, None);
    add_line_3d(world, sid, [-2.0, 0.0, 0.0], [0.0, 0.0, 0.0], false);
    add_line_3d(world, sid, [0.0, 0.0, 0.0], [0.0, 2.0, 1.0], false);
    add_line_3d(world, sid, [0.0, 2.0, 1.0], [2.0, 2.0, 0.0], false);
    world.sketch.entity_count = sketch3d_entities(world, sid).len();
}

#[given("the user creates a standalone sketch point at (20, 0, 10) mm")]
fn create_standalone_point(world: &mut BddWorld) {
    let sid = ensure_active_sketch3d(world, None);
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_entity(&AddSketch3DEntityArgs {
            sketch_index: sid,
            kind: SKETCH3_D_ENTITY_POINT.0.into_owned(),
            points: Some(vec![Some(vec![2.0, 0.0, 1.0])]),
            ..Default::default()
        })
        .expect("sketch3d.addEntity(point)");
    world.sketch.entity_count = sketch3d_entities(world, sid).len();
}

#[given("a 3D sketch is being edited")]
fn spatial_sketch_being_edited(world: &mut BddWorld) {
    ensure_active_sketch3d(world, None);
}

#[given("no other command is active")]
fn no_other_command_active(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_command_idle(world);
}

#[given("3D Transform is active in a 3D sketch")]
#[given("3D Transform is active with no geometry selected")]
fn transform_active_empty(world: &mut BddWorld) {
    start_3d_transform(world);
}

#[given("no geometry is selected")]
fn no_geometry_selected(world: &mut BddWorld) {
    click_viewport_offset(world, -120, -120);
}

#[given("the toolbar Space value reads \"World\"")]
#[then("the toolbar shows Space set to \"World\"")]
#[then("Space is set to \"World\"")]
fn toolbar_space_world(world: &mut BddWorld) {
    assert_accessible_contains(world, "World");
}

#[given("a visible sketch segment is available to select")]
#[given("a sketch segment is visible in the viewport")]
fn visible_segment_available(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        !sketch3d_entities(world, sid).is_empty(),
        "expected visible sketch segment in active 3D sketch"
    );
}

#[given("3D Transform is active and a straight sketch segment is selected")]
#[given("3D Transform is active with a straight segment selected")]
#[given("3D Transform is active with one straight segment selected")]
fn transform_active_with_segment_selected(world: &mut BddWorld) {
    start_3d_transform(world);
    crate::steps::sketch3d::constraint_ops::aim_and_click_nth_entity(world, "line", 0);
}

#[given("3D Transform was the most recently invoked command and is no longer active")]
fn transform_was_last_command(world: &mut BddWorld) {
    start_3d_transform(world);
    // A key that comes before the command starts does not end it.
    let started = wait_until_or_last(COMMAND_TIME, || status_text(world), |it| !is_idle_text(it));
    assert!(!is_idle_text(&started), "3D Transform: got {started:?}");
    world.tap_key("Escape").expect("cancel 3D Transform");
    let ended = wait_until_or_last(COMMAND_TIME, || status_text(world), |it| is_idle_text(it));
    assert!(is_idle_text(&ended), "end of 3D Transform: got {ended:?}");
}

#[given("the in-canvas toolbar shows its red X cancel control")]
#[then("an in-canvas transform toolbar appears")]
#[then("the in-canvas transform toolbar appears")]
#[then("the in-canvas transform toolbar remains visible")]
#[then("the transform command remains active")]
fn toolbar_visible(world: &mut BddWorld) {
    assert_widget_visible(world, "Locate");
    assert_widget_visible(world, "Orient");
}

#[when("the user clicks 3D Transform in the 3D Sketch ribbon's Modify panel")]
fn click_3d_transform_ribbon(world: &mut BddWorld) {
    start_3d_transform(world);
}

#[when("the user clicks the Mode dropdown")]
fn click_mode_dropdown(world: &mut BddWorld) {
    for label in ["All", "Translation", "Rotation"] {
        if world.click_widget_with_role(label, "button").is_ok() {
            return;
        }
    }
    panic!("3D Transform Mode dropdown button not found");
}

#[when("the user clicks the Space dropdown")]
fn click_space_dropdown(world: &mut BddWorld) {
    for label in ["World", "View", "Local"] {
        if world.click_widget_with_role(label, "button").is_ok() {
            return;
        }
    }
    panic!("3D Transform Space dropdown button not found");
}

#[when("the user clicks \"Translation\"")]
fn click_mode_translation(world: &mut BddWorld) {
    world
        .click_widget_with_role("Translation", "check box")
        .expect("select Translation mode");
}

#[when("the user clicks \"Rotation\"")]
fn click_mode_rotation(world: &mut BddWorld) {
    world
        .click_widget_with_role("Rotation", "check box")
        .expect("select Rotation mode");
}

#[when("the user clicks \"Local\"")]
fn click_space_local(world: &mut BddWorld) {
    world
        .click_widget_with_role("Local", "check box")
        .expect("select Local space");
}

#[when("the user clicks \"View\"")]
fn click_space_view(world: &mut BddWorld) {
    world
        .click_widget_with_role("View", "check box")
        .expect("select View space");
}

#[when("the user clicks the red X control")]
fn click_red_x_control(world: &mut BddWorld) {
    world
        .click_widget_with_role("X", "button")
        .expect("click red X cancel control");
}

#[then("the toolbar shows Mode set to \"All\"")]
#[then("Mode is set to \"All\"")]
fn toolbar_mode_all(world: &mut BddWorld) {
    assert_accessible_contains(world, "All");
}

#[then("Locate and Orient are disabled before geometry is selected")]
#[then("Locate and Orient are disabled")]
fn locate_and_orient_controls_disabled(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_widget_disabled(world, "Locate");
    crate::steps::sketch3d::shared_live::assert_widget_disabled(world, "Orient");
}

#[then("Locate and Orient become enabled")]
fn locate_and_orient_controls_enabled(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_widget_enabled(world, "Locate");
    crate::steps::sketch3d::shared_live::assert_widget_enabled(world, "Orient");
}

#[then("the status prompt reads \"Select 3D sketch entities\"")]
fn status_prompt_select_entities(world: &mut BddWorld) {
    let text = status_text(world);
    assert!(
        text.contains("Select 3D sketch entities"),
        "expected 3D Transform entity prompt, got {text:?}"
    );
}

#[then("the status prompt reads \"Select a dimension to reference the parameter\"")]
fn status_prompt_dim_ref(world: &mut BddWorld) {
    let text = status_text(world);
    assert!(
        text.contains("Select a dimension to reference the parameter"),
        "expected dimension reference prompt, got {text:?}"
    );
}

#[then("the available modes include \"All\", \"Translation\", and \"Rotation\"")]
fn modes_include_all_translation_rotation(world: &mut BddWorld) {
    assert_accessible_contains(world, "All");
    assert_accessible_contains(world, "Translation");
    assert_accessible_contains(world, "Rotation");
}

#[then("the toolbar Mode value reads \"Translation\"")]
fn toolbar_mode_translation(world: &mut BddWorld) {
    assert_accessible_contains(world, "Translation");
}

#[then("the toolbar Mode value reads \"Rotation\"")]
fn toolbar_mode_rotation(world: &mut BddWorld) {
    assert_accessible_contains(world, "Rotation");
}

#[then("the available spaces include \"World\", \"View\", and \"Local\"")]
fn spaces_include_world_view_local(world: &mut BddWorld) {
    assert_accessible_contains(world, "World");
    assert_accessible_contains(world, "View");
    assert_accessible_contains(world, "Local");
}

#[then("the toolbar Space value reads \"Local\"")]
fn toolbar_space_local(world: &mut BddWorld) {
    assert_accessible_contains(world, "Local");
}

#[then("the toolbar Space value reads \"View\"")]
fn toolbar_space_view(world: &mut BddWorld) {
    assert_accessible_contains(world, "View");
}

#[then("the transform command ends")]
#[then("the transform toolbar closes")]
#[then("the transform command closes")]
fn transform_closes(world: &mut BddWorld) {
    assert!(
        world.find_widget("Locate").is_err(),
        "expected 3D Transform toolbar to close"
    );
}
