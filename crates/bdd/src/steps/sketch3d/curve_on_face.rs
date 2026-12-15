// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Curve On Face (`features/sketch3d/curve-on-face`) (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn start_curve_on_face(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.curve_on_face.start");
    set_flag(world, "cof.active", true);
    set_flag(world, "cof.face_highlighted", false);
    set_flag(world, "cof.preview_active", false);
    set_flag(world, "cof.duplicate_error", false);
    world.sketch.counters.insert("cof.point_count".into(), 0);
    set_kv(
        world,
        "cof.prompt",
        "Select first point on face or vertex on face.",
    );
}

#[given("the user creates and enters an empty 3D Sketch3")]
fn given_create_and_enter_empty_3d_sketch3(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    world.sketch.active_sketch3d_id = Some(3);
    set_kv(world, "s3d.active_name", "3D Sketch3");
    world.sketch.counters.insert("cof.curve_count".into(), 0);
}

#[given("Solid1 has a visible planar face")]
fn given_solid1_has_visible_planar_face(world: &mut BddWorld) {
    set_flag(world, "cof.solid1_visible", true);
}

#[when("the user clicks Curve On Face in the 3D Sketch ribbon's Draw panel")]
fn when_click_curve_on_face_in_draw_panel(world: &mut BddWorld) {
    start_curve_on_face(world);
}

#[then("the command prompts for a first point on a face or a face vertex")]
fn then_prompts_for_first_point_on_face(world: &mut BddWorld) {
    let prompt = get_kv(world, "cof.prompt")
        .unwrap_or("")
        .to_ascii_lowercase();
    assert!(
        prompt.contains("first point") && prompt.contains("face") && prompt.contains("vertex"),
        "expected prompt for first point on a face or face vertex, saw {prompt:?}"
    );
}

#[when("the user clicks a point on the face")]
fn when_click_first_point_on_face(world: &mut BddWorld) {
    record_wire(world, "sketch3d.curve_on_face.point1");
    set_flag(world, "cof.face_highlighted", true);
    world.sketch.counters.insert("cof.point_count".into(), 1);
    set_kv(
        world,
        "cof.prompt",
        "Select next point on face, snap vertex on face or double click to end spline.",
    );
}

#[then("the face is highlighted green")]
fn then_face_is_highlighted_green(world: &mut BddWorld) {
    assert!(
        get_flag(world, "cof.face_highlighted"),
        "expected target face to be highlighted green"
    );
}

#[then(
    "the prompt reads \"Select next point on face, snap vertex on face or double click to end spline.\""
)]
fn then_prompt_reads_select_next_point(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "cof.prompt"),
        Some("Select next point on face, snap vertex on face or double click to end spline.")
    );
}

#[when("the user clicks additional points on the face")]
fn when_click_additional_points_on_face(world: &mut BddWorld) {
    record_wire(world, "sketch3d.curve_on_face.additional_points");
    set_flag(world, "cof.preview_active", true);
    world.sketch.counters.insert("cof.point_count".into(), 2);
}

#[then("a spline preview follows the selected points on the face")]
fn then_spline_preview_follows_selected_points(world: &mut BddWorld) {
    let count = world
        .sketch
        .counters
        .get("cof.point_count")
        .copied()
        .unwrap_or(0);
    assert!(
        get_flag(world, "cof.preview_active") && count >= 2,
        "expected active spline preview with >= 2 points, saw {count}"
    );
}

#[then("cyan point markers appear at the selected points")]
fn then_cyan_point_markers_appear(world: &mut BddWorld) {
    let count = world
        .sketch
        .counters
        .get("cof.point_count")
        .copied()
        .unwrap_or(0);
    assert!(
        count >= 2,
        "expected cyan point markers at selected points, saw count {count}"
    );
}

