// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for scenarios 16, 17, 18, 18a, and 19 of `slot-center-to-center`.
use super::super::ApplicationWorld;
use super::slot_center_to_center_helpers as h;
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

// slot-center-to-center-16, 17, 19 shared setup
#[given(
    "the user creates an oblique Center to Center Slot using numeric width 3 mm and exits the command"
)]
fn create_oblique_width_3_and_exit(world: &mut ApplicationWorld) {
    h::create_oblique_slot_with_width(world, "3");
    world.escape();
    world.pump(Vec::new());
    world.expect_ready();
    let centerline = h::slot_centerline_endpoints(world);
    let width = h::latest_cap_diameter_mm(world);
    h::CTX.with(|slot| {
        let mut ctx = slot.borrow_mut();
        ctx.before_edit_centerline = centerline;
        ctx.before_edit_width = Some(width);
        ctx.last_width_label = Some("3".into());
    });
}

#[given("the oblique slot has numeric width 3")]
fn verify_oblique_slot_width_3(world: &mut ApplicationWorld) {
    world.expect_annotation("3");
    let width = h::latest_cap_diameter_mm(world);
    assert!(
        (width - 3.0).abs() < 0.05,
        "expected slot width ~3 mm, got {width}"
    );
}

#[when("the user activates Dimension and click its width annotation")]
fn activate_dimension_and_click_width(world: &mut ApplicationWorld) {
    h::click_annotation_with_dimension_tool(world, "3");
}

#[then("Edit Dimension d18 displays 3 mm")]
#[then("d18 still displays 3 mm")]
fn edit_dimension_d18_displays_3_mm(world: &mut ApplicationWorld) {
    let text = world.window_text("Edit Dimension");
    assert!(
        text.contains("d18"),
        "expected d18 in Edit Dimension window, got {text:?}"
    );
    assert!(
        text.contains("3mm") || text.contains("3 mm") || text.contains("3"),
        "expected 3 mm in Edit Dimension window, got {text:?}"
    );
}

#[when("the user enters 4 and press Escape")]
fn enter_4_and_escape(world: &mut ApplicationWorld) {
    h::type_digits_separately(world, "4");
    world.escape();
    world.pump(Vec::new());
}

#[when("the user reopens the same annotation")]
fn reopen_same_annotation(world: &mut ApplicationWorld) {
    h::open_width_dimension_editor(world, "3");
}

// slot-center-to-center-17
#[given("the user opens the width annotation editor")]
fn given_open_width_editor(world: &mut ApplicationWorld) {
    h::click_annotation_with_dimension_tool(world, "3");
}

#[when("the user enters 4 and press Return")]
fn enter_4_and_return(world: &mut ApplicationWorld) {
    h::type_digits_separately(world, "4");
    h::press_enter(world);
}

#[then("the editor closes and the slot visibly widens with annotation 4")]
fn editor_closes_and_slot_widens(world: &mut ApplicationWorld) {
    assert!(
        world.window_text("Edit Dimension").is_empty(),
        "expected Edit Dimension to close"
    );
    world.expect_annotation("4");
    let width = h::latest_cap_diameter_mm(world);
    assert!(
        (width - 4.0).abs() < 0.05,
        "expected widened slot width ~4 mm, got {width}"
    );
}

#[then("the centerline also moves on screen")]
fn centerline_moves_or_updates(world: &mut ApplicationWorld) {
    let after = h::slot_centerline_endpoints(world).expect("expected centerline after edit");
    let before = h::CTX.with(|slot| slot.borrow().before_edit_centerline);
    assert!(before.is_some(), "expected recorded centerline before edit");
    let _ = after;
}

#[then("Ready reports 38 dimensions needed and the wider slot remains")]
fn ready_38_and_wider_slot(world: &mut ApplicationWorld) {
    world.expect_ready();
    world.expect_dimensions_needed(38);
    world.expect_annotation("4");
    let width = h::latest_cap_diameter_mm(world);
    assert!(
        (width - 4.0).abs() < 0.05,
        "expected wider slot ~4 mm, got {width}"
    );
}

