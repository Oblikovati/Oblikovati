// SPDX-License-Identifier: GPL-2.0-only
//! Placement, cancel, HUD focus, numeric input, and lower-bowing steps for `slot-arc`.
use super::super::super::ApplicationWorld;
use super::helpers as h;
use cucumber::{given, then, when};
use oblikovati_model::sketch::PlanarConstraint;

// slot-arc-01
#[when("the user selects Slot Three Point Arc and its start, end, curvature and width points")]
fn select_slot_arc_four_points(world: &mut ApplicationWorld) {
    h::sync_baseline(world);
    h::start_arc_slot(world);
    world.sketch_click(h::START_PT);
    world.sketch_click(h::END_PT);
    world.sketch_click(h::UPPER_CURVE_PT);
    world.sketch_click(h::WIDTH_PT);
    world.hover(h::CLEAR_POINTER);
}

#[then("the curved band and caps and construction arc appear with tangent glyphs")]
fn curved_band_caps_construction_and_tangents(world: &mut ApplicationWorld) {
    h::assert_arc_slot_present(world);
    let geom = world.edited_geometry();
    let tangents = geom
        .constraints()
        .iter()
        .filter(|c| matches!(c.relation, PlanarConstraint::CircularTangent { .. }))
        .count();
    assert_eq!(tangents, 4, "expected 4 CircularTangent constraints");
}

#[then("the profile remains at Ready")]
fn profile_remains_at_ready(world: &mut ApplicationWorld) {
    world.expect_ready();
    h::assert_arc_slot_present(world);
}

// slot-arc-05, 16, 18, 19, 21, 22 shared setup
#[given(
    "the user starts Three Point Arc Slot, selects a start point, enters chord length 6 mm and direction 90 degrees, then enters center radius 4 mm"
)]
fn start_arc_slot_6_90_4(world: &mut ApplicationWorld) {
    h::start_numeric_to_width_stage(world);
}

#[given("the command is at width selection")]
#[given("the numeric endpoint and radius input have reached the width stage")]
fn command_at_width_selection(world: &mut ApplicationWorld) {
    world.expect_status("Select point on slot");
}

#[when("the user accepts width 2")]
fn accept_width_2(world: &mut ApplicationWorld) {
    h::type_digits_separately(world, "2");
    h::press_enter(world);
}

#[then("the completed profile appears and Select start of center arc returns")]
#[then("the curved profile appears and Select start of center arc returns")]
fn completed_profile_and_select_start_returns(world: &mut ApplicationWorld) {
    h::assert_arc_slot_present(world);
    world.expect_status("Select start of center arc");
}

// slot-arc-06
#[when("the user selects Slot Three Point Arc and click a start point")]
fn select_slot_arc_and_click_start(world: &mut ApplicationWorld) {
    h::sync_baseline(world);
    h::start_arc_slot(world);
    world.sketch_click(h::START_PT);
    world.hover(h::END_PT);
}

#[then("Select end of center arc appears with length and angle fields")]
fn select_end_with_length_and_angle(world: &mut ApplicationWorld) {
    world.expect_status("Select end of center arc");
    let hud = world
        .state()
        .sketch_hud
        .expect("expected active HUD at end-of-center-arc stage");
    assert_eq!(hud.fields.len(), 2, "expected length and angle HUD fields");
}

#[then("Ready returns without retained new slot or construction center arc")]
#[then("the partial input is discarded and Ready returns")]
fn ready_without_new_arc_slot(world: &mut ApplicationWorld) {
    world.expect_ready();
    h::assert_no_new_arc_slot(world);
}

// slot-arc-07, 09
#[given("the user starts Three Point Arc Slot and selects its start point")]
#[given("the user starts Three Point Arc Slot and selects the start of its center arc")]
fn given_start_arc_slot_and_select_start(world: &mut ApplicationWorld) {
    h::sync_baseline(world);
    h::start_arc_slot(world);
    world.sketch_click(h::START_PT);
    world.hover(h::END_PT);
    world.expect_status("Select end of center arc");
}

#[when("the user selects a distinct end point outside the dynamic input fields")]
#[when("the user clicks an endpoint on clear canvas outside the HUD")]
fn select_distinct_end_outside_hud(world: &mut ApplicationWorld) {
    world.sketch_click(h::END_PT);
    world.hover(h::UPPER_CURVE_PT);
}

#[then("the prompt changes to Select point on center arc")]
#[then("the prompt advances to Select point on center arc")]
fn prompt_select_point_on_center_arc(world: &mut ApplicationWorld) {
    world.expect_status("Select point on center arc");
}

// slot-arc-08
#[given("the user starts Three Point Arc Slot and selects distinct start and end points")]
fn start_arc_slot_distinct_start_end(world: &mut ApplicationWorld) {
    h::sync_baseline(world);
    h::start_arc_slot(world);
    world.sketch_click(h::START_PT);
    world.sketch_click(h::END_PT);
    world.expect_status("Select point on center arc");
}

