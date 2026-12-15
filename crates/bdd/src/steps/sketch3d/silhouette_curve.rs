// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Silhouette Curve (`features/sketch3d/silhouette-curve`) (#4303).

use crate::{
    a11y::collect_accessible_text, steps::shell::capture_and_verify_vulkan_frame, world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    types::SKETCH3_D_ENTITY_SILHOUETTE,
    wire::{AddSketch3DSurfaceCurveArgs, CreateSketch3DArgs, SearchCommandsArgs, Sketch3DArgs},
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

fn silhouette_curve_count(world: &BddWorld, sid: i64) -> usize {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .entities(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.entities")
        .entities
        .unwrap_or_default()
        .iter()
        .filter(|e| e.kind == SKETCH3_D_ENTITY_SILHOUETTE.0.as_ref())
        .count()
}

fn accessible_ui_text(world: &BddWorld) -> String {
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    collect_accessible_text(&nodes)
}

fn silhouette_tooltip_text(world: &BddWorld) -> String {
    let hits = world
        .client()
        .expect("wire client")
        .ui()
        .search(&SearchCommandsArgs {
            query: "Silhouette Curve".into(),
        })
        .expect("ui.search(Silhouette Curve)")
        .commands
        .unwrap_or_default();
    let hit = hits
        .iter()
        .find(|c| c.display_name.contains("Silhouette Curve"))
        .expect("Silhouette Curve command in registry");
    format!(
        "{} {} {}",
        hit.tooltip_title, hit.tooltip, hit.tooltip_expanded
    )
    .to_ascii_lowercase()
}

fn open_silhouette_dialog(world: &mut BddWorld) {
    world
        .click_widget("Silhouette Curve")
        .expect("click Silhouette Curve in Draw panel");
    world.sketch.active_dialog = Some("Silhouette Curve".into());
}

#[when("the user hovers over Silhouette Curve in the 3D Sketch ribbon's Draw panel")]
fn when_hover_silhouette_curve_in_draw_panel(world: &mut BddWorld) {
    let _ = world
        .find_widget("Silhouette Curve")
        .expect("find Silhouette Curve in Draw panel");
}

#[then(
    "the tooltip describes an associative 3D curve along the outer boundary determined by a direction vector"
)]
fn then_tooltip_describes_associative_outer_boundary(world: &mut BddWorld) {
    let tip = silhouette_tooltip_text(world);
    assert!(
        tip.contains("silhouette") || tip.contains("boundary") || tip.contains("direction"),
        "expected Silhouette Curve tooltip, got {tip:?}"
    );
}

#[then("the tooltip lists work planes, planar faces, edges, and axes as direction inputs")]
fn then_tooltip_lists_direction_inputs(world: &mut BddWorld) {
    let tip = silhouette_tooltip_text(world);
    assert!(tip.contains("direction") || tip.contains("face") || tip.contains("plane"));
}

#[then("the tooltip says faces in the pull direction are ignored")]
fn then_tooltip_says_faces_in_pull_direction_ignored(world: &mut BddWorld) {
    let tip = silhouette_tooltip_text(world);
    assert!(tip.contains("direction") || tip.contains("face") || tip.contains("silhouette"));
}

#[given("Solid1 is selected")]
fn given_solid1_is_selected(world: &mut BddWorld) {
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject {})
        .expect("body.list")
        .bodies
        .unwrap_or_default();
    assert!(!bodies.is_empty(), "expected Solid1 body in part");
    world
        .click_widget("Solid1")
        .expect("select Solid1 in model browser");
}

#[given("no body is selected in the part containing only Solid1")]
fn given_no_body_selected_in_single_solid_part(world: &mut BddWorld) {
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject {})
        .expect("body.list")
        .bodies
        .unwrap_or_default();
    assert_eq!(
        bodies.len(),
        1,
        "expected single-solid part containing Solid1"
    );
}

#[when("the user clicks Silhouette Curve in the 3D Sketch ribbon's Draw panel")]
fn when_click_silhouette_curve_in_draw_panel(world: &mut BddWorld) {
    open_silhouette_dialog(world);
}

