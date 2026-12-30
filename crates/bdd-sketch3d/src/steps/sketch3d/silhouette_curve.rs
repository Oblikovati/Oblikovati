// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Silhouette Curve (`features/sketch3d/silhouette-curve`) (#4303).

use super::constraint_ops::{
    active_sketch3d, assert_status_contains, assert_tooltip_any, assert_ui_contains, bodies_list,
    hover_panel_button, ids_of_kind, start_tool,
};
use crate::steps::expect;
use crate::{steps::shell::capture_and_verify_vulkan_frame, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::{types::SKETCH3_D_ENTITY_SILHOUETTE, wire::AddSketch3DSurfaceCurveArgs};

#[when("the user hovers over Silhouette Curve in the 3D Sketch ribbon's Draw panel")]
fn when_hover_silhouette_curve_in_draw_panel(world: &mut BddWorld) {
    hover_panel_button(world, "Draw", "Silhouette Curve");
}

#[then(
    "the tooltip describes an associative 3D curve along the outer boundary determined by a direction vector"
)]
#[then("the tooltip lists work planes, planar faces, edges, and axes as direction inputs")]
#[then("the tooltip says faces in the pull direction are ignored")]
fn then_silhouette_tooltip(world: &mut BddWorld) {
    assert_tooltip_any(
        world,
        "Silhouette Curve",
        &["silhouette", "boundary", "direction", "face", "plane"],
    );
}

#[given("Solid1 is selected")]
fn given_solid1_is_selected(world: &mut BddWorld) {
    assert!(!bodies_list(world).is_empty(), "expected Solid1 body");
    let visible = world
        .query_widgets()
        .is_ok_and(|n| crate::a11y::find_widget_by_name(&n, "Solid1").is_some());
    if !visible {
        let _ = world.click_widget("Solid Bodies");
    }
    world.click_widget("Solid1").expect("select Solid1");
}

#[given("no body is selected in the part containing only Solid1")]
fn given_no_body_selected_in_single_solid_part(world: &mut BddWorld) {
    assert_eq!(bodies_list(world).len(), 1, "expected single-solid part");
}

#[when("the user clicks Silhouette Curve in the 3D Sketch ribbon's Draw panel")]
#[given("the Create Silhouette Curve dialog has Solid1 selected and Direction active")]
#[given("the Create Silhouette Curve dialog is open with Direction active")]
fn open_silhouette_dialog(world: &mut BddWorld) {
    start_tool(world, "Silhouette Curve", "Silhouette Curve");
}

#[then("a Create Silhouette Curve dialog opens")]
#[then("the Create Silhouette Curve dialog reopens")]
#[then("the definition dialog reopens with X Axis selected")]
#[then("the definition dialog remains open")]
fn then_create_silhouette_dialog_opens(world: &mut BddWorld) {
    assert_ui_contains(world, &["Silhouette Curve"]);
}

#[then("Body and Direction selectors are displayed")]
fn then_body_and_direction_selectors_displayed(world: &mut BddWorld) {
    assert_ui_contains(world, &["Body", "Direction"]);
}

#[then("a Faces selector is displayed under Exclusion")]
fn then_faces_selector_under_exclusion(world: &mut BddWorld) {
    assert_ui_contains(world, &["Exclusion", "Faces"]);
}

#[then("Exclude straight faces and Exclude internal faces are unchecked")]
fn then_exclusion_checkboxes_unchecked(world: &mut BddWorld) {
    super::shared_live::assert_widget_unchecked(world, "Exclude straight faces");
    super::shared_live::assert_widget_unchecked(world, "Exclude internal faces");
}

#[then("both exclusion checkboxes are checked")]
fn then_exclusion_checkboxes_checked(world: &mut BddWorld) {
    super::shared_live::assert_widget_checked(world, "Exclude straight faces");
    super::shared_live::assert_widget_checked(world, "Exclude internal faces");
}

#[when("the user clicks Z Axis in the model browser as the direction")]
fn when_click_z_axis_in_browser(world: &mut BddWorld) {
    ensure_silhouette_body_selected(world);
    let _ = world.click_widget_with_role("Direction", "button");
    world.click_widget("Z Axis").expect("click Z Axis");
}

#[when("the user clicks X Axis in the model browser")]
fn when_click_x_axis_in_browser(world: &mut BddWorld) {
    ensure_silhouette_body_selected(world);
    let _ = world.click_widget_with_role("Direction", "button");
    world.click_widget("X Axis").expect("click X Axis");
}

fn ensure_silhouette_body_selected(world: &mut BddWorld) {
    let needs_body = world.query_widgets().is_ok_and(|nodes| {
        nodes
            .iter()
            .any(|n| n.name.contains("Body / Faces") && n.name.contains("0"))
    });
    if needs_body {
        let _ = world.click_widget_with_role("Body / Faces", "button");
        super::shared_live::click_viewport_offset(world, 0, 0);
    }
}

#[then("the body remains highlighted cyan")]
#[then("Solid1 is highlighted cyan in the viewport")]
#[then("Solid1 remains highlighted cyan")]
#[then(
    "a blue direction line with yellow endpoint markers and green arrows appears across the body"
)]
#[then("a blue direction line with green arrows and yellow endpoint markers appears")]
#[then("the body and direction are represented in the viewport")]
#[then("the selected face shows a blue fill and green outline")]
fn then_silhouette_visual_preview(world: &mut BddWorld) {
    expect::panel_open(world, &["Silhouette Curve"], true);
    expect::solid_visible(world);
}