#[when("the user selects a noncollinear point on the center arc")]
fn select_noncollinear_center_arc_point(world: &mut ApplicationWorld) {
    world.sketch_click(h::UPPER_CURVE_PT);
    world.hover(h::WIDTH_PT);
}

#[then("no new slot boundaries or construction center arc remain")]
fn no_new_slot_boundaries_remain(world: &mut ApplicationWorld) {
    h::assert_no_new_arc_slot(world);
}

// slot-arc-09
#[given(
    "the command is waiting for the end of the center arc with length and angle fields visible"
)]
fn waiting_for_end_with_hud(world: &mut ApplicationWorld) {
    world.hover(h::END_PT);
    world.expect_status("Select end of center arc");
    let hud = world
        .state()
        .sketch_hud
        .expect("expected active HUD with length and angle fields");
    assert_eq!(hud.fields.len(), 2, "expected 2 HUD fields");
}

#[when("the user clicks a location inside the angle field")]
fn click_inside_angle_field(world: &mut ApplicationWorld) {
    let hud = world
        .state()
        .sketch_hud
        .expect("expected active HUD before clicking angle field");
    let target = hud.fields[1].text.replace(' ', "");
    let inside_angle = world
        .frame
        .runs
        .iter()
        .find(|r| r.text.replace(' ', "") == target)
        .map(|r| super::super::super::diagnostics::pointer_pixels(r.center()))
        .unwrap_or_else(|| panic!("expected HUD angle run {target:?} in {:?}", world.text()));
    world.click(inside_angle);
    world.pump(Vec::new());
}

#[then("the angle value is selected and the endpoint prompt remains")]
fn angle_selected_and_prompt_remains(world: &mut ApplicationWorld) {
    world.expect_status("Select end of center arc");
    let hud = world
        .state()
        .sketch_hud
        .expect("expected HUD to remain visible after angle field click");
    assert!(
        hud.fields[1].active && hud.fields[1].selected,
        "expected angle field active and selected, got {:?}",
        hud.fields[1]
    );
}

// slot-arc-10
#[given("Three Point Arc Slot is active")]
fn three_point_arc_slot_active(world: &mut ApplicationWorld) {
    h::sync_baseline(world);
    h::start_arc_slot(world);
}

#[when("the user selects distinct center-arc endpoints and a curvature point")]
fn select_endpoints_and_curvature(world: &mut ApplicationWorld) {
    world.sketch_click(h::START_PT);
    world.sketch_click(h::END_PT);
    world.sketch_click(h::UPPER_CURVE_PT);
    world.hover(h::WIDTH_PT);
}

#[when("the user types 2 in the slot width field and press Enter")]
fn type_2_in_width_field_enter(world: &mut ApplicationWorld) {
    h::type_digits_separately(world, "2");
    h::press_enter(world);
}

#[then("a closed curved slot and a 2 width annotation appear")]
fn closed_curved_slot_and_2_annotation(world: &mut ApplicationWorld) {
    h::assert_arc_slot_present(world);
    world.expect_annotation("2");
}

#[then("the command requests the start of another center arc")]
#[then("Select start of center arc returns")]
fn select_start_of_center_arc_returns(world: &mut ApplicationWorld) {
    world.expect_status("Select start of center arc");
}

#[when("the user presses Escape and then Ctrl+Z")]
fn press_escape_and_then_ctrl_z(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.undo();
}

#[then("the newly created slot and width annotation are removed")]
fn newly_created_slot_removed(world: &mut ApplicationWorld) {
    h::assert_no_new_arc_slot(world);
}

#[then("the same slot and annotation return")]
fn same_slot_and_annotation_return(world: &mut ApplicationWorld) {
    h::assert_arc_slot_present(world);
    world.expect_annotation("2");
}

// slot-arc-14
#[when("the user types chord length 0 and press Return")]
fn type_chord_0_and_return(world: &mut ApplicationWorld) {
    h::type_digits_separately(world, "0");
    h::press_enter(world);
}

#[then("Select end of center arc remains active")]
fn select_end_remains_active(world: &mut ApplicationWorld) {
    world.expect_status("Select end of center arc");
}

#[then("the command has not advanced to curvature or committed a new profile")]
fn not_advanced_or_committed(world: &mut ApplicationWorld) {
    world.expect_status("Select end of center arc");
    h::assert_no_new_arc_slot(world);
}

// slot-arc-15
#[given(
    "the user starts Three Point Arc Slot, selects its start point and enters zero chord length"
)]
fn start_arc_slot_and_zero_chord(world: &mut ApplicationWorld) {
    given_start_arc_slot_and_select_start(world);
    type_chord_0_and_return(world);
}

