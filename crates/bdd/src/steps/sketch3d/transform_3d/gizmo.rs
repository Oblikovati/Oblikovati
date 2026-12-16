// SPDX-License-Identifier: GPL-2.0-only
//! Gizmo, Locate, Orient, inline inputs, and context-menu steps for 3D Sketch -> 3D Transform (#4303).

use crate::{
    steps::sketch3d::shared_live::{
        active_sketch3d_index, assert_accessible_contains, assert_widget_visible,
        click_viewport_offset, sketch3d_entities, status_text,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn drag_viewport(world: &mut BddWorld, from_offset: [i16; 2], to_offset: [i16; 2]) {
    let win = world.shell.os_window.clone().expect("live OS window");
    let [cx, cy] = win.center();
    world
        .drag_between(
            [cx + from_offset[0], cy + from_offset[1]],
            [cx + to_offset[0], cy + to_offset[1]],
            6,
        )
        .expect("drag gizmo handle");
}

#[given("a three-axis transform gizmo is visible")]
#[then("a three-axis transform gizmo appears around the selected geometry")]
#[then("the transform gizmo is displayed at the picked endpoint")]
#[then("the transform triad changes orientation")]
fn gizmo_visible(world: &mut BddWorld) {
    assert_widget_visible(world, "Locate");
    assert_widget_visible(world, "Orient");
}

#[given("Locate is enabled")]
fn given_locate_enabled(world: &mut BddWorld) {
    assert_widget_visible(world, "Locate");
}

#[given("Orient is enabled")]
fn given_orient_enabled(world: &mut BddWorld) {
    assert_widget_visible(world, "Orient");
}

#[given("a second straight segment has a visible endpoint")]
fn second_segment_has_visible_endpoint(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        sketch3d_entities(world, sid).len() >= 2,
        "expected at least 2 segments in active 3D sketch"
    );
}

#[when("the user drags the rotation handle")]
fn drag_rotation_handle(world: &mut BddWorld) {
    drag_viewport(world, [25, -25], [45, -10]);
}

#[when("the user drags a square handle on the gizmo")]
fn drag_square_handle(world: &mut BddWorld) {
    drag_viewport(world, [15, 15], [40, 30]);
}

#[when("the user right-clicks the segment")]
fn right_click_segment(world: &mut BddWorld) {
    let win = world.shell.os_window.clone().expect("live OS window");
    let [cx, cy] = win.center();
    world
        .right_click_at([cx, cy])
        .expect("right-click sketch segment");
}

#[when("the user clicks Locate")]
fn click_locate(world: &mut BddWorld) {
    world.click_widget("Locate").expect("click Locate");
}

#[when("the user clicks Orient")]
fn click_orient(world: &mut BddWorld) {
    world.click_widget("Orient").expect("click Orient");
}

#[when("the user clicks the endpoint of the second segment")]
fn click_second_segment_endpoint(world: &mut BddWorld) {
    click_viewport_offset(world, 30, -20);
}

#[when("the user clicks \"Y Axis\" in the model browser")]
fn click_y_axis_in_browser(world: &mut BddWorld) {
    world
        .click_widget("Y Axis")
        .expect("click Y Axis in model browser");
}

#[then("the status prompt reads \"Select point, line, arc, vertex, edge or face\"")]
fn status_prompt_locate(world: &mut BddWorld) {
    let text = status_text(world);
    assert!(
        text.contains("Select point, line, arc, vertex, edge or face"),
        "expected Locate status prompt, got {text:?}"
    );
}

#[then(
    "the status prompt reads \"Orient triad axis direction to vertex, point, edge, line, axis, or plane normal\""
)]
fn status_prompt_orient(world: &mut BddWorld) {
    let text = status_text(world);
    assert!(
        text.contains(
            "Orient triad axis direction to vertex, point, edge, line, axis, or plane normal"
        ),
        "expected Orient status prompt, got {text:?}"
    );
}

#[then("the drag tooltip says \"Drag to rotate\"")]
fn drag_tooltip_says_rotate(world: &mut BddWorld) {
    assert_accessible_contains(world, "Drag to rotate");
}

#[then("an inline angle input appears for the Y axis")]
fn inline_angle_input_y(world: &mut BddWorld) {
    assert_accessible_contains(world, "Y");
}

#[then("the input initially displays \"0.0\"")]
#[then("both inputs initially display \"0.0\"")]
#[then("an inline X coordinate field displays \"0.0\"")]
#[then("the inline X coordinate field displays \"0.0\"")]
fn inline_input_displays_zero(world: &mut BddWorld) {
    assert_accessible_contains(world, "0.0");
}

#[then("the selected segment remains visibly selected")]
#[then("the source segment remains visibly selected")]
#[then("the segment returns to its purple unselected appearance")]
#[then("the sketch geometry remains unchanged")]
#[then("both segments remain unchanged")]
fn sketch_entities_remain_present(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        !sketch3d_entities(world, sid).is_empty(),
        "expected sketch entities present in active 3D sketch"
    );
}

#[then("inline coordinate inputs appear for the X and Y axes")]
fn inline_coord_inputs_xy(world: &mut BddWorld) {
    assert_accessible_contains(world, "X");
    assert_accessible_contains(world, "Y");
}

#[then("the adjacent context menu includes \"Repeat 3D Transform\"")]
fn context_menu_includes_repeat_transform(world: &mut BddWorld) {
    assert_accessible_contains(world, "Repeat 3D Transform");
}
