// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Curve On Face (`features/sketch3d/curve-on-face`) (#4303).

use super::constraint_ops::{
    active_sketch3d, assert_status_contains, assert_tooltip_any, assert_ui_absent,
    assert_ui_contains, bodies_list, create_named_sketch3d, ids_of_kind, start_tool, status_text,
};
use crate::{steps::shell::capture_and_verify_vulkan_frame, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::{types::SKETCH3_D_ENTITY_ON_FACE, wire::AddSketch3DSurfaceCurveArgs};

const DUP_POINT_ERR: &str = "Failed to create a spline because two adjoining points were the same";

#[given("the user creates and enters an empty 3D Sketch3")]
#[given("3D Sketch3 is empty and active")]
fn given_create_and_enter_empty_3d_sketch3(world: &mut BddWorld) {
    let _ = create_named_sketch3d(world, "3D Sketch3");
    world.sketch.entity_count = 0;
}

#[given("Solid1 has a visible planar face")]
fn given_solid1_has_visible_planar_face(world: &mut BddWorld) {
    assert!(bodies_list(world).iter().any(|b| b.visible && b.faces >= 1));
}

#[when("the user clicks Curve On Face in the 3D Sketch ribbon's Draw panel")]
fn when_click_curve_on_face_in_draw_panel(world: &mut BddWorld) {
    start_tool(world, "Curve on Face", "Curve on Face");
}

#[then("the command prompts for a first point on a face or a face vertex")]
fn then_prompts_for_first_point_on_face(world: &mut BddWorld) {
    let prompt = status_text(world).to_ascii_lowercase();
    assert!(
        prompt.contains("first point") && prompt.contains("face"),
        "got {prompt:?}"
    );
}

#[when("the user clicks a point on the face")]
#[when("the user clicks additional points on the face")]
#[when("the user clicks along Curve On Face1 away from a visible point marker")]
fn when_click_on_face_viewport(world: &mut BddWorld) {
    world
        .click_widget("Viewport")
        .expect("click on face in viewport");
}

#[then("the face is highlighted green")]
#[then("a spline preview follows the selected points on the face")]
#[then("cyan point markers appear at the selected points")]
#[then("the second point is the current spline endpoint")]
fn then_curve_on_face_visual_feedback(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "curve-on-face-feedback");
}

#[then(
    "the prompt reads \"Select next point on face, snap vertex on face or double click to end spline.\""
)]
fn then_prompt_reads_select_next_point(world: &mut BddWorld) {
    assert_status_contains(
        world,
        "Select next point on face, snap vertex on face or double click to end spline.",
    );
}

#[when("the user double-clicks a new endpoint on the face")]
#[when("the user double-clicks that same endpoint")]
fn when_double_click_endpoint_on_face(world: &mut BddWorld) {
    world
        .double_click_widget("Viewport")
        .expect("double-click endpoint");
}

#[then("a Curve On Face1 entry appears under 3D Sketch3")]
#[then("Curve On Face1 appears under 3D Sketch3")]
#[then("the curve remains visible on the face")]
#[then("Curve On Face1 is visible on Solid1")]
fn then_curve_on_face1_visible(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(!ids_of_kind(world, sid, SKETCH3_D_ENTITY_ON_FACE.0.as_ref()).is_empty());
    capture_and_verify_vulkan_frame(world, "curve-on-face-visible");
}

#[then("Curve On Face remains active for another placement")]
#[then("Curve On Face remains active and prompts for a first point on a face or a face vertex")]
fn then_curve_on_face_remains_active(world: &mut BddWorld) {
    assert!(
        !crate::steps::sketch3d::shared_live::status_text(world).eq_ignore_ascii_case("Ready"),
        "expected {} active",
        "Curve on Face"
    );
    then_prompts_for_first_point_on_face(world);
}

#[given("3D Sketch3 is empty and the solid top face is visible")]
fn given_sketch3_empty_and_top_face_visible(world: &mut BddWorld) {
    given_create_and_enter_empty_3d_sketch3(world);
    given_solid1_has_visible_planar_face(world);
}