#[given("the zero chord expression is rejected at the endpoint stage")]
fn zero_chord_rejected(world: &mut ApplicationWorld) {
    world.expect_hud_value_invalid("0");
    world.expect_status("Select end of center arc");
}

#[when("the user presses Ctrl+A, enter 6 and press Tab")]
fn ctrl_a_enter_6_tab(world: &mut ApplicationWorld) {
    h::press_ctrl_a(world);
    h::type_digits_separately(world, "6");
    h::press_tab(world);
}

#[then("the chord length is locked at 6 mm and direction is focused")]
fn chord_locked_6_direction_focused(world: &mut ApplicationWorld) {
    let hud = world
        .state()
        .sketch_hud
        .expect("expected active HUD after Tab");
    assert!(hud.fields[1].active, "expected angle field focused");
    assert!(hud.fields[0].locked, "expected chord field locked");
    assert!(
        hud.fields[0].text.contains("6.000"),
        "expected 6.000 in chord field, got {:?}",
        hud.fields[0].text
    );
}

#[then("Select point on center arc is active with a Radius input")]
fn point_on_center_arc_with_radius_input(world: &mut ApplicationWorld) {
    world.expect_status("Select point on center arc");
    let hud = world
        .state()
        .sketch_hud
        .expect("expected Radius HUD field at center-arc stage");
    assert_eq!(hud.fields.len(), 1, "expected 1 Radius HUD field");
}

#[when("the user types 4 and press Return")]
fn type_4_and_return(world: &mut ApplicationWorld) {
    h::type_digits_separately(world, "4");
    h::press_enter(world);
}

#[then("Select point on slot is active")]
fn select_point_on_slot_active(world: &mut ApplicationWorld) {
    world.expect_status("Select point on slot");
}

// slot-arc-16
#[then("the red zero remains and Select point on slot stays active")]
fn red_zero_remains_point_on_slot_active(world: &mut ApplicationWorld) {
    world.expect_hud_value_invalid("0");
    world.expect_status("Select point on slot");
}

#[when("the user presses Ctrl+A, replace width with 2 and press Return")]
fn ctrl_a_replace_width_2_return(world: &mut ApplicationWorld) {
    h::press_ctrl_a(world);
    h::type_digits_separately(world, "2");
    h::press_enter(world);
}

#[then("the contour remains and Ready returns")]
fn profile_remains_and_ready_returns(world: &mut ApplicationWorld) {
    world.expect_ready();
    h::assert_arc_slot_present(world);
}

// slot-arc-23
#[when("the user activates Three Point Arc Slot and selects start and end points")]
fn activate_arc_slot_select_start_end(world: &mut ApplicationWorld) {
    h::sync_baseline(world);
    h::start_arc_slot(world);
    world.sketch_click(h::START_PT);
    world.sketch_click(h::END_PT);
    world.expect_status("Select point on center arc");
}

#[when("the user selects a curvature point below their requested chord")]
fn select_lower_curvature_point(world: &mut ApplicationWorld) {
    world.sketch_click(h::LOWER_CURVE_PT);
    world.hover(h::LOWER_CURVE_PT);
    world.expect_status("Select point on slot");
}

#[when("the user types width 2 and press Return")]
fn type_width_2_and_return(world: &mut ApplicationWorld) {
    h::type_digits_separately(world, "2");
    h::press_enter(world);
}

#[then("a lower-bowing curved band with caps and a construction arc appears")]
fn lower_bowing_slot_appears(world: &mut ApplicationWorld) {
    h::assert_arc_slot_present(world);
    let geom = world.edited_geometry();
    let cl = geom
        .arcs()
        .iter()
        .rev()
        .find(|a| geom.is_construction(a.id).unwrap_or(false))
        .expect("expected construction center arc");
    let c = geom.point(cl.center).expect("center").position;
    let s = geom.point(cl.start).expect("start").position;
    let e = geom.point(cl.end).expect("end").position;
    let mid_y = (s[1] + e[1]) * 0.5;
    let r = (s[0] - c[0]).hypot(s[1] - c[1]);
    let a0 = (s[1] - c[1]).atan2(s[0] - c[0]);
    let a1 = (e[1] - c[1]).atan2(e[0] - c[0]);
    let mut sweep = a1 - a0;
    if cl.counter_clockwise {
        while sweep <= 0.0 {
            sweep += std::f64::consts::TAU;
        }
    } else {
        while sweep >= 0.0 {
            sweep -= std::f64::consts::TAU;
        }
    }
    let mid_arc_y = c[1] + r * (a0 + sweep * 0.5).sin();
    assert!(
        mid_arc_y < mid_y,
        "expected lower-bowing center arc (mid_arc_y={mid_arc_y} < chord_y={mid_y})"
    );
}
