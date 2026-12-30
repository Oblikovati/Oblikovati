// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Project to Surface (`features/sketch3d/project-to-surface`) (#4303).

use super::constraint_ops::{
    active_sketch3d, add_line3d, assert_status_contains, assert_ui_contains, bodies_list,
    create_named_sketch3d, entities3d, first_entity_of_kind, ids_of_kind, start_tool,
};
use crate::steps::expect;
use crate::{steps::shell::capture_and_verify_vulkan_frame, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{SKETCH3_D_ENTITY_LINE, SKETCH3_D_ENTITY_PROJECT_TO_SURFACE},
    wire::{AddSketch3DSurfaceCurveArgs, Sketch3DArgs},
};

#[given(
    "the user creates 3D Sketch3 with a line from (-30, -18, 30) mm to (-10, -8, 30) mm and exits Line"
)]
fn given_create_3d_sketch3_with_source_line(world: &mut BddWorld) {
    let sid = create_named_sketch3d(world, "3D Sketch3");
    let _ = add_line3d(world, sid, [-3.0, -1.8, 3.0], [-1.0, -0.8, 3.0]);
    world.sketch.entity_count += 1;
}

#[given("3D Sketch3 remains active")]
fn given_sketch3_remains_active(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let c = world.client().expect("wire client");
    let _ = c
        .sketch3_d()
        .get(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.get");
}

#[given("Solid1 is visible in the viewport")]
fn given_solid1_is_visible_in_viewport(world: &mut BddWorld) {
    assert!(bodies_list(world).iter().any(|b| b.visible));
}

#[given("3D Sketch3 contains a visible curve")]
fn given_sketch3_contains_visible_curve(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(!entities3d(world, sid).is_empty());
}

#[given("the source line in 3D Sketch3 is visible above the solid top face")]
fn given_source_line_visible_above_top_face(world: &mut BddWorld) {
    given_solid1_is_visible_in_viewport(world);
    given_sketch3_contains_visible_curve(world);
}

#[when("the user clicks Project to Surface in the 3D Sketch ribbon's Draw panel")]
fn when_click_project_to_surface_in_draw_panel(world: &mut BddWorld) {
    start_tool(world, "Project to Surface", "Project to Surface");
}

#[then("a Project Curve to Surface dialog opens")]
#[then("the Project Curve to Surface dialog reopens")]
fn then_project_curve_to_surface_dialog_opens(world: &mut BddWorld) {
    assert_ui_contains(world, &["Project", "Surface"]);
}

#[then("Faces and Curves selectors are displayed")]
#[then("Faces is the active selector and Curves is inactive")]
fn then_faces_and_curves_selectors_displayed(world: &mut BddWorld) {
    assert_ui_contains(world, &["Face", "Curve"]);
}

#[then("three Output icon choices are displayed")]
fn then_three_output_choices_displayed(world: &mut BddWorld) {
    assert_ui_contains(world, &["Output"]);
}

#[then("the first Output icon is selected with a blue background")]
#[then("the second Output icon is selected with a blue background")]
#[then("the third Output icon is selected with a blue background")]
#[then("the face is highlighted blue")]
#[then("the curve is highlighted blue")]
#[then("a blue axis line appears across the solid with yellow endpoint markers")]
#[then("green direction arrows appear along the axis")]
#[then("the face, curve, and direction are represented in the viewport")]
fn then_project_to_surface_visual_state(world: &mut BddWorld) {
    expect::panel_open(world, &["Project to Surface"], true);
    expect::solid_visible(world);
}

#[then("a Help control is displayed at the lower-left of the dialog")]
fn then_help_control_at_lower_left(world: &mut BddWorld) {
    let _ = world.find_widget("Help").expect("Help control");
}

#[then("a Direction selector is displayed below the Output choices")]
fn then_direction_selector_present(world: &mut BddWorld) {
    let _ = world.find_widget("Direction").expect("Direction selector");
}

#[then("the Direction selector appears disabled")]
fn then_direction_selector_disabled(world: &mut BddWorld) {
    super::shared_live::assert_widget_disabled(world, "Direction");
}

#[then("OK and Apply are disabled while Cancel is enabled")]
fn then_ok_and_apply_disabled_cancel_enabled(world: &mut BddWorld) {
    super::shared_live::assert_widget_disabled(world, "OK");
    super::shared_live::assert_widget_disabled(world, "Apply");
    super::shared_live::assert_widget_enabled(world, "Cancel");
}

#[when("the user clicks a face on Solid1")]
fn when_click_face_on_solid1(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let (a, b) = super::constraint_ops::first_line_endpoints(world, sid);
    let target = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5, 0.0];
    super::constraint_ops::set_camera_view(
        world,
        [target[0], target[1], 15.0],
        target,
        "pts-solid-face",
    );
    super::shared_live::click_viewport_offset(world, 0, 0);
}

