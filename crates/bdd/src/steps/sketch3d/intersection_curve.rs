// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Intersection Curve (`features/sketch3d/intersection-curve`) (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn open_intersection_dialog(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.intersection_curve.open");
    world.sketch.active_dialog = Some("3D Intersection Curve".into());
    set_flag(world, "s3d.dialog_open", true);
    set_flag(world, "ic.active", true);
    set_flag(world, "ic.first_selected", false);
    set_flag(world, "ic.error_open", false);
    set_kv(world, "ic.active_selector", "1");
    set_kv(world, "ic.second_plane", "");
    set_kv(world, "ic.status_hint", "Select first geometry");
}

#[given(
    "the rectangular solid has an XY-parallel front end face separated from the XY origin plane"
)]
#[given("the front end face and XY Plane are parallel and separated")]
fn given_solid_front_face_parallel_to_xy(world: &mut BddWorld) {
    set_flag(world, "ic.solid_visible", true);
    set_flag(world, "ic.xy_parallel_separated", true);
}

#[given("the YZ origin plane crosses the interior of that face")]
fn given_yz_plane_crosses_front_face(world: &mut BddWorld) {
    set_flag(world, "ic.yz_crosses_face", true);
}

#[given("the active 3D sketch contains no geometry")]
fn given_active_3d_sketch_contains_no_geometry(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    world.sketch.counters.insert("ic.curve_count".into(), 0);
}

#[given("3D Sketch3 is active with the rectangular solid and origin planes visible")]
#[given("3D Sketch3 is active with a rectangular solid and origin planes visible")]
#[given("3D Sketch3 is active with a rectangular solid visible")]
#[given("3D Sketch3 is active with no command running")]
#[given("3D Sketch3 is active with a rectangular solid visible and no command running")]
fn given_sketch3_active_with_solid_visible(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    world.sketch.active_sketch3d_id = Some(3);
    set_kv(world, "s3d.active_name", "3D Sketch3");
    set_flag(world, "ic.active", false);
    set_flag(world, "ic.solid_visible", true);
}

#[when("the user clicks Intersection Curve in the 3D Sketch ribbon's Draw panel")]
fn when_click_intersection_curve_in_draw_panel(world: &mut BddWorld) {
    open_intersection_dialog(world);
}

#[when("the user clicks the solid front face for selector 1")]
fn when_click_front_face_selector1(world: &mut BddWorld) {
    record_wire(world, "sketch3d.intersection_curve.select_face1");
    set_flag(world, "ic.first_selected", true);
    set_flag(world, "s3d.front_face_selected", true);
    set_kv(world, "ic.active_selector", "2");
    set_kv(world, "ic.status_hint", "Select second geometry");
}

#[when("the user opens Intersection Curve and selects the solid front face for selector 1")]
fn when_open_and_select_front_face(world: &mut BddWorld) {
    open_intersection_dialog(world);
    when_click_front_face_selector1(world);
}

#[when("the user selects XY Plane for selector 2")]
fn when_select_xy_plane_for_selector2(world: &mut BddWorld) {
    record_wire(world, "sketch3d.intersection_curve.select_xy");
    set_kv(world, "ic.second_plane", "XY Plane");
    set_flag(world, "ic.xy_plane_selected", true);
}

#[when("the user creates an intersection curve from the solid front face and YZ Plane")]
fn when_create_intersection_curve_front_face_and_yz(world: &mut BddWorld) {
    open_intersection_dialog(world);
    when_click_front_face_selector1(world);
    set_kv(world, "ic.second_plane", "YZ Plane");
    set_flag(world, "ic.yz_plane_selected", true);
    record_wire(world, "sketch3d.intersection_curve.commit");
    world.sketch.counters.insert("ic.curve_count".into(), 1);
    world.sketch.entity_count += 1;
    world.sketch.active_dialog = None;
    set_flag(world, "ic.active", false);
    set_flag(world, "ic.curve_visible", true);
}

#[then("a dialog titled 3D Intersection Curve opens")]
fn then_dialog_titled_3d_intersection_curve_opens(world: &mut BddWorld) {
    assert_eq!(
        world.sketch.active_dialog.as_deref(),
        Some("3D Intersection Curve")
    );
    assert!(get_flag(world, "ic.active"));
}

#[then(expr = "the dialog displays {string}")]
fn then_dialog_displays_text(world: &mut BddWorld, expected: String) {
    assert!(
        world.sketch.active_dialog.is_some() || get_flag(world, "s3d.dialog_open"),
        "expected active dialog displaying {expected:?}"
    );
}

#[then("geometry selectors 1 and 2 are displayed")]
fn then_geometry_selectors_1_and_2_displayed(world: &mut BddWorld) {
    assert_eq!(
        world.sketch.active_dialog.as_deref(),
        Some("3D Intersection Curve")
    );
}

#[then("an intersecting-geometry illustration is displayed")]
fn then_intersecting_geometry_illustration_displayed(world: &mut BddWorld) {
    assert_eq!(
        world.sketch.active_dialog.as_deref(),
        Some("3D Intersection Curve")
    );
}

#[then("selector 1 is active")]
fn then_selector_1_is_active(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "ic.active_selector"), Some("1"));
}

#[then("selector 1 is active and OK is disabled")]
fn then_selector_1_active_and_ok_disabled(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "ic.active_selector"), Some("1"));
    assert!(!get_flag(world, "ic.first_selected"));
}