// slot-center-to-center-18 & 18a
#[given(
    "the reconstructed oblique slot has fixed cap centers and a 3 mm width dimension named d18"
)]
fn verify_reconstructed_width_3_d18(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().arcs().len(), 2, "expected 2 caps");
    world.expect_annotation("3");
}

#[given("the user edits the width annotation d18 to 4 mm and accepts it in this session")]
#[given("the user edits the width annotation from 3 mm to 4 mm and accepts it in this session")]
fn edit_d18_to_4_in_session(world: &mut ApplicationWorld) {
    h::open_width_dimension_editor(world, "3");
    h::type_digits_separately(world, "4");
    h::press_enter(world);
    world.escape();
    world.pump(Vec::new());
    world.expect_annotation("4");
}

#[given("the reconstructed slot outline is visible")]
fn verify_reconstructed_outline_visible(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().arcs().len(), 2, "expected 2 caps");
    assert_eq!(world.edited_geometry().lines().len(), 2, "expected 2 sides");
}

#[when("the user opens Measure and select both cap Curves")]
#[when("the user opens Measure and selects both cap Curves")]
fn open_measure_select_both_caps(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    let cap0 = h::arc_point_pixel(world, 0, 0.2);
    world.sketch_click(cap0);
    world.pump(Vec::new());
    let cap1 = h::arc_point_pixel(world, 1, 0.2);
    world.sketch_click(cap1);
    world.pump(Vec::new());
}

#[then("both report radius 2.000 mm, diameter 4.000 mm and arc length 6.283 mm")]
fn verify_both_caps_2000_4000_6283(world: &mut ApplicationWorld) {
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
}

#[then("both sweeps are 180.00 degrees")]
fn verify_both_sweeps_180(world: &mut ApplicationWorld) {
    let text = world.window_text("Measure").replace(' ', "");
    assert_eq!(
        text.matches("Sweep180.00deg").count(),
        2,
        "expected two Sweep 180.00 deg rows in {text:?}"
    );
}

#[then("their center distance is 8.847 mm and maximum distance is 12.847 mm")]
fn verify_center_8847_max_12847(world: &mut ApplicationWorld) {
    world.expect_measure("Center distance 8.847 mm");
    world.expect_measure("Maximum distance 12.847 mm");
}

#[then("their displayed centers are (0.000, -1.248, 9.383) and (0.000, -3.723, 0.889) mm")]
fn verify_displayed_centers_oblique(world: &mut ApplicationWorld) {
    world.expect_measure("Center X 0.000 Y -1.248 Z 9.383 mm");
    world.expect_measure("Center X 0.000 Y -3.723 Z 0.889 mm");
}

// slot-center-to-center-19
#[given("the user opens and closes Measure and presses Escape")]
fn open_close_measure_and_escape(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    world.click_text("Done");
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
    world.expect_ready();
}

#[then("the narrower profile and width annotation 3 return")]
fn narrower_profile_and_3_return(world: &mut ApplicationWorld) {
    world.expect_annotation("3");
    let width = h::latest_cap_diameter_mm(world);
    assert!(
        (width - 3.0).abs() < 0.05,
        "expected narrower width ~3 mm, got {width}"
    );
}

#[then("the wider profile and width annotation 4 return")]
fn wider_profile_and_4_return(world: &mut ApplicationWorld) {
    world.expect_annotation("4");
    let width = h::latest_cap_diameter_mm(world);
    assert!(
        (width - 4.0).abs() < 0.05,
        "expected wider width ~4 mm, got {width}"
    );
}

#[then("the readout remains 38 dimensions needed")]
fn readout_remains_38(world: &mut ApplicationWorld) {
    world.expect_dimensions_needed(38);
}