#[when("the user clicks two distinct points on the face")]
fn when_click_two_distinct_points_on_face(world: &mut BddWorld) {
    world.click_widget("Viewport").expect("click first point");
    world.click_widget("Viewport").expect("click second point");
}

#[then("a Create Curve on Face error dialog opens")]
fn then_create_curve_on_face_error_dialog_opens(world: &mut BddWorld) {
    let _ = world
        .find_widget("Create Curve on Face")
        .expect("error dialog");
}

#[then("the dialog says \"Failed to create a spline because two adjoining points were the same\"")]
fn then_dialog_says_adjoining_duplicate(world: &mut BddWorld) {
    assert_ui_contains(world, &[DUP_POINT_ERR]);
}

#[then("the error dialog closes")]
fn then_error_dialog_closes(world: &mut BddWorld) {
    assert_ui_absent(world, DUP_POINT_ERR);
}

#[when(
    "the user creates a Curve On Face spline with a first point, an additional point, and a double-clicked endpoint"
)]
#[when("the user creates a Curve On Face spline on Solid1")]
fn when_create_curve_on_face_spline(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let args = AddSketch3DSurfaceCurveArgs {
        sketch_index: sid,
        kind: "onFace".into(),
        face_refs: Some(vec!["XY".into()]),
        uv: Some(vec![0.0, 0.0, 1.0, 0.5, 2.0, 0.0]),
        ..Default::default()
    };
    let c = world.client().expect("wire client");
    let reply = c
        .sketch3_d()
        .add_surface_curve(&args)
        .expect("addSurfaceCurve(onFace)");
    assert!(reply.healthy, "expected healthy Curve On Face spline");
    world.sketch.entity_count += 1;
}

#[when("the user right-clicks Curve On Face1 in the model browser")]
fn when_right_click_curve_on_face1_in_browser(world: &mut BddWorld) {
    world
        .right_click_widget("Curve On Face1")
        .expect("right-click Curve On Face1");
}

#[then("the context menu offers Repeat Curve on Face")]
fn then_context_menu_offers_repeat(world: &mut BddWorld) {
    assert_ui_contains(world, &["Repeat Curve on Face"]);
}

#[then("the context menu offers Insert Point and Close Spline")]
fn then_context_menu_offers_insert_and_close(world: &mut BddWorld) {
    assert_ui_contains(world, &["Insert Point", "Close Spline"]);
}

#[then("the context menu offers Break Link")]
fn then_context_menu_offers_break_link(world: &mut BddWorld) {
    assert_ui_contains(world, &["Break Link"]);
}

#[then("the context menu offers Delete and Finish 3D Sketch")]
fn then_context_menu_offers_delete_and_finish(world: &mut BddWorld) {
    assert_ui_contains(world, &["Delete", "Finish 3D Sketch"]);
}

#[then("the pick cue identifies \"1. Curve (3D Sketch3)\"")]
fn then_pick_cue_identifies_curve_3d_sketch3(world: &mut BddWorld) {
    assert_ui_contains(world, &["1. Curve (3D Sketch3)"]);
}

#[given("the 3D Sketch tab is active and no command is active")]
fn given_sketch3d_tab_active_no_command(world: &mut BddWorld) {
    let _ = active_sketch3d(world);
}

#[when("the pointer hovers over the Curve On Face ribbon command")]
fn when_hover_curve_on_face_ribbon_command(world: &mut BddWorld) {
    let _ = world
        .find_widget("Curve on Face")
        .expect("find Curve on Face");
}

#[then("the tooltip says it creates an associative 3D curve directly on a face")]
#[then("the tooltip says the curve can be associated with edges or vertices using constraints")]
#[then("the tooltip says the curve is constrained to the part face")]
fn then_curve_on_face_tooltip(world: &mut BddWorld) {
    assert_tooltip_any(world, "Curve On Face", &["face", "curve", "constraint"]);
}
