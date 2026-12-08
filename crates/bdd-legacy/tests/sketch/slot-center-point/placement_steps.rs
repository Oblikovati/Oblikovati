// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for placement, cancel, numeric input, and Precise Input scenarios of `slot-center-point`.
use super::super::ApplicationWorld;
use super::slot_center_point_helpers as h;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{LineRelation, PlanarConstraint};

const TOOLBAR: &str = "Precise Input";

// slot-center-point-10
#[given("the user enables Precise Input, starts Center Point Slot and selects its center")]
fn enable_precise_start_center_slot(world: &mut ApplicationWorld) {
    h::sync_baseline(world);
    h::start_center_point_slot(world);
    if super::super::diagnostics::window_geometry(TOOLBAR).is_none() {
        world.open_precise_input();
    }
    world.sketch_click(h::CENTER_POINT);
    world.hover(h::SECOND_POINT);
}

#[given("Precise Input is visible")]
fn precise_input_visible(_world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(TOOLBAR).is_some(),
        "expected Precise Input toolbar to be visible"
    );
}

#[when("the user opens the toolbar options")]
fn open_toolbar_options(world: &mut ApplicationWorld) {
    let at = world
        .run_in_window(TOOLBAR, "...")
        .center()
        .map(|value| value as i32);
    world.click(at);
    world.pump(Vec::new());
}

#[then("Precise Input and its triad disappear")]
fn precise_input_and_triad_disappear(_world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(TOOLBAR).is_none(),
        "expected Precise Input toolbar to close"
    );
}

#[then("Select second point remains active with dynamic length and angle inputs")]
fn select_second_point_with_dynamic_inputs(world: &mut ApplicationWorld) {
    world.hover(h::SECOND_POINT);
    world.expect_status("Select second point");
    let hud = world
        .state()
        .sketch_hud
        .expect("expected active HUD fields at second-point stage");
    assert_eq!(hud.fields.len(), 2, "expected length and angle HUD fields");
}

// slot-center-point-01
#[when("the user chooses Center Point Slot and select its center, second point and width point")]
fn choose_and_place_center_point_slot(world: &mut ApplicationWorld) {
    h::sync_baseline(world);
    h::start_center_point_slot(world);
    world.sketch_click(h::CENTER_POINT);
    world.sketch_click(h::SECOND_POINT);
    world.sketch_click(h::WIDTH_POINT);
    world.hover(h::CLEAR_POINTER);
}

#[then("a slot with center construction geometry is committed")]
fn slot_with_center_construction_committed(world: &mut ApplicationWorld) {
    h::assert_slot_present(world);
    let geom = world.edited_geometry();
    let has_construction_line = geom
        .lines()
        .iter()
        .any(|line| geom.is_construction(line.id).unwrap_or(false));
    assert!(
        has_construction_line,
        "expected a construction centerline for Center Point Slot"
    );
    let has_midpoint = geom
        .constraints()
        .iter()
        .any(|c| matches!(c.relation, PlanarConstraint::Midpoint { .. }));
    assert!(has_midpoint, "expected midpoint constraint on centerline");
    let tangents = geom
        .constraints()
        .iter()
        .filter(|c| matches!(c.relation, PlanarConstraint::LineTangent { .. }))
        .count();
    let parallels = geom
        .constraints()
        .iter()
        .filter(|c| {
            matches!(
                c.relation,
                PlanarConstraint::Lines {
                    relation: LineRelation::Parallel,
                    ..
                }
            )
        })
        .count();
    assert_eq!(tangents, 4, "expected 4 tangent constraints");
    assert_eq!(parallels, 1, "expected 1 parallel constraint");
}

#[then("the slot and construction geometry remain")]
fn slot_and_construction_remain(world: &mut ApplicationWorld) {
    world.expect_ready();
    h::assert_slot_present(world);
}

// slot-center-point-06
#[when("the user selects Slot Center Point and click the center")]
fn select_slot_center_point_and_click_center(world: &mut ApplicationWorld) {
    h::sync_baseline(world);
    h::start_center_point_slot(world);
    world.sketch_click(h::CENTER_POINT);
    world.hover(h::SECOND_POINT);
}

// slot-center-point-07, 11, 12 shared setup
#[given("the user starts Center Point Slot and selects its center")]
fn given_start_center_point_slot_select_center(world: &mut ApplicationWorld) {
    h::sync_baseline(world);
    h::start_center_point_slot(world);
    world.sketch_click(h::CENTER_POINT);
    world.expect_status("Select second point");
}

#[given("the command requests the second point")]
fn command_requests_second_point(world: &mut ApplicationWorld) {
    world.expect_status("Select second point");
}

#[when("the user selects a distinct second point")]
fn select_distinct_second_point(world: &mut ApplicationWorld) {
    world.sketch_click(h::SECOND_POINT);
    world.hover(h::WIDTH_POINT);
}

#[then("the prompt changes to Select point on slot with one distance field")]
fn prompt_point_on_slot_one_field(world: &mut ApplicationWorld) {
    world.expect_status("Select point on slot");
    let hud = world
        .state()
        .sketch_hud
        .expect("expected active HUD field at point-on-slot stage");
    assert_eq!(hud.fields.len(), 1, "expected one distance HUD field");
}

#[then("the partial slot is discarded and Ready returns")]
fn partial_slot_discarded_and_ready(world: &mut ApplicationWorld) {
    world.expect_ready();
    h::assert_no_slot_present(world);
}