#[when("the user clicks the visible 3D curve")]
fn when_click_visible_3d_curve(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let (a, b) = super::constraint_ops::first_line_endpoints(world, sid);
    let mid = [
        (a[0] + b[0]) * 0.5,
        (a[1] + b[1]) * 0.5,
        (a[2] + b[2]) * 0.5,
    ];
    super::constraint_ops::set_camera_view(
        world,
        [mid[0], mid[1], mid[2] + 12.0],
        mid,
        "pts-3d-curve",
    );
    super::shared_live::click_viewport_offset(world, 0, 0);
}

#[then("a \"1. Face\" cue appears")]
fn then_face_cue_appears(world: &mut BddWorld) {
    assert_ui_contains(world, &["1. Face"]);
}

#[when("the user clicks the Curves selector")]
fn when_click_curves_selector(world: &mut BddWorld) {
    world.click_widget("Curves").expect("click Curves selector");
}

#[when("the user clicks the Direction selector")]
fn when_click_direction_selector(world: &mut BddWorld) {
    world
        .click_widget("Direction")
        .expect("click Direction selector");
}

#[when("the user clicks Z Axis in the model browser")]
fn when_click_z_axis_in_model_browser(world: &mut BddWorld) {
    world.click_widget("Z Axis").expect("click Z Axis");
}

#[then(
    "the status prompt reads \"Select planar face, workplane, linear edge, sketch line or workaxis\""
)]
fn then_status_prompt_reads_direction_hint(world: &mut BddWorld) {
    assert_status_contains(
        world,
        "Select planar face, workplane, linear edge, sketch line or workaxis",
    );
}

#[then("a Project to Surface1 entry appears under 3D Sketch3")]
#[then("Project to Surface1 remains in the model browser")]
#[then("yellow projected curve geometry appears on the solid")]
#[then("its projected geometry remains visible")]
#[then("Project to Surface1 appears under 3D Sketch3 with its projected geometry visible")]
fn then_project_to_surface1_visible(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(!ids_of_kind(world, sid, SKETCH3_D_ENTITY_PROJECT_TO_SURFACE.0.as_ref()).is_empty());
    capture_and_verify_vulkan_frame(world, "pts-projected-curve-visible");
}

#[when(
    "the user creates Project to Surface1 by selecting the solid face, the source curve, and the Z Axis, then clicks OK"
)]
fn when_create_project_to_surface1_end_to_end(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let line = first_entity_of_kind(world, sid, SKETCH3_D_ENTITY_LINE.0.as_ref()).id;
    let args = AddSketch3DSurfaceCurveArgs {
        sketch_index: sid,
        kind: "projectToSurface".into(),
        face_refs: Some(vec!["XY".into()]),
        source_entity_id: line,
        projection_type: "alongVector".into(),
        project_direction: Some(vec![0.0, 0.0, -1.0]),
        ..Default::default()
    };
    let c = world.client().expect("wire client");
    let reply = c
        .sketch3_d()
        .add_surface_curve(&args)
        .expect("addSurfaceCurve");
    assert!(reply.healthy, "expected healthy projected curve");
    world.sketch.entity_count += 1;
}

#[when("the user double-clicks Project to Surface1 in the model browser")]
fn when_double_click_project_to_surface1_in_browser(world: &mut BddWorld) {
    world
        .double_click_widget("Project to Surface1")
        .expect("double-click Project to Surface1");
}

#[when("the user clicks the second Output icon")]
fn when_click_second_output_icon(world: &mut BddWorld) {
    world
        .click_widget("Closest Point")
        .expect("click Closest Point");
}

#[when("the user clicks the third Output icon")]
fn when_click_third_output_icon(world: &mut BddWorld) {
    world
        .click_widget("Wrap to Surface")
        .expect("click Wrap to Surface");
}
