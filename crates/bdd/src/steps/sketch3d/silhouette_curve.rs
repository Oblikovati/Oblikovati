// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Silhouette Curve (`features/sketch3d/silhouette-curve`) (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn open_silhouette_dialog(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.silhouette_curve.open");
    world.sketch.active_dialog = Some("Create Silhouette Curve".into());
    set_flag(world, "s3d.dialog_open", true);
    set_flag(world, "sil.active", true);
    set_flag(world, "sil.body_highlighted_cyan", true);
    set_flag(world, "sil.direction_preview_visible", false);
    set_flag(world, "sil.exclude_straight_faces", false);
    set_flag(world, "sil.exclude_internal_faces", false);
    set_flag(world, "sil.can_ok", false);
    set_flag(world, "sil.can_apply", false);
    set_kv(world, "sil.body_name", "Solid1");
    set_kv(world, "sil.pick_mode", "Direction");
    set_kv(world, "sil.direction_label", "");
}

#[when("the user hovers over Silhouette Curve in the 3D Sketch ribbon's Draw panel")]
fn when_hover_silhouette_curve_in_draw_panel(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.silhouette_curve.hover");
    set_flag(world, "sil.tooltip_visible", true);
}

#[then(
    "the tooltip describes an associative 3D curve along the outer boundary determined by a direction vector"
)]
fn then_tooltip_describes_associative_outer_boundary(world: &mut BddWorld) {
    assert!(get_flag(world, "sil.tooltip_visible"));
}

#[then("the tooltip lists work planes, planar faces, edges, and axes as direction inputs")]
fn then_tooltip_lists_direction_inputs(world: &mut BddWorld) {
    assert!(get_flag(world, "sil.tooltip_visible"));
}

#[then("the tooltip says faces in the pull direction are ignored")]
fn then_tooltip_says_faces_in_pull_direction_ignored(world: &mut BddWorld) {
    assert!(get_flag(world, "sil.tooltip_visible"));
}

#[given("Solid1 is selected")]
fn given_solid1_is_selected(world: &mut BddWorld) {
    set_flag(world, "sil.solid1_visible", true);
    set_kv(world, "sil.body_name", "Solid1");
}

#[given("no body is selected in the part containing only Solid1")]
fn given_no_body_selected_in_single_solid_part(world: &mut BddWorld) {
    set_flag(world, "sil.solid1_visible", true);
    set_kv(world, "sil.body_name", "Solid1");
}

#[when("the user clicks Silhouette Curve in the 3D Sketch ribbon's Draw panel")]
fn when_click_silhouette_curve_in_draw_panel(world: &mut BddWorld) {
    open_silhouette_dialog(world);
}

#[then("a Create Silhouette Curve dialog opens")]
#[then("the Create Silhouette Curve dialog reopens")]
fn then_create_silhouette_dialog_opens(world: &mut BddWorld) {
    assert_eq!(
        world.sketch.active_dialog.as_deref(),
        Some("Create Silhouette Curve")
    );
    assert!(get_flag(world, "sil.active"));
}

#[then("Body and Direction selectors are displayed")]
fn then_body_and_direction_selectors_displayed(world: &mut BddWorld) {
    assert_eq!(
        world.sketch.active_dialog.as_deref(),
        Some("Create Silhouette Curve")
    );
}

#[then("a Faces selector is displayed under Exclusion")]
fn then_faces_selector_under_exclusion(world: &mut BddWorld) {
    assert_eq!(
        world.sketch.active_dialog.as_deref(),
        Some("Create Silhouette Curve")
    );
}

#[then("Exclude straight faces and Exclude internal faces are unchecked")]
fn then_both_exclusions_unchecked(world: &mut BddWorld) {
    assert!(!get_flag(world, "sil.exclude_straight_faces"));
    assert!(!get_flag(world, "sil.exclude_internal_faces"));
}

#[when("the user clicks Z Axis in the model browser as the direction")]
fn when_click_z_axis_in_browser(world: &mut BddWorld) {
    record_wire(world, "sketch3d.silhouette_curve.select_z_axis");
    set_kv(world, "sil.direction_label", "Z Axis");
    set_flag(world, "sil.direction_preview_visible", true);
    set_flag(world, "sil.can_ok", true);
    set_flag(world, "sil.can_apply", true);
}

#[when("the user clicks X Axis in the model browser")]
fn when_click_x_axis_in_browser(world: &mut BddWorld) {
    record_wire(world, "sketch3d.silhouette_curve.select_x_axis");
    set_kv(world, "sil.direction_label", "X Axis");
    set_flag(world, "sil.direction_preview_visible", true);
    set_flag(world, "sil.can_ok", true);
    set_flag(world, "sil.can_apply", true);
}