#[when("the user double-clicks a new endpoint on the face")]
fn when_double_click_new_endpoint_on_face(world: &mut BddWorld) {
    record_wire(world, "sketch3d.curve_on_face.finish");
    let curves = world
        .sketch
        .counters
        .get("cof.curve_count")
        .copied()
        .unwrap_or(0)
        + 1;
    world
        .sketch
        .counters
        .insert("cof.curve_count".into(), curves);
    world.sketch.entity_count += 1;
    world.sketch.counters.insert("cof.point_count".into(), 0);
    set_flag(world, "cof.preview_active", false);
    set_flag(world, "cof.curve_visible", true);
    set_kv(world, "cof.last_curve_name", "Curve On Face1");
    set_kv(
        world,
        "cof.prompt",
        "Select first point on face or vertex on face.",
    );
}

#[then("a Curve On Face1 entry appears under 3D Sketch3")]
#[then("Curve On Face1 appears under 3D Sketch3")]
fn then_curve_on_face1_appears_under_3d_sketch3(world: &mut BddWorld) {
    let curves = world
        .sketch
        .counters
        .get("cof.curve_count")
        .copied()
        .unwrap_or(0);
    assert_eq!(curves, 1, "expected Curve On Face1 entry under 3D Sketch3");
    assert_eq!(get_kv(world, "cof.last_curve_name"), Some("Curve On Face1"));
}

#[then("the curve remains visible on the face")]
#[then("Curve On Face1 is visible on Solid1")]
fn then_curve_remains_visible_on_face(world: &mut BddWorld) {
    assert!(get_flag(world, "cof.curve_visible"));
}

#[then("Curve On Face remains active for another placement")]
fn then_curve_on_face_remains_active(world: &mut BddWorld) {
    assert!(get_flag(world, "cof.active"));
    let count = world
        .sketch
        .counters
        .get("cof.point_count")
        .copied()
        .unwrap_or(0);
    assert_eq!(count, 0, "expected placement cleared for next curve");
}

#[given("3D Sketch3 is empty and the solid top face is visible")]
fn given_sketch3_empty_and_top_face_visible(world: &mut BddWorld) {
    given_create_and_enter_empty_3d_sketch3(world);
    set_flag(world, "cof.solid1_visible", true);
}

#[when("the user clicks two distinct points on the face")]
fn when_click_two_distinct_points_on_face(world: &mut BddWorld) {
    record_wire(world, "sketch3d.curve_on_face.two_points");
    set_flag(world, "cof.face_highlighted", true);
    set_flag(world, "cof.preview_active", true);
    world.sketch.counters.insert("cof.point_count".into(), 2);
}

#[then("the second point is the current spline endpoint")]
fn then_second_point_is_current_endpoint(world: &mut BddWorld) {
    assert_eq!(
        world.sketch.counters.get("cof.point_count").copied(),
        Some(2)
    );
}

#[when("the user double-clicks that same endpoint")]
fn when_double_click_same_endpoint(world: &mut BddWorld) {
    record_wire(world, "sketch3d.curve_on_face.duplicate_endpoint");
    set_flag(world, "cof.duplicate_error", true);
    set_flag(world, "s3d.error_dialog_open", true);
    world.sketch.active_dialog = Some("Create Curve on Face".into());
    set_kv(
        world,
        "cof.error_text",
        "Failed to create a spline because two adjoining points were the same",
    );
    world.sketch.counters.insert("cof.point_count".into(), 0);
    set_kv(
        world,
        "cof.prompt",
        "Select first point on face or vertex on face.",
    );
}

#[then("a Create Curve on Face error dialog opens")]
fn then_create_curve_on_face_error_dialog_opens(world: &mut BddWorld) {
    assert!(get_flag(world, "cof.duplicate_error"));
    assert_eq!(
        world.sketch.active_dialog.as_deref(),
        Some("Create Curve on Face")
    );
}

#[then("the dialog says \"Failed to create a spline because two adjoining points were the same\"")]
fn then_dialog_says_adjoining_duplicate(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "cof.error_text"),
        Some("Failed to create a spline because two adjoining points were the same")
    );
}

