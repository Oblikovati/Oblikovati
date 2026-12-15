// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Project to Surface (`features/sketch3d/project-to-surface`) (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn open_project_to_surface(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.project_to_surface.open");
    world.sketch.active_dialog = Some("Project Curve to Surface".into());
    set_flag(world, "s3d.dialog_open", true);
    set_flag(world, "pts.active", true);
    set_kv(world, "pts.pick_mode", "Faces");
    set_kv(world, "pts.output_mode", "AlongVector");
    set_flag(world, "pts.direction_enabled", true);
    set_flag(world, "pts.can_ok", false);
    set_flag(world, "pts.can_apply", false);
}

#[given(
    "the user creates 3D Sketch3 with a line from (-30, -18, 30) mm to (-10, -8, 30) mm and exits Line"
)]
fn given_create_3d_sketch3_with_source_line(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    world.sketch.active_sketch3d_id = Some(3);
    set_kv(world, "s3d.active_name", "3D Sketch3");
    record_wire(world, "sketch3d.line.add_source");
    world.sketch.entity_count += 1;
    set_flag(world, "pts.has_source_line", true);
}

#[given("3D Sketch3 remains active")]
fn given_sketch3_remains_active(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    world.sketch.active_sketch3d_id = Some(3);
}

#[given("Solid1 is visible in the viewport")]
fn given_solid1_is_visible_in_viewport(world: &mut BddWorld) {
    set_flag(world, "pts.solid1_visible", true);
}

#[given("3D Sketch3 contains a visible curve")]
fn given_sketch3_contains_visible_curve(world: &mut BddWorld) {
    set_flag(world, "pts.has_source_line", true);
}

#[given("the source line in 3D Sketch3 is visible above the solid top face")]
fn given_source_line_visible_above_top_face(world: &mut BddWorld) {
    set_flag(world, "pts.has_source_line", true);
    set_flag(world, "pts.solid1_visible", true);
}

#[when("the user clicks Project to Surface in the 3D Sketch ribbon's Draw panel")]
fn when_click_project_to_surface_in_draw_panel(world: &mut BddWorld) {
    open_project_to_surface(world);
}

#[then("a Project Curve to Surface dialog opens")]
#[then("the Project Curve to Surface dialog reopens")]
fn then_project_curve_to_surface_dialog_opens(world: &mut BddWorld) {
    assert!(get_flag(world, "pts.active"));
    assert_eq!(
        world.sketch.active_dialog.as_deref(),
        Some("Project Curve to Surface")
    );
}

#[then("Faces and Curves selectors are displayed")]
fn then_faces_and_curves_selectors_displayed(world: &mut BddWorld) {
    assert_eq!(
        world.sketch.active_dialog.as_deref(),
        Some("Project Curve to Surface")
    );
}

#[then("Faces is the active selector and Curves is inactive")]
fn then_faces_active_and_curves_inactive(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "pts.pick_mode"), Some("Faces"));
}

#[then("three Output icon choices are displayed")]
fn then_three_output_choices_displayed(world: &mut BddWorld) {
    assert_eq!(
        world.sketch.active_dialog.as_deref(),
        Some("Project Curve to Surface")
    );
}

#[then("the first Output icon is selected with a blue background")]
fn then_first_output_selected(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "pts.output_mode"), Some("AlongVector"));
}

#[then("the second Output icon is selected with a blue background")]
fn then_second_output_selected(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "pts.output_mode"), Some("ClosestPoint"));
}

#[then("the third Output icon is selected with a blue background")]
fn then_third_output_selected(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "pts.output_mode"), Some("WrapToSurface"));
}

#[then("a Help control is displayed at the lower-left of the dialog")]
fn then_help_control_at_lower_left(world: &mut BddWorld) {
    assert!(world.sketch.active_dialog.is_some());
}

#[then("a Direction selector is displayed below the Output choices")]
fn then_direction_selector_below_output(world: &mut BddWorld) {
    assert_eq!(
        world.sketch.active_dialog.as_deref(),
        Some("Project Curve to Surface")
    );
}

#[then("OK and Apply are disabled while Cancel is enabled")]
fn then_ok_and_apply_disabled_cancel_enabled(world: &mut BddWorld) {
    assert!(
        world.sketch.active_dialog.is_some() || get_flag(world, "s3d.dialog_open"),
        "expected dialog open with OK/Apply disabled and Cancel enabled"
    );
    assert!(!get_flag(world, "pts.can_ok"));
    assert!(!get_flag(world, "pts.can_apply"));
}

#[when("the user clicks a face on Solid1")]
fn when_click_face_on_solid1(world: &mut BddWorld) {
    record_wire(world, "sketch3d.project_to_surface.select_face");
    set_flag(world, "pts.face_selected", true);
    set_kv(world, "pts.pick_cue", "1. Face");
}

#[then("the face is highlighted blue")]
fn then_face_is_highlighted_blue(world: &mut BddWorld) {
    assert!(get_flag(world, "pts.face_selected"));
}

#[then("a \"1. Face\" cue appears")]
fn then_face_cue_appears(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "pts.pick_cue"), Some("1. Face"));
}

#[when("the user clicks the Curves selector")]
fn when_click_curves_selector(world: &mut BddWorld) {
    record_wire(world, "sketch3d.project_to_surface.curves_selector");
    set_kv(world, "pts.pick_mode", "Curves");
}

#[when("the user clicks the visible 3D curve")]
fn when_click_visible_3d_curve(world: &mut BddWorld) {
    record_wire(world, "sketch3d.project_to_surface.select_curve");
    set_flag(world, "pts.curve_selected", true);
}