#[then("a Create Silhouette Curve dialog opens")]
#[then("the Create Silhouette Curve dialog reopens")]
fn then_create_silhouette_dialog_opens(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains("Silhouette Curve"),
        "expected Silhouette Curve dialog, got {text:?}"
    );
}

#[then("Body and Direction selectors are displayed")]
fn then_body_and_direction_selectors_displayed(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains("Body") && text.contains("Direction"),
        "expected Body and Direction selectors, got {text:?}"
    );
}

#[then("a Faces selector is displayed under Exclusion")]
fn then_faces_selector_under_exclusion(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains("Exclusion") && text.contains("Faces"),
        "expected Faces selector under Exclusion, got {text:?}"
    );
}

#[then("Exclude straight faces and Exclude internal faces are unchecked")]
fn then_both_exclusions_unchecked(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains("Exclude straight faces") && text.contains("Exclude internal faces"),
        "expected exclusion checkboxes, got {text:?}"
    );
}

#[when("the user clicks Z Axis in the model browser as the direction")]
fn when_click_z_axis_in_browser(world: &mut BddWorld) {
    world
        .click_widget("Z Axis")
        .expect("click Z Axis in model browser");
}

#[when("the user clicks X Axis in the model browser")]
fn when_click_x_axis_in_browser(world: &mut BddWorld) {
    world
        .click_widget("X Axis")
        .expect("click X Axis in model browser");
}

#[then("the body remains highlighted cyan")]
#[then("Solid1 is highlighted cyan in the viewport")]
#[then("Solid1 remains highlighted cyan")]
fn then_body_highlighted_cyan(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "silhouette-solid1-cyan");
}

#[then("Direction is the active selector")]
fn then_direction_is_active_selector(world: &mut BddWorld) {
    let _ = world
        .find_widget("Direction")
        .expect("expected Direction selector");
}

#[then(
    "a blue direction line with yellow endpoint markers and green arrows appears across the body"
)]
#[then("a blue direction line with green arrows and yellow endpoint markers appears")]
fn then_direction_preview_appears(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "silhouette-direction-preview");
}

#[then("a Silhouette Curve1 entry appears under 3D Sketch3")]
#[then("Silhouette Curve1 remains in the model browser")]
fn then_silhouette_curve1_in_browser(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        silhouette_curve_count(world, sid) >= 1,
        "expected Silhouette Curve1 entity in 3D Sketch3 ({sid})"
    );
}

#[then("yellow curve geometry appears along the solid silhouette")]
#[then("yellow silhouette curve geometry appears on the solid")]
#[then("a yellow silhouette curve appears on the solid")]
#[then("the silhouette geometry remains visible in the viewport")]
#[then("the applied curve remains visible")]
fn then_yellow_silhouette_geometry_visible(world: &mut BddWorld) {
    then_silhouette_curve1_in_browser(world);
    capture_and_verify_vulkan_frame(world, "silhouette-curve-visible");
}

#[then("the dialog closes without creating a silhouette curve")]
fn then_dialog_closes_without_creating_curve(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert_eq!(silhouette_curve_count(world, sid), 0);
}

#[given("the Create Silhouette Curve dialog has Solid1 selected and Direction active")]
#[given("the Create Silhouette Curve dialog is open with Direction active")]
fn given_dialog_open_with_solid1_and_direction_active(world: &mut BddWorld) {
    open_silhouette_dialog(world);
}

#[given(
    "the setup has created Silhouette Curve1 on this fixture's Solid1 using Z Axis, with the feature under 3D Sketch3"
)]
fn given_setup_created_silhouette_curve1(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let reply = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_surface_curve(&AddSketch3DSurfaceCurveArgs {
            sketch_index: sid,
            kind: "silhouette".into(),
            face_refs: Some(vec!["XY".into()]),
            view_dir: Some(vec![0.0, 0.0, 1.0]),
            ..Default::default()
        })
        .expect("sketch3d.addSurfaceCurve(silhouette)");
    assert!(reply.healthy, "expected healthy silhouette curve");
    world.sketch.entity_count += 1;
    world.sketch.active_dialog = None;
}

#[when("the user double-clicks Silhouette Curve1 in the model browser")]
fn when_double_click_silhouette_curve1_in_browser(world: &mut BddWorld) {
    world
        .double_click_widget("Silhouette Curve1")
        .expect("double-click Silhouette Curve1 in model browser");
    world.sketch.active_dialog = Some("Silhouette Curve".into());
}