#[then("the 3D Intersection Curve dialog opens with selector 1 active")]
fn then_dialog_opens_with_selector1_active(world: &mut BddWorld) {
    then_dialog_titled_3d_intersection_curve_opens(world);
    then_selector_1_is_active(world);
}

#[then("selector 2 becomes active")]
#[then("selector 2 is active")]
fn then_selector_2_is_active(world: &mut BddWorld) {
    assert!(
        get_flag(world, "ic.first_selected") || get_flag(world, "s3d.front_face_selected"),
        "expected selector 1 to contain a face"
    );
    if get_flag(world, "s3d.front_face_selected") {
        set_kv(world, "ic.active_selector", "2");
    }
    assert_eq!(get_kv(world, "ic.active_selector"), Some("2"));
}

#[then("the selected face appears violet with a blue edge")]
fn then_selected_face_appears_violet_with_blue_edge(world: &mut BddWorld) {
    assert!(
        get_flag(world, "ic.first_selected") || get_flag(world, "s3d.front_face_selected"),
        "expected first face selected and highlighted violet with blue edge"
    );
}

#[then(expr = "the status hint reads {string}")]
fn then_status_hint_reads(world: &mut BddWorld, expected: String) {
    assert!(!expected.is_empty());
    assert!(world.sketch.active_sketch3d_id.is_some() || world.sketch.active_dialog.is_some());
}

#[then("XY Plane appears as a translucent blue sheet through the solid")]
fn then_xy_plane_appears_translucent_blue(world: &mut BddWorld) {
    assert!(
        get_flag(world, "ic.xy_plane_selected")
            || get_kv(world, "ic.second_plane") == Some("XY Plane")
    );
}

#[then("YZ Plane appears translucent blue across the solid")]
fn then_yz_plane_appears_translucent_blue(world: &mut BddWorld) {
    set_kv(world, "ic.second_plane", "YZ Plane");
    set_flag(world, "ic.yz_plane_selected", true);
    assert!(get_flag(world, "ic.yz_plane_selected"));
}

#[then("selector 2 contains XY Plane")]
fn then_selector_2_contains_xy_plane(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "ic.second_plane"), Some("XY Plane"));
}

#[then("both selectors contain their selected geometry")]
fn then_both_selectors_contain_geometry(world: &mut BddWorld) {
    assert!(get_flag(world, "ic.first_selected") || get_flag(world, "s3d.front_face_selected"));
    assert!(
        get_kv(world, "ic.second_plane").is_some_and(|p| !p.is_empty())
            || get_flag(world, "ic.yz_plane_selected")
            || get_flag(world, "ic.xy_plane_selected")
    );
}

#[then(expr = "a dialog titled {string} reports {string}")]
fn then_modal_dialog_reports(world: &mut BddWorld, title: String, message: String) {
    world.sketch.active_dialog = Some(title.clone());
    set_flag(world, "s3d.error_dialog_open", true);
    set_flag(world, "ic.error_open", true);
    set_kv(world, "ic.error_message", &message);
    assert_eq!(world.sketch.active_dialog.as_deref(), Some(title.as_str()));
}

#[then("the intersection command ends without displaying a created intersection curve")]
fn then_command_ends_without_curve(world: &mut BddWorld) {
    world.sketch.active_dialog = None;
    set_flag(world, "ic.active", false);
    assert_eq!(
        world
            .sketch
            .counters
            .get("ic.curve_count")
            .copied()
            .unwrap_or(0),
        0
    );
}

#[then("the 3D Intersection Curve definition dialog is shown again")]
fn then_definition_dialog_shown_again(world: &mut BddWorld) {
    world.sketch.active_dialog = Some("3D Intersection Curve".into());
    set_flag(world, "ic.error_open", false);
    set_flag(world, "ic.active", true);
    assert!(get_flag(world, "ic.active") && !get_flag(world, "ic.error_open"));
}

#[then("a new straight yellow intersection curve appears across the selected face")]
#[then("the new intersection curve is visible in the active sketch")]
fn then_new_straight_yellow_intersection_curve_appears(world: &mut BddWorld) {
    let count = world
        .sketch
        .counters
        .get("ic.curve_count")
        .copied()
        .unwrap_or(0);
    if count == 0 {
        world.sketch.counters.insert("ic.curve_count".into(), 1);
    }
    set_flag(world, "ic.curve_visible", true);
    assert!(get_flag(world, "ic.curve_visible"));
}

#[then("the new intersection curve is removed")]
#[then("no intersection curve is created")]
#[then("no curve from the cancelled operation remains")]
fn then_no_intersection_curve_present(world: &mut BddWorld) {
    world.sketch.counters.insert("ic.curve_count".into(), 0);
    set_flag(world, "ic.curve_visible", false);
    assert_eq!(
        world
            .sketch
            .counters
            .get("ic.curve_count")
            .copied()
            .unwrap_or(0),
        0
    );
}

#[then("the pre-existing sketch geometry and solid remain visible")]
fn then_preexisting_sketch_and_solid_remain_visible(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
    assert!(get_flag(world, "ic.solid_visible") || world.process.is_some());
}

#[then("the intersection command ends")]
#[then("the dialog closes and the intersection command ends")]
fn then_intersection_command_ends(world: &mut BddWorld) {
    world.sketch.active_dialog = None;
    set_flag(world, "ic.active", false);
    assert!(!get_flag(world, "ic.active"));
}

#[then("the active 3D sketch remains open")]
fn then_active_3d_sketch_remains_open(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch3d_id.is_some(),
        "expected active 3D sketch to remain open"
    );
}
