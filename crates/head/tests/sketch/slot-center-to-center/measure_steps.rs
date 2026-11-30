// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for scenarios 12, 13, 14, and 15 of `slot-center-to-center`.
use super::super::ApplicationWorld;
use super::slot_center_to_center_helpers as h;
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

fn create_origin_slot_10_0_4(world: &mut ApplicationWorld) {
    h::start_slot_tool(world);
    let origin = world.sketch_pixel_of([0.0, 0.0]);
    world.sketch_click(origin);
    world.expect_status("Select end center point");
    h::type_digits_separately(world, "10");
    h::press_tab(world);
    h::type_digits_separately(world, "0");
    h::press_enter(world);
    world.expect_status("Select point on slot");
    h::type_digits_separately(world, "4");
    h::press_enter(world);
    world.escape();
    world.pump(Vec::new());
}

// slot-center-to-center-12
#[given("Sketch1 is empty")]
fn sketch1_is_empty(world: &mut ApplicationWorld) {
    let g = world.edited_geometry();
    assert!(g.lines().is_empty(), "expected no lines in empty Sketch1");
    assert!(g.arcs().is_empty(), "expected no arcs in empty Sketch1");
}

#[when("the user chooses Center to Center Slot and click the origin")]
fn choose_slot_and_click_origin(world: &mut ApplicationWorld) {
    h::start_slot_tool(world);
    let origin = world.sketch_pixel_of([0.0, 0.0]);
    world.sketch_click(origin);
    world.expect_status("Select end center point");
}

#[when("the user enters length 10, press Tab, enter angle 0, and press Return")]
fn enter_length_10_angle_0(world: &mut ApplicationWorld) {
    h::type_digits_separately(world, "10");
    h::press_tab(world);
    h::type_digits_separately(world, "0");
    h::press_enter(world);
    world.expect_status("Select point on slot");
}

#[when("the user enters width 4 and press Return, then Escape")]
fn enter_width_4_and_escape(world: &mut ApplicationWorld) {
    h::type_digits_separately(world, "4");
    h::press_enter(world);
    world.escape();
    world.pump(Vec::new());
}

#[then("the committed profile is visible and the status reads Fully Constrained")]
fn committed_and_fully_constrained(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().arcs().len(), 2, "expected 2 caps");
    assert_eq!(world.dimensions_needed(), 0, "expected 0 DOF");
    world.expect_status("Fully Constrained");
}

#[then("the slot is vertical in the recorded Right view")]
fn slot_vertical_in_right_view(world: &mut ApplicationWorld) {
    let [p0, p1] = h::slot_centerline_endpoints(world).expect("expected slot centerline");
    let px0 = world.sketch_pixel_of(p0);
    let px1 = world.sketch_pixel_of(p1);
    let dx = (px1[0] - px0[0]).abs();
    let dy = (px1[1] - px0[1]).abs();
    assert!(
        dy > dx,
        "expected vertical centerline on screen in Right view, got px0={px0:?} px1={px1:?}"
    );
}

#[when("the user measures both cap curves away from their midpoint snaps")]
fn measure_both_caps_away_from_midpoints(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    let cap0 = h::arc_point_pixel(world, 0, 0.2);
    world.sketch_click(cap0);
    world.pump(Vec::new());
    let cap1 = h::arc_point_pixel(world, 1, 0.2);
    world.sketch_click(cap1);
    world.pump(Vec::new());
}

#[then("both curves report radius 2 mm, diameter 4 mm, length 6.283 mm, and angle 180 degrees")]
fn verify_both_caps_2_4_6283_180(world: &mut ApplicationWorld) {
    world.expect_measure("Selection 1: Curve");
    world.expect_measure("Selection 2: Curve");
    let text = world.window_text("Measure").replace(' ', "");
    assert_eq!(
        text.matches("Radius2.000mm").count(),
        2,
        "expected two Radius 2.000 mm rows in {text:?}"
    );
    assert_eq!(
        text.matches("Diameter4.000mm").count(),
        2,
        "expected two Diameter 4.000 mm rows in {text:?}"
    );
    assert_eq!(
        text.matches("Length6.283mm").count(),
        2,
        "expected two Length 6.283 mm rows in {text:?}"
    );
    assert_eq!(
        text.matches("Sweep180.00deg").count(),
        2,
        "expected two Sweep 180.00 deg rows in {text:?}"
    );
}

#[then("their centers are (0, 0, 0) mm and (0, 10, 0) mm")]
fn verify_cap_centers_0_and_10(world: &mut ApplicationWorld) {
    world.expect_measure("Center X 0.000 Y 0.000 Z 0.000 mm");
    world.expect_measure("Center X 0.000 Y 10.000 Z 0.000 mm");
}

#[then("Center Distance and Minimum Distance are 10 mm and Maximum Distance is 14 mm")]
fn verify_distances_10_10_14(world: &mut ApplicationWorld) {
    world.expect_measure("Center distance 10.000 mm");
    world.expect_measure("Minimum distance 10.000 mm");
    world.expect_measure("Maximum distance 14.000 mm");
}