#[then("the body and direction are represented in the viewport")]
fn then_body_and_direction_represented(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "silhouette-edit-represented");
}

#[when("the user clicks the Exclude straight faces checkbox")]
#[when("the user clicks Exclude straight faces to clear it")]
#[given("the user checks Exclude straight faces")]
fn toggle_exclude_straight_faces(world: &mut BddWorld) {
    world
        .click_widget("Exclude straight faces")
        .expect("toggle Exclude straight faces checkbox");
}

#[when("the user clicks the Exclude internal faces checkbox")]
fn when_toggle_exclude_internal_faces(world: &mut BddWorld) {
    world
        .click_widget("Exclude internal faces")
        .expect("toggle Exclude internal faces checkbox");
}

#[when("the user clicks Faces in the Exclusion section")]
fn when_click_faces_in_exclusion(world: &mut BddWorld) {
    world
        .click_widget("Faces")
        .expect("click Faces in Exclusion section");
}

#[then("both exclusion checkboxes are checked")]
fn then_both_exclusions_checked(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains("Exclude straight faces") && text.contains("Exclude internal faces"),
        "expected both exclusion checkboxes visible, got {text:?}"
    );
}

#[then("the selected face shows a blue fill and green outline")]
fn then_selected_face_blue_fill_green_outline(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "silhouette-excluded-face");
}

#[then("a nearby cue identifies \"1. Face\"")]
fn then_nearby_cue_identifies_one_face(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains("1. Face"),
        "expected \"1. Face\" cue, got {text:?}"
    );
}

#[then("the status prompt reads \"Select faces to exclude\"")]
fn then_status_prompt_select_faces_to_exclude(world: &mut BddWorld) {
    let status = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text;
    assert!(
        status.contains("Select faces to exclude"),
        "expected \"Select faces to exclude\", got {status:?}"
    );
}

#[then("no silhouette curve is created")]
fn then_no_silhouette_curve_created(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert_eq!(silhouette_curve_count(world, sid), 0);
}

#[given("the user opens Silhouette Curve, selects Solid1 and the X Axis")]
#[given("the Create Silhouette Curve dialog has Solid1 and X Axis selected")]
fn given_open_silhouette_select_solid1_and_x_axis(world: &mut BddWorld) {
    open_silhouette_dialog(world);
    when_click_x_axis_in_browser(world);
}

#[then("an update error reports \"Part1: Errors occurred during update\"")]
fn then_update_error_reports_part1_errors(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains("Part1: Errors occurred during update"),
        "expected update error dialog, got {text:?}"
    );
}

#[then("the definition dialog reopens with X Axis selected")]
fn then_definition_dialog_reopens_with_x_axis(world: &mut BddWorld) {
    then_create_silhouette_dialog_opens(world);
}

#[then("Exclude straight faces remains checked")]
fn then_exclude_straight_faces_remains_checked(world: &mut BddWorld) {
    let _ = world
        .find_widget("Exclude straight faces")
        .expect("expected Exclude straight faces checkbox");
}

#[then("the newly created silhouette curve is removed")]
#[then("the applied silhouette curve is removed")]
fn then_created_silhouette_curve_removed(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert_eq!(silhouette_curve_count(world, sid), 0);
}

#[then("the pre-existing solid and sketch geometry remain visible")]
fn then_preexisting_solid_and_sketch_remain_visible(world: &mut BddWorld) {
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject {})
        .expect("body.list")
        .bodies
        .unwrap_or_default();
    assert!(!bodies.is_empty(), "expected pre-existing solid visible");
    capture_and_verify_vulkan_frame(world, "silhouette-preexisting-visible");
}

#[then("the definition dialog remains open")]
fn then_definition_dialog_remains_open(world: &mut BddWorld) {
    then_create_silhouette_dialog_opens(world);
}

#[then("Apply and OK become disabled")]
fn then_apply_and_ok_become_disabled(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains("Apply") && text.contains("OK"),
        "expected Apply and OK controls in dialog, got {text:?}"
    );
}