// slot-center-point-08
#[when("the user starts Center Point Slot and select the center and second point")]
fn start_center_slot_select_center_and_second(world: &mut ApplicationWorld) {
    h::sync_baseline(world);
    h::start_center_point_slot(world);
    world.sketch_click(h::CENTER_POINT);
    world.sketch_click(h::SECOND_POINT);
    world.hover(h::WIDTH_POINT);
}

#[then("the oblique slot and construction centerline are committed with annotation 4")]
fn oblique_slot_committed_with_4(world: &mut ApplicationWorld) {
    h::assert_slot_present(world);
    world.expect_annotation("4");
}

#[then("the slot, centerline, and annotation return")]
fn slot_centerline_and_annotation_return(world: &mut ApplicationWorld) {
    h::assert_slot_present(world);
    world.expect_annotation("4");
}

// slot-center-point-11
#[when("the user presses 1 and then 0 for the longitudinal value")]
fn press_1_and_0_longitudinal(world: &mut ApplicationWorld) {
    h::type_digits_separately(world, "10");
}

#[when("the user presses 0 for the angle and press Return")]
fn press_0_angle_and_return(world: &mut ApplicationWorld) {
    h::type_digits_separately(world, "0");
    h::press_enter(world);
    world.expect_status("Select point on slot");
}

#[then("the centered slot and construction centerline appear")]
fn centered_slot_and_centerline_appear(world: &mut ApplicationWorld) {
    h::assert_slot_present(world);
    world.expect_status("Select center");
}

// slot-center-point-12
#[when("the user types 0 and press Return")]
fn type_0_and_return(world: &mut ApplicationWorld) {
    h::type_digits_separately(world, "0");
    h::press_enter(world);
}

#[then("the longitudinal expression remains red and Select second point remains active")]
fn longitudinal_red_second_point_active(world: &mut ApplicationWorld) {
    world.expect_hud_value_invalid("0");
    world.expect_status("Select second point");
}

#[when("the user presses Ctrl+A, enter 3 and press Tab")]
fn ctrl_a_enter_3_tab(world: &mut ApplicationWorld) {
    h::press_ctrl_a(world);
    h::type_digits_separately(world, "3");
    h::press_tab(world);
}

#[then("the longitudinal value is locked at 3.000 mm and direction is focused")]
fn longitudinal_locked_3_direction_focused(world: &mut ApplicationWorld) {
    let hud = world
        .state()
        .sketch_hud
        .expect("expected active HUD after Tab");
    assert!(
        hud.fields[1].active,
        "expected angle field (index 1) focused"
    );
    assert!(
        hud.fields[0].locked,
        "expected longitudinal field to be locked"
    );
    assert!(
        hud.fields[0].text.contains("3.000"),
        "expected 3.000 in longitudinal field, got {:?}",
        hud.fields[0].text
    );
}

#[when("the user types direction 90 with separate keys and press Return")]
fn type_direction_90_and_return(world: &mut ApplicationWorld) {
    h::type_digits_separately(world, "90");
    h::press_enter(world);
}

#[then("the prompt advances to Select point on slot")]
fn prompt_advances_to_point_on_slot(world: &mut ApplicationWorld) {
    world.expect_status("Select point on slot");
}

// slot-center-point-13
#[given(
    "the user starts Center Point Slot, selects a center and enters longitudinal value 3 mm and direction 90 degrees"
)]
fn start_center_slot_3_90(world: &mut ApplicationWorld) {
    h::sync_baseline(world);
    h::start_center_point_slot(world);
    world.sketch_click(h::CENTER_POINT);
    world.expect_status("Select second point");
    h::type_digits_separately(world, "3");
    h::press_tab(world);
    h::type_digits_separately(world, "90");
    h::press_enter(world);
    world.expect_status("Select point on slot");
}

#[when("the user types width 0 and press Return")]
fn type_width_0_and_return(world: &mut ApplicationWorld) {
    h::type_digits_separately(world, "0");
    h::press_enter(world);
}

#[when("the user presses Ctrl+A, replace the width with 3 and press Return")]
fn ctrl_a_replace_width_3_return(world: &mut ApplicationWorld) {
    h::press_ctrl_a(world);
    h::type_digits_separately(world, "3");
    h::press_enter(world);
}

#[then("the slot appears and Select center is offered again")]
fn slot_appears_select_center_again(world: &mut ApplicationWorld) {
    h::assert_slot_present(world);
    world.expect_status("Select center");
}

#[then("its centerline is horizontal in the recorded Right view")]
fn centerline_horizontal_right_view(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    let cl = geom
        .lines()
        .iter()
        .rev()
        .find(|line| geom.is_construction(line.id).unwrap_or(false))
        .expect("expected construction centerline");
    let p0 = geom.point(cl.endpoints[0]).expect("p0").position;
    let p1 = geom.point(cl.endpoints[1]).expect("p1").position;
    assert!(
        (p1[0] - p0[0]).abs() < 1e-4 && (p1[1] - p0[1]).abs() > 0.1,
        "expected 90-degree centerline in YZ sketch plane (horizontal in Right view), got {p0:?} -> {p1:?}"
    );
}

#[then("the profile and construction centerline remain with two 3 annotations")]
fn profile_and_centerline_with_two_3s(world: &mut ApplicationWorld) {
    world.expect_ready();
    h::assert_slot_present(world);
    let count = world
        .frame
        .runs
        .iter()
        .filter(|r| super::super::diagnostics::annotation_run_matches(&r.text, "3"))
        .count();
    assert!(
        count >= 2,
        "expected at least two '3' annotations, got {count} in {:?}",
        world.text()
    );
}
