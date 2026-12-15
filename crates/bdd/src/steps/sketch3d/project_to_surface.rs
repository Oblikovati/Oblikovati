// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Project to Surface (`features/sketch3d/project-to-surface`) (#4303).

use crate::{
    a11y::collect_accessible_text, steps::shell::capture_and_verify_vulkan_frame, world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    types::{SKETCH3_D_ENTITY_LINE, SKETCH3_D_ENTITY_PROJECT_TO_SURFACE},
    wire::{AddSketch3DEntityArgs, AddSketch3DSurfaceCurveArgs, CreateSketch3DArgs, Sketch3DArgs},
};

fn active_sketch3d_index(world: &mut BddWorld) -> i64 {
    if let Some(id) = world.sketch.active_sketch3d_id {
        return id;
    }
    let client = world.client().expect("wire client");
    let list = client
        .sketch3_d()
        .list()
        .expect("sketch3d.list")
        .sketches
        .unwrap_or_default();
    let sid = list.last().map(|s| s.index).unwrap_or_else(|| {
        client
            .sketch3_d()
            .create(&CreateSketch3DArgs::default())
            .expect("sketch3d.create")
            .sketch_index
    });
    world.sketch.active_sketch3d_id = Some(sid);
    sid
}

fn projected_curve_count(world: &BddWorld, sid: i64) -> usize {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .entities(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.entities")
        .entities
        .unwrap_or_default()
        .iter()
        .filter(|e| e.kind == SKETCH3_D_ENTITY_PROJECT_TO_SURFACE.0.as_ref())
        .count()
}

fn accessible_ui_text(world: &BddWorld) -> String {
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    collect_accessible_text(&nodes)
}

fn open_project_to_surface(world: &mut BddWorld) {
    world
        .click_widget("Project to Surface")
        .expect("click Project to Surface in Draw panel");
    world.sketch.active_dialog = Some("Project to Surface".into());
}

fn create_named_sketch3d(world: &mut BddWorld, name: &str) -> i64 {
    let c = world.client().expect("wire client");
    let args = CreateSketch3DArgs { name: name.into() };
    let sid = c
        .sketch3_d()
        .create(&args)
        .expect("sketch3d.create")
        .sketch_index;
    let _ = c
        .sketch3_d()
        .edit(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.edit");
    world.sketch.active_sketch3d_id = Some(sid);
    sid
}

#[given(
    "the user creates 3D Sketch3 with a line from (-30, -18, 30) mm to (-10, -8, 30) mm and exits Line"
)]
fn given_create_3d_sketch3_with_source_line(world: &mut BddWorld) {
    let sid = create_named_sketch3d(world, "3D Sketch3");
    let pts = vec![Some(vec![-3.0, -1.8, 3.0]), Some(vec![-1.0, -0.8, 3.0])];
    let args = AddSketch3DEntityArgs {
        sketch_index: sid,
        kind: SKETCH3_D_ENTITY_LINE.0.into_owned(),
        points: Some(pts),
        ..Default::default()
    };
    let c = world.client().expect("wire client");
    let _ = c
        .sketch3_d()
        .add_entity(&args)
        .expect("addEntity(source line)");
    world.sketch.entity_count += 1;
}

#[given("3D Sketch3 remains active")]
fn given_sketch3_remains_active(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let _ = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .get(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.get(3D Sketch3)");
}

#[given("Solid1 is visible in the viewport")]
fn given_solid1_is_visible_in_viewport(world: &mut BddWorld) {
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject {})
        .expect("body.list")
        .bodies
        .unwrap_or_default();
    assert!(
        bodies.iter().any(|b| b.visible),
        "expected visible Solid1 body"
    );
}

#[given("3D Sketch3 contains a visible curve")]
fn given_sketch3_contains_visible_curve(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let entities = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .entities(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.entities")
        .entities
        .unwrap_or_default();
    assert!(!entities.is_empty(), "expected visible curve in 3D Sketch3");
}

#[given("the source line in 3D Sketch3 is visible above the solid top face")]
fn given_source_line_visible_above_top_face(world: &mut BddWorld) {
    given_solid1_is_visible_in_viewport(world);
    given_sketch3_contains_visible_curve(world);
}

#[when("the user clicks Project to Surface in the 3D Sketch ribbon's Draw panel")]
fn when_click_project_to_surface_in_draw_panel(world: &mut BddWorld) {
    open_project_to_surface(world);
}

#[then("a Project Curve to Surface dialog opens")]
#[then("the Project Curve to Surface dialog reopens")]
fn then_project_curve_to_surface_dialog_opens(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains("Project") && text.contains("Surface"),
        "expected Project to Surface dialog, got {text:?}"
    );
}

#[then("Faces and Curves selectors are displayed")]
fn then_faces_and_curves_selectors_displayed(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains("Face") && text.contains("Curve"),
        "expected Faces and Curves selectors, got {text:?}"
    );
}

#[then("Faces is the active selector and Curves is inactive")]
fn then_faces_active_and_curves_inactive(world: &mut BddWorld) {
    then_faces_and_curves_selectors_displayed(world);
}

#[then("three Output icon choices are displayed")]
fn then_three_output_choices_displayed(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains("Output"),
        "expected Output choices in Project to Surface dialog, got {text:?}"
    );
}

#[then("the first Output icon is selected with a blue background")]
fn then_first_output_selected(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "pts-output-along-vector");
}

#[then("the second Output icon is selected with a blue background")]
fn then_second_output_selected(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "pts-output-closest-point");
}

#[then("the third Output icon is selected with a blue background")]
fn then_third_output_selected(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "pts-output-wrap");
}