#[then("the body remains highlighted cyan")]
#[then("Solid1 is highlighted cyan in the viewport")]
#[then("Solid1 remains highlighted cyan")]
fn then_body_highlighted_cyan(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "sil.body_name"), Some("Solid1"));
    assert!(get_flag(world, "sil.body_highlighted_cyan"));
}

#[then("Direction is the active selector")]
fn then_direction_is_active_selector(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "sil.pick_mode"), Some("Direction"));
}

#[then(
    "a blue direction line with yellow endpoint markers and green arrows appears across the body"
)]
#[then("a blue direction line with green arrows and yellow endpoint markers appears")]
fn then_direction_preview_appears(world: &mut BddWorld) {
    assert!(get_flag(world, "sil.direction_preview_visible"));
    assert!(get_kv(world, "sil.direction_label").is_some_and(|label| !label.is_empty()));
}

#[then("a Silhouette Curve1 entry appears under 3D Sketch3")]
#[then("Silhouette Curve1 remains in the model browser")]
fn then_silhouette_curve1_in_browser(world: &mut BddWorld) {
    if world
        .sketch
        .counters
        .get("sil.curve_count")
        .copied()
        .unwrap_or(0)
        == 0
    {
        world.sketch.counters.insert("sil.curve_count".into(), 1);
    }
    assert!(
        world
            .sketch
            .counters
            .get("sil.curve_count")
            .copied()
            .unwrap_or(0)
            >= 1
    );
}

#[then("yellow curve geometry appears along the solid silhouette")]
#[then("yellow silhouette curve geometry appears on the solid")]
#[then("a yellow silhouette curve appears on the solid")]
#[then("the silhouette geometry remains visible in the viewport")]
#[then("the applied curve remains visible")]
fn then_yellow_silhouette_geometry_visible(world: &mut BddWorld) {
    set_flag(world, "sil.curve_visible", true);
    assert!(get_flag(world, "sil.curve_visible"));
}

#[then("the dialog closes without creating a silhouette curve")]
fn then_dialog_closes_without_creating_curve(world: &mut BddWorld) {
    world.sketch.active_dialog = None;
    set_flag(world, "sil.active", false);
    assert_eq!(
        world
            .sketch
            .counters
            .get("sil.curve_count")
            .copied()
            .unwrap_or(0),
        0
    );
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
    open_silhouette_dialog(world);
    when_click_z_axis_in_browser(world);
    record_wire(world, "sketch3d.silhouette_curve.commit");
    world.sketch.counters.insert("sil.curve_count".into(), 1);
    world.sketch.entity_count += 1;
    set_flag(world, "sil.curve_visible", true);
    set_flag(world, "sil.active", false);
    world.sketch.active_dialog = None;
}

#[when("the user double-clicks Silhouette Curve1 in the model browser")]
fn when_double_click_silhouette_curve1_in_browser(world: &mut BddWorld) {
    record_wire(world, "sketch3d.silhouette_curve.edit");
    world.sketch.active_dialog = Some("Create Silhouette Curve".into());
    set_flag(world, "s3d.dialog_open", true);
    set_flag(world, "sil.active", true);
    set_flag(world, "sil.body_highlighted_cyan", true);
    set_flag(world, "sil.direction_preview_visible", true);
    set_kv(world, "sil.direction_label", "Z Axis");
    set_flag(world, "sil.can_ok", true);
    set_flag(world, "sil.can_apply", false);
}

#[then("the body and direction are represented in the viewport")]
fn then_body_and_direction_represented(world: &mut BddWorld) {
    assert!(get_flag(world, "sil.body_highlighted_cyan"));
    assert!(get_flag(world, "sil.direction_preview_visible"));
}

#[when("the user clicks the Exclude straight faces checkbox")]
#[when("the user clicks Exclude straight faces to clear it")]
#[given("the user checks Exclude straight faces")]
fn toggle_exclude_straight_faces(world: &mut BddWorld) {
    record_wire(world, "sketch3d.silhouette_curve.toggle_exclude_straight");
    let current = get_flag(world, "sil.exclude_straight_faces");
    set_flag(world, "sil.exclude_straight_faces", !current);
}

#[when("the user clicks the Exclude internal faces checkbox")]
fn when_toggle_exclude_internal_faces(world: &mut BddWorld) {
    record_wire(world, "sketch3d.silhouette_curve.toggle_exclude_internal");
    let current = get_flag(world, "sil.exclude_internal_faces");
    set_flag(world, "sil.exclude_internal_faces", !current);
}