// slot-center-to-center-13
#[given(
    "the user creates a Center to Center Slot at the origin with center spacing 10 mm, angle 0 degrees and width 4 mm"
)]
fn given_origin_slot_10_0_4(world: &mut ApplicationWorld) {
    create_origin_slot_10_0_4(world);
}

#[given("the user exits the command and opens Measure on the isolated slot")]
fn given_exit_and_open_measure(world: &mut ApplicationWorld) {
    world.expect_ready();
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
}

fn lower_cap_index(world: &mut ApplicationWorld) -> usize {
    let geom = world.edited_geometry();
    geom.arcs()
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            let ca = geom.point(a.center).expect("a center").position[0];
            let cb = geom.point(b.center).expect("b center").position[0];
            ca.total_cmp(&cb)
        })
        .map(|(i, _)| i)
        .expect("expected lower cap arc")
}

#[when("the user clicks the lower cap at its middle point")]
fn click_lower_cap_midpoint(world: &mut ApplicationWorld) {
    let idx = lower_cap_index(world);
    let mid_px = h::arc_point_pixel(world, idx, 0.5);
    world.sketch_click(mid_px);
    world.pump(Vec::new());
}

#[then("Selection 1 is Middle Point with position (0, -2, 0) mm")]
fn verify_middle_point_0_neg2_0(world: &mut ApplicationWorld) {
    world.expect_measure("Selection 1: Middle Point");
    world.expect_measure("Position X 0.000 Y -2.000 Z 0.000 mm");
}

#[when("the user clicks empty canvas and then select the cap away from its middle point")]
fn click_empty_then_cap_curve(world: &mut ApplicationWorld) {
    world.sketch_click([500, 300]);
    world.pump(Vec::new());
    let idx = lower_cap_index(world);
    let curve_px = h::arc_point_pixel(world, idx, 0.2);
    world.sketch_click(curve_px);
    world.pump(Vec::new());
}

#[then("Selection 1 is Curve and its radius and diameter are displayed")]
fn verify_curve_radius_diameter(world: &mut ApplicationWorld) {
    world.expect_measure("Selection 1: Curve");
    world.expect_measure("Radius 2.000 mm");
    world.expect_measure("Diameter 4.000 mm");
}

// slot-center-to-center-14
#[when("the user enters 0 and press Return")]
fn enter_zero_and_return(world: &mut ApplicationWorld) {
    h::type_digits_separately(world, "0");
    h::press_enter(world);
}

#[then("the zero expression appears red and Select end center point remains active")]
fn zero_spacing_red_and_active(world: &mut ApplicationWorld) {
    world.expect_hud_value_invalid("0");
    world.expect_status("Select end center point");
}

#[then("no completed slot or modal warning appears")]
fn no_slot_or_warning(world: &mut ApplicationWorld) {
    assert!(
        world.edited_geometry().arcs().is_empty(),
        "expected no slot"
    );
    world.expect_no_text("Warning");
}

#[then("the pointer preview returns while end-center selection remains active")]
fn pointer_preview_returns_end_center_active(world: &mut ApplicationWorld) {
    world.hover(h::SECOND_CENTER);
    world.expect_status("Select end center point");
    let hud = world
        .state()
        .sketch_hud
        .expect("expected active HUD at end-center stage");
    assert!(
        !hud.fields[0].invalid,
        "expected invalid flag cleared after Escape"
    );
}

// slot-center-to-center-15
#[given(
    "the user starts Center to Center Slot, selects a start center and clicks the same requested screen position again"
)]
fn start_and_click_near_start_center(world: &mut ApplicationWorld) {
    h::start_slot_tool(world);
    world.sketch_click(h::FIRST_CENTER);
    world.sketch_click([h::FIRST_CENTER[0] + 2, h::FIRST_CENTER[1]]);
    world.hover(h::WIDTH_POINT);
}

#[given("the repeated-screen-position click has advanced to Select point on slot")]
fn verify_advanced_to_point_on_slot(world: &mut ApplicationWorld) {
    world.expect_status("Select point on slot");
}

#[then("the width expression remains red and Select point on slot remains active")]
fn zero_width_red_and_active(world: &mut ApplicationWorld) {
    world.expect_hud_value_invalid("0");
    world.expect_status("Select point on slot");
}

#[then("the numeric entry clears while the width stage remains active")]
fn numeric_entry_clears_width_active(world: &mut ApplicationWorld) {
    world.expect_status("Select point on slot");
    let hud = world
        .state()
        .sketch_hud
        .expect("expected active HUD at width stage");
    assert!(
        !hud.fields[0].invalid,
        "expected invalid zero width cleared after Escape"
    );
}

#[then("Ready returns with 34 dimensions needed and no new visible slot")]
fn ready_with_34_no_slot(world: &mut ApplicationWorld) {
    world.expect_ready();
    world.expect_dimensions_needed(34);
    assert!(
        world.edited_geometry().arcs().is_empty(),
        "expected no new slot"
    );
}