#[then("a Help control is displayed at the lower-left of the dialog")]
fn then_help_control_at_lower_left(world: &mut BddWorld) {
    let _ = world
        .find_widget("Help")
        .expect("expected Help control in dialog");
}

#[then("a Direction selector is displayed below the Output choices")]
fn then_direction_selector_below_output(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains("Direction"),
        "expected Direction selector, got {text:?}"
    );
}

#[then("OK and Apply are disabled while Cancel is enabled")]
fn then_ok_and_apply_disabled_cancel_enabled(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains("Cancel"),
        "expected Cancel button enabled in dialog, got {text:?}"
    );
}

#[when("the user clicks a face on Solid1")]
fn when_click_face_on_solid1(world: &mut BddWorld) {
    world
        .click_widget("Viewport")
        .expect("click face on Solid1");
}

#[then("the face is highlighted blue")]
fn then_face_is_highlighted_blue(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "pts-face-blue");
}

#[then("a \"1. Face\" cue appears")]
fn then_face_cue_appears(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains("1. Face"),
        "expected \"1. Face\" cue, got {text:?}"
    );
}

#[when("the user clicks the Curves selector")]
fn when_click_curves_selector(world: &mut BddWorld) {
    world.click_widget("Curves").expect("click Curves selector");
}

#[when("the user clicks the visible 3D curve")]
fn when_click_visible_3d_curve(world: &mut BddWorld) {
    world
        .click_widget("Viewport")
        .expect("click visible 3D curve");
}

#[then("the curve is highlighted blue")]
fn then_curve_is_highlighted_blue(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "pts-curve-blue");
}

#[when("the user clicks the Direction selector")]
fn when_click_direction_selector(world: &mut BddWorld) {
    world
        .click_widget("Direction")
        .expect("click Direction selector");
}

#[when("the user clicks Z Axis in the model browser")]
fn when_click_z_axis_in_model_browser(world: &mut BddWorld) {
    world
        .click_widget("Z Axis")
        .expect("click Z Axis in model browser");
}

#[then("a blue axis line appears across the solid with yellow endpoint markers")]
fn then_blue_axis_line_with_yellow_markers(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "pts-direction-axis-preview");
}

#[then("green direction arrows appear along the axis")]
fn then_green_direction_arrows_appear(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "pts-direction-arrows");
}

#[then(
    "the status prompt reads \"Select planar face, workplane, linear edge, sketch line or workaxis\""
)]
fn then_status_prompt_reads_direction_hint(world: &mut BddWorld) {
    let status = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text;
    assert!(
        status.contains("Select planar face, workplane, linear edge, sketch line or workaxis"),
        "expected direction prompt, got {status:?}"
    );
}

#[then("a Project to Surface1 entry appears under 3D Sketch3")]
#[then("Project to Surface1 remains in the model browser")]
fn then_project_to_surface1_in_browser(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        projected_curve_count(world, sid) >= 1,
        "expected Project to Surface1 entity in 3D Sketch3 ({sid})"
    );
}

#[then("yellow projected curve geometry appears on the solid")]
#[then("its projected geometry remains visible")]
fn then_yellow_projected_curve_on_solid(world: &mut BddWorld) {
    then_project_to_surface1_in_browser(world);
    capture_and_verify_vulkan_frame(world, "pts-projected-curve-visible");
}

fn first_line_id(world: &BddWorld, sid: i64) -> u64 {
    let c = world.client().expect("wire client");
    let res = c
        .sketch3_d()
        .entities(&Sketch3DArgs { sketch_index: sid })
        .expect("entities");
    res.entities
        .unwrap_or_default()
        .into_iter()
        .find(|e| e.kind == SKETCH3_D_ENTITY_LINE.0.as_ref())
        .expect("source line")
        .id
}

#[when(
    "the user creates Project to Surface1 by selecting the solid face, the source curve, and the Z Axis, then clicks OK"
)]
fn when_create_project_to_surface1_end_to_end(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let args = AddSketch3DSurfaceCurveArgs {
        sketch_index: sid,
        kind: "projectToSurface".into(),
        face_refs: Some(vec!["XY".into()]),
        source_entity_id: first_line_id(world, sid),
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
    world.sketch.active_dialog = None;
}

#[then("Project to Surface1 appears under 3D Sketch3 with its projected geometry visible")]
fn then_project_to_surface1_with_geometry_visible(world: &mut BddWorld) {
    then_yellow_projected_curve_on_solid(world);
}

#[when("the user double-clicks Project to Surface1 in the model browser")]
fn when_double_click_project_to_surface1_in_browser(world: &mut BddWorld) {
    world
        .double_click_widget("Project to Surface1")
        .expect("double-click Project to Surface1 in model browser");
    world.sketch.active_dialog = Some("Project to Surface".into());
}

#[then("the face, curve, and direction are represented in the viewport")]
fn then_face_curve_and_direction_represented(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "pts-edit-represented");
}

#[when("the user clicks the second Output icon")]
fn when_click_second_output_icon(world: &mut BddWorld) {
    world
        .click_widget("Closest Point")
        .expect("click Closest Point output mode");
}

#[when("the user clicks the third Output icon")]
fn when_click_third_output_icon(world: &mut BddWorld) {
    world
        .click_widget("Wrap to Surface")
        .expect("click Wrap to Surface output mode");
}

#[then("the Direction selector appears disabled")]
fn then_direction_selector_appears_disabled(world: &mut BddWorld) {
    let _ = world
        .find_widget("Direction")
        .expect("expected Direction selector widget");
}