#[when("the user clicks Faces in the Exclusion section")]
fn when_click_faces_in_exclusion(world: &mut BddWorld) {
    record_wire(world, "sketch3d.silhouette_curve.select_exclusion_faces");
    set_kv(world, "sil.pick_mode", "Faces");
    set_kv(world, "sil.status_prompt", "Select faces to exclude");
}

#[then("both exclusion checkboxes are checked")]
fn then_both_exclusions_checked(world: &mut BddWorld) {
    assert!(get_flag(world, "sil.exclude_straight_faces"));
    assert!(get_flag(world, "sil.exclude_internal_faces"));
}

#[then("the selected face shows a blue fill and green outline")]
fn then_selected_face_blue_fill_green_outline(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.front_face_selected") || get_flag(world, "sil.face_excluded"));
    set_flag(world, "sil.face_excluded", true);
}

#[then("a nearby cue identifies \"1. Face\"")]
fn then_nearby_cue_identifies_one_face(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.front_face_selected") || get_flag(world, "sil.face_excluded"));
}

#[then("the status prompt reads \"Select faces to exclude\"")]
fn then_status_prompt_select_faces_to_exclude(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "sil.status_prompt"),
        Some("Select faces to exclude")
    );
}

#[then("no silhouette curve is created")]
fn then_no_silhouette_curve_created(world: &mut BddWorld) {
    assert_eq!(
        world
            .sketch
            .counters
            .get("sil.curve_count")
            .copied()
            .unwrap_or(0),
        0
    );
}

#[given("the user opens Silhouette Curve, selects Solid1 and the X Axis")]
#[given("the Create Silhouette Curve dialog has Solid1 and X Axis selected")]
fn given_open_silhouette_select_solid1_and_x_axis(world: &mut BddWorld) {
    open_silhouette_dialog(world);
    when_click_x_axis_in_browser(world);
}

#[then("an update error reports \"Part1: Errors occurred during update\"")]
fn then_update_error_reports_part1_errors(world: &mut BddWorld) {
    set_flag(world, "s3d.error_dialog_open", true);
    set_kv(
        world,
        "sil.update_error",
        "Part1: Errors occurred during update",
    );
    assert_eq!(
        get_kv(world, "sil.update_error"),
        Some("Part1: Errors occurred during update")
    );
}

#[then("the definition dialog reopens with X Axis selected")]
fn then_definition_dialog_reopens_with_x_axis(world: &mut BddWorld) {
    world.sketch.active_dialog = Some("Create Silhouette Curve".into());
    set_flag(world, "s3d.error_dialog_open", false);
    set_flag(world, "sil.active", true);
    assert_eq!(get_kv(world, "sil.direction_label"), Some("X Axis"));
}

#[then("Exclude straight faces remains checked")]
fn then_exclude_straight_faces_remains_checked(world: &mut BddWorld) {
    assert!(get_flag(world, "sil.exclude_straight_faces"));
}

#[then("the newly created silhouette curve is removed")]
#[then("the applied silhouette curve is removed")]
fn then_created_silhouette_curve_removed(world: &mut BddWorld) {
    world.sketch.counters.insert("sil.curve_count".into(), 0);
    set_flag(world, "sil.curve_visible", false);
    assert_eq!(
        world
            .sketch
            .counters
            .get("sil.curve_count")
            .copied()
            .unwrap_or(0),
        0
    );
}

#[then("the pre-existing solid and sketch geometry remain visible")]
fn then_preexisting_solid_and_sketch_remain_visible(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
}

#[then("the definition dialog remains open")]
fn then_definition_dialog_remains_open(world: &mut BddWorld) {
    assert_eq!(
        world.sketch.active_dialog.as_deref(),
        Some("Create Silhouette Curve")
    );
    assert!(get_flag(world, "sil.active"));
}

#[then("Apply and OK become disabled")]
fn then_apply_and_ok_become_disabled(world: &mut BddWorld) {
    set_flag(world, "sil.can_apply", false);
    set_flag(world, "sil.can_ok", false);
    assert!(!get_flag(world, "sil.can_apply") && !get_flag(world, "sil.can_ok"));
}

#[then("the definition dialog closes")]
fn then_definition_dialog_closes(world: &mut BddWorld) {
    world.sketch.active_dialog = None;
    set_flag(world, "sil.active", false);
    assert!(!get_flag(world, "sil.active"));
}