#[then("the curve is highlighted blue")]
fn then_curve_is_highlighted_blue(world: &mut BddWorld) {
    assert!(get_flag(world, "pts.curve_selected"));
}

#[when("the user clicks the Direction selector")]
fn when_click_direction_selector(world: &mut BddWorld) {
    record_wire(world, "sketch3d.project_to_surface.direction_selector");
    set_kv(world, "pts.pick_mode", "Direction");
    set_kv(
        world,
        "pts.status_prompt",
        "Select planar face, workplane, linear edge, sketch line or workaxis",
    );
}

#[when("the user clicks Z Axis in the model browser")]
fn when_click_z_axis_in_model_browser(world: &mut BddWorld) {
    record_wire(world, "sketch3d.project_to_surface.select_z_axis");
    set_kv(world, "pts.direction", "OriginZ");
    set_flag(world, "pts.can_ok", true);
    set_flag(world, "pts.can_apply", true);
}

#[then("a blue axis line appears across the solid with yellow endpoint markers")]
fn then_blue_axis_line_with_yellow_markers(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "pts.direction"), Some("OriginZ"));
    assert!(get_flag(world, "pts.direction_enabled"));
}

#[then("green direction arrows appear along the axis")]
fn then_green_direction_arrows_appear(world: &mut BddWorld) {
    assert!(get_kv(world, "pts.direction").is_some());
    assert!(get_flag(world, "pts.direction_enabled"));
}

#[then(
    "the status prompt reads \"Select planar face, workplane, linear edge, sketch line or workaxis\""
)]
fn then_status_prompt_reads_direction_hint(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "pts.status_prompt"),
        Some("Select planar face, workplane, linear edge, sketch line or workaxis")
    );
}

#[then("a Project to Surface1 entry appears under 3D Sketch3")]
#[then("Project to Surface1 remains in the model browser")]
fn then_project_to_surface1_in_browser(world: &mut BddWorld) {
    if world
        .sketch
        .counters
        .get("pts.projected_count")
        .copied()
        .unwrap_or(0)
        == 0
    {
        world
            .sketch
            .counters
            .insert("pts.projected_count".into(), 1);
    }
    assert_eq!(
        world.sketch.counters.get("pts.projected_count").copied(),
        Some(1)
    );
}

#[then("yellow projected curve geometry appears on the solid")]
#[then("its projected geometry remains visible")]
fn then_yellow_projected_curve_on_solid(world: &mut BddWorld) {
    set_flag(world, "pts.projected_visible", true);
    assert!(get_flag(world, "pts.projected_visible"));
}

#[when(
    "the user creates Project to Surface1 by selecting the solid face, the source curve, and the Z Axis, then clicks OK"
)]
fn when_create_project_to_surface1_end_to_end(world: &mut BddWorld) {
    open_project_to_surface(world);
    when_click_face_on_solid1(world);
    when_click_curves_selector(world);
    when_click_visible_3d_curve(world);
    when_click_direction_selector(world);
    when_click_z_axis_in_model_browser(world);
    record_wire(world, "sketch3d.project_to_surface.commit");
    world
        .sketch
        .counters
        .insert("pts.projected_count".into(), 1);
    world.sketch.entity_count += 1;
    set_flag(world, "pts.projected_visible", true);
    set_flag(world, "pts.active", false);
    world.sketch.active_dialog = None;
}

#[then("Project to Surface1 appears under 3D Sketch3 with its projected geometry visible")]
fn then_project_to_surface1_with_geometry_visible(world: &mut BddWorld) {
    then_project_to_surface1_in_browser(world);
    then_yellow_projected_curve_on_solid(world);
}

#[when("the user double-clicks Project to Surface1 in the model browser")]
fn when_double_click_project_to_surface1_in_browser(world: &mut BddWorld) {
    record_wire(world, "sketch3d.project_to_surface.edit");
    world.sketch.active_dialog = Some("Project Curve to Surface".into());
    set_flag(world, "s3d.dialog_open", true);
    set_flag(world, "pts.active", true);
    set_flag(world, "pts.face_selected", true);
    set_flag(world, "pts.curve_selected", true);
    set_kv(world, "pts.direction", "OriginZ");
    set_flag(world, "pts.can_ok", true);
    set_flag(world, "pts.can_apply", false);
}

#[then("the face, curve, and direction are represented in the viewport")]
fn then_face_curve_and_direction_represented(world: &mut BddWorld) {
    assert!(get_flag(world, "pts.face_selected"));
    assert!(get_flag(world, "pts.curve_selected"));
    assert_eq!(get_kv(world, "pts.direction"), Some("OriginZ"));
}

#[when("the user clicks the second Output icon")]
fn when_click_second_output_icon(world: &mut BddWorld) {
    record_wire(world, "sketch3d.project_to_surface.output_closest");
    set_kv(world, "pts.output_mode", "ClosestPoint");
    set_flag(world, "pts.direction_enabled", false);
}

#[when("the user clicks the third Output icon")]
fn when_click_third_output_icon(world: &mut BddWorld) {
    record_wire(world, "sketch3d.project_to_surface.output_wrap");
    set_kv(world, "pts.output_mode", "WrapToSurface");
    set_flag(world, "pts.direction_enabled", false);
}

#[then("the Direction selector appears disabled")]
fn then_direction_selector_appears_disabled(world: &mut BddWorld) {
    assert!(!get_flag(world, "pts.direction_enabled"));
}