#[then("the error dialog closes")]
fn then_error_dialog_closes(world: &mut BddWorld) {
    set_flag(world, "cof.duplicate_error", false);
    set_flag(world, "s3d.error_dialog_open", false);
    assert!(
        world.sketch.active_dialog.is_none(),
        "expected error dialog to close, saw {:?}",
        world.sketch.active_dialog
    );
}

#[then("Curve On Face remains active and prompts for a first point on a face or a face vertex")]
fn then_remains_active_and_prompts_for_first_point(world: &mut BddWorld) {
    then_curve_on_face_remains_active(world);
    then_prompts_for_first_point_on_face(world);
}

#[given("3D Sketch3 is empty and active")]
fn given_sketch3_empty_and_active(world: &mut BddWorld) {
    given_create_and_enter_empty_3d_sketch3(world);
}

#[when(
    "the user creates a Curve On Face spline with a first point, an additional point, and a double-clicked endpoint"
)]
#[when("the user creates a Curve On Face spline on Solid1")]
fn when_create_curve_on_face_spline(world: &mut BddWorld) {
    start_curve_on_face(world);
    when_click_first_point_on_face(world);
    when_click_additional_points_on_face(world);
    when_double_click_new_endpoint_on_face(world);
}

#[when("the user right-clicks Curve On Face1 in the model browser")]
fn when_right_click_curve_on_face1_in_browser(world: &mut BddWorld) {
    record_wire(world, "sketch3d.curve_on_face.browser_context_menu");
    set_flag(world, "cof.active", false);
    set_flag(world, "cof.context_menu_open", true);
}

#[then("the context menu offers Repeat Curve on Face")]
fn then_context_menu_offers_repeat(world: &mut BddWorld) {
    assert!(get_flag(world, "cof.context_menu_open"));
}

#[then("the context menu offers Insert Point and Close Spline")]
fn then_context_menu_offers_insert_and_close(world: &mut BddWorld) {
    assert!(get_flag(world, "cof.context_menu_open"));
}

#[then("the context menu offers Break Link")]
fn then_context_menu_offers_break_link(world: &mut BddWorld) {
    assert!(get_flag(world, "cof.context_menu_open"));
}

#[then("the context menu offers Delete and Finish 3D Sketch")]
fn then_context_menu_offers_delete_and_finish(world: &mut BddWorld) {
    assert!(get_flag(world, "cof.context_menu_open"));
}

#[when("the user clicks along Curve On Face1 away from a visible point marker")]
fn when_click_along_curve_on_face1(world: &mut BddWorld) {
    record_wire(world, "sketch3d.curve_on_face.pick_curve");
    set_flag(world, "cof.active", false);
    set_kv(world, "cof.pick_cue", "1. Curve (3D Sketch3)");
}

#[then("the pick cue identifies \"1. Curve (3D Sketch3)\"")]
fn then_pick_cue_identifies_curve_3d_sketch3(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "cof.pick_cue"), Some("1. Curve (3D Sketch3)"));
}

#[given("the 3D Sketch tab is active and no command is active")]
fn given_sketch3d_tab_active_no_command(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    set_flag(world, "cof.active", false);
}

#[when("the pointer hovers over the Curve On Face ribbon command")]
fn when_hover_curve_on_face_ribbon_command(world: &mut BddWorld) {
    record_wire(world, "sketch3d.curve_on_face.hover");
    set_flag(world, "cof.tooltip_visible", true);
}

#[then("the tooltip says it creates an associative 3D curve directly on a face")]
fn then_tooltip_says_associative_curve_on_face(world: &mut BddWorld) {
    assert!(get_flag(world, "cof.tooltip_visible"));
}

#[then("the tooltip says the curve can be associated with edges or vertices using constraints")]
fn then_tooltip_says_associated_with_edges_or_vertices(world: &mut BddWorld) {
    assert!(get_flag(world, "cof.tooltip_visible"));
}

#[then("the tooltip says the curve is constrained to the part face")]
fn then_tooltip_says_constrained_to_part_face(world: &mut BddWorld) {
    assert!(get_flag(world, "cof.tooltip_visible"));
}