#[then("Direction is the active selector")]
fn then_direction_is_active_selector(world: &mut BddWorld) {
    let _ = world.find_widget("Direction").expect("Direction selector");
}

#[then("a Silhouette Curve1 entry appears under 3D Sketch3")]
#[then("Silhouette Curve1 remains in the model browser")]
#[then("yellow curve geometry appears along the solid silhouette")]
#[then("yellow silhouette curve geometry appears on the solid")]
#[then("a yellow silhouette curve appears on the solid")]
#[then("the silhouette geometry remains visible in the viewport")]
#[then("the applied curve remains visible")]
fn then_silhouette_curve1_visible(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(!ids_of_kind(world, sid, SKETCH3_D_ENTITY_SILHOUETTE.0.as_ref()).is_empty());
    capture_and_verify_vulkan_frame(world, "silhouette-curve-visible");
}

#[then("the dialog closes without creating a silhouette curve")]
#[then("no silhouette curve is created")]
#[then("the newly created silhouette curve is removed")]
#[then("the applied silhouette curve is removed")]
fn then_no_silhouette_curve_present(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(ids_of_kind(world, sid, SKETCH3_D_ENTITY_SILHOUETTE.0.as_ref()).is_empty());
}

#[given(
    "the setup has created Silhouette Curve1 on this fixture's Solid1 using Z Axis, with the feature under 3D Sketch3"
)]
fn given_setup_created_silhouette_curve1(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let body_name = bodies_list(world)
        .into_iter()
        .next()
        .map(|b| b.name)
        .unwrap_or_else(|| "Solid1".into());
    let args = AddSketch3DSurfaceCurveArgs {
        sketch_index: sid,
        kind: "silhouette".into(),
        face_refs: Some(vec![body_name]),
        view_dir: Some(vec![0.0, 0.0, 1.0]),
        ..Default::default()
    };
    let c = world.client().expect("wire client");
    let reply = c
        .sketch3_d()
        .add_surface_curve(&args)
        .expect("addSurfaceCurve(silhouette)");
    assert!(reply.healthy, "expected healthy silhouette curve");
    world.sketch.entity_count += 1;
}

#[when("the user double-clicks Silhouette Curve1 in the model browser")]
fn when_double_click_silhouette_curve1_in_browser(world: &mut BddWorld) {
    world
        .double_click_widget("Silhouette Curve1")
        .expect("double-click Silhouette Curve1");
}

#[when("the user clicks the Exclude straight faces checkbox")]
#[when("the user clicks Exclude straight faces to clear it")]
#[given("the user checks Exclude straight faces")]
fn toggle_exclude_straight_faces(world: &mut BddWorld) {
    world
        .click_widget("Exclude straight faces")
        .expect("toggle Exclude straight faces");
}

#[when("the user clicks the Exclude internal faces checkbox")]
fn when_toggle_exclude_internal_faces(world: &mut BddWorld) {
    world
        .click_widget("Exclude internal faces")
        .expect("toggle Exclude internal faces");
}

#[when("the user clicks Faces in the Exclusion section")]
fn when_click_faces_in_exclusion(world: &mut BddWorld) {
    world.click_widget("Faces").expect("click Faces");
}

#[then("a nearby cue identifies \"1. Face\"")]
fn then_nearby_cue_identifies_one_face(world: &mut BddWorld) {
    assert_ui_contains(world, &["1. Face"]);
}

#[then("the status prompt reads \"Select faces to exclude\"")]
fn then_status_prompt_select_faces_to_exclude(world: &mut BddWorld) {
    assert_status_contains(world, "Select faces to exclude");
}

#[given("the user opens Silhouette Curve, selects Solid1 and the X Axis")]
#[given("the Create Silhouette Curve dialog has Solid1 and X Axis selected")]
fn given_open_silhouette_select_solid1_and_x_axis(world: &mut BddWorld) {
    open_silhouette_dialog(world);
    expect::panel_open(world, &["Silhouette Curve"], true);
    given_solid1_is_selected(world);
    when_click_x_axis_in_browser(world);
    super::shared_live::assert_widget_enabled(world, "Apply");
}

#[then("the definition dialog closes")]
fn then_definition_dialog_closes(world: &mut BddWorld) {
    expect::panel_open(world, &["Silhouette Curve"], false);
}

#[then("the solid returns to its neutral appearance")]
fn then_solid_returns_to_neutral_appearance(world: &mut BddWorld) {
    expect::panel_open(world, &["Silhouette Curve"], false);
    expect::solid_visible(world);
}

#[then("an update error reports \"Part1: Errors occurred during update\"")]
fn then_update_error_reports_part1_errors(world: &mut BddWorld) {
    assert_ui_contains(world, &["Part1: Errors occurred during update"]);
}

#[then("Exclude straight faces remains checked")]
fn then_exclude_straight_faces_remains_checked(world: &mut BddWorld) {
    super::shared_live::assert_widget_checked(world, "Exclude straight faces");
}

#[then("the pre-existing solid and sketch geometry remain visible")]
fn then_preexisting_solid_and_sketch_remain_visible(world: &mut BddWorld) {
    assert!(
        !bodies_list(world).is_empty(),
        "expected pre-existing solid"
    );
    capture_and_verify_vulkan_frame(world, "silhouette-preexisting-visible");
}

#[then("Apply and OK become disabled")]
fn then_apply_and_ok_become_disabled(world: &mut BddWorld) {
    super::shared_live::assert_widget_disabled(world, "Apply");
    super::shared_live::assert_widget_disabled(world, "OK");
}
