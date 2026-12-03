// SPDX-License-Identifier: GPL-2.0-only
//! `features/sketch/construction`: scenarios 06–10 (Measure, Fix, Undo/Redo, Save/Reopen, Ctrl+S).
use super::super::super::ApplicationWorld;
use super::helpers::*;
use crate::HeadWork;
use cucumber::{given, then, when};
use oblikovati_viewport::{ViewportKey, ViewportPhysicalKey};

// construction-06
#[then("Diameter is 12,000 mm and Radius is 6,000 mm")]
fn expect_12mm_diameter_and_radius(world: &mut ApplicationWorld) {
    world.expect_measure("Diameter 12.000 mm");
    world.expect_measure("Radius 6.000 mm");
}

#[then("Length is 37,699 mm and Angle is 360,00 deg")]
fn expect_12mm_length_and_angle(world: &mut ApplicationWorld) {
    world.expect_measure("Length 37.699 mm");
    world.expect_measure("Angle 360.00 deg");
    world.observed_rows = Some(world.window_text("Measure"));
}

#[when("the user close Measure and open the circle context menu away from constraint glyphs")]
fn close_measure_and_open_circle_menu(world: &mut ApplicationWorld) {
    world.click_text("Done");
    world.pump(Vec::new());
    open_circle_context_menu(world);
}

#[when("choose Construction")]
fn choose_construction_menu_item(world: &mut ApplicationWorld) {
    click_popup_label(world, "Construction");
}

#[when("the user press M with that curve selected")]
fn press_m_with_curve_selected(world: &mut ApplicationWorld) {
    let circle = first_circle_id(world);
    if selected_picks(world).is_empty() {
        let at = circle_circumference_pixel(world, 0.0);
        synthetic_click(world, at);
    }
    expect_only_entity_selected(world, circle);
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
}

#[then("Measure displays the same Diameter, Radius, Length and Angle")]
fn measure_matches_baseline_12mm(world: &mut ApplicationWorld) {
    world.expect_measure("Diameter 12.000 mm");
    world.expect_measure("Radius 6.000 mm");
    world.expect_measure("Length 37.699 mm");
    world.expect_measure("Angle 360.00 deg");
    if let Some(baseline) = &world.observed_rows {
        assert_eq!(&world.window_text("Measure"), baseline);
    }
}

#[when("the user close Measure and undo the conversion")]
fn close_measure_and_undo(world: &mut ApplicationWorld) {
    world.click_text("Done");
    world.pump(Vec::new());
    world.undo();
    world.pump(Vec::new());
}

// construction-07, 08, 09, 10 fixtures
#[given("`fixtures/cad/construction/circle-and-lines.opd` is open with Sketch1 being edited")]
fn open_circle_and_lines_readonly(world: &mut ApplicationWorld) {
    open_sketch_fixture(
        world,
        "fixtures/cad/construction/circle-and-lines.opd",
        false,
    );
}

#[given(
    "a writable copy of `fixtures/cad/construction/circle-and-lines.opd` is open with Sketch1 being edited"
)]
fn open_circle_and_lines_writable(world: &mut ApplicationWorld) {
    open_sketch_fixture(
        world,
        "fixtures/cad/construction/circle-and-lines.opd",
        true,
    );
}

#[given("the user applies Fix to the separate circle")]
fn apply_fix_to_circle(world: &mut ApplicationWorld) {
    assert_eq!(world.dimensions_needed(), 19, "initial DOF before Fix");
    if !world.frame.runs.iter().any(|run| run.text == "Fix") {
        let point = super::super::ribbon_display::compact_panel_point(world, "Constrain");
        synthetic_click(world, point);
        world.pump(Vec::new());
    }
    let fix_pos = super::super::diagnostics::pointer_pixels(world.run("Fix").center());
    synthetic_click(world, fix_pos);
    world.pump(Vec::new());
    let at = circle_circumference_pixel(world, 0.0);
    synthetic_click(world, at);
    world.escape();
    world.pump(Vec::new());
    assert_eq!(world.dimensions_needed(), 16, "DOF after fixing circle");
}

#[given("the user has measured the fixed regular circle and closed Measure")]
fn measure_fixed_regular_circle_and_close(world: &mut ApplicationWorld) {
    let at = circle_circumference_pixel(world, std::f64::consts::FRAC_PI_2);
    synthetic_click(world, at);
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    world.observed_rows = Some(world.window_text("Measure"));
    world.click_text("Done");
    world.pump(Vec::new());
}

#[when("the user choose Construction from its context menu and press M")]
fn choose_construction_and_press_m(world: &mut ApplicationWorld) {
    open_circle_context_menu(world);
    click_popup_label(world, "Construction");
    expect_circle_construction(world, true);
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
}

#[then("diameter is 5.107 mm and radius is 2.553 mm")]
fn expect_fixed_circle_diameter_radius(world: &mut ApplicationWorld) {
    world.expect_measure("Diameter 5.107 mm");
    world.expect_measure("Radius 2.553 mm");
}

#[then("length is 16.043 mm and sweep is 360 degrees")]
fn expect_fixed_circle_length_sweep(world: &mut ApplicationWorld) {
    world.expect_measure("Length 16.043 mm");
    world.expect_measure("Angle 360.00 deg");
}

#[then("center is X -19.476 Y -6.213 Z 0.000 mm")]
fn expect_fixed_circle_center(world: &mut ApplicationWorld) {
    world.expect_measure("Center X -19.476 Y -6.213 Z 0.000 mm");
}

#[then("these displayed values match the regular baseline")]
#[then("the displayed size and center values match the baseline")]
fn measure_matches_recorded_baseline(world: &mut ApplicationWorld) {
    let baseline = world
        .observed_rows
        .as_ref()
        .expect("expected recorded Measure baseline");
    assert_eq!(&world.window_text("Measure"), baseline);
}

// construction-08
#[given("the user has used Show All Constraints to display the circle's Fix lock glyph")]
fn show_all_constraints_fix_glyph(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::F8, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.expect_annotation("Fix");
}

#[when("the user convert it to Construction and inspect its context menu")]
fn convert_to_construction_and_inspect_menu(world: &mut ApplicationWorld) {
    open_circle_context_menu(world);
    click_popup_label(world, "Construction");
    expect_circle_construction(world, true);
    open_circle_context_menu(world);
}

#[then("Construction is checked and Remove Fix Constraints remains available")]
#[then("Construction is checked and Remove Fix Constraints is available")]
fn construction_checked_and_remove_fix_available(world: &mut ApplicationWorld) {
    assert!(
        world
            .state()
            .sketch_context
            .as_ref()
            .is_some_and(|ctx| ctx.construction),
        "expected Construction checked"
    );
    world.expect_text("Construction");
    world.expect_text("Remove Fix Constraints");
}

#[when("the user dismiss the menu and undo then redo")]
fn dismiss_menu_and_undo_redo(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.undo();
    world.pump(Vec::new());
    let after_undo = world
        .edited_geometry()
        .is_construction(first_circle_id(world))
        .unwrap();
    world.redo();
    world.pump(Vec::new());
    let after_redo = world
        .edited_geometry()
        .is_construction(first_circle_id(world))
        .unwrap();
    world.observed_counts = vec![usize::from(after_undo), usize::from(after_redo)];
}

#[then("the continuous and broken circular outlines appear respectively")]
fn continuous_and_broken_appear_respectively(world: &mut ApplicationWorld) {
    assert_eq!(world.observed_counts, vec![0, 1]);
    expect_circle_construction(world, true);
}

#[then("the lock glyph remains and dimensions needed stays at sixteen")]
fn lock_glyph_and_sixteen_dof(world: &mut ApplicationWorld) {
    world.expect_annotation("Fix");
    world.expect_dimensions_needed(16);
}

// construction-09
#[given("the user has measured the regular circle and then converted it to Construction")]
fn measure_regular_then_convert_construction(world: &mut ApplicationWorld) {
    measure_fixed_regular_circle_and_close(world);
    open_circle_context_menu(world);
    click_popup_label(world, "Construction");
    expect_circle_construction(world, true);
}

#[when("the user finishes the sketch and saves the copy")]
fn finish_sketch_and_save_copy(world: &mut ApplicationWorld) {
    world.click_text("Finish Sketch");
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.command_key(ViewportPhysicalKey::S, ViewportKey::Save);
    world.pump(Vec::new());
}

#[when("the user close the document through its tab and reopen it")]
fn close_through_tab_and_reopen(world: &mut ApplicationWorld) {
    let path = world
        .saved_path
        .clone()
        .expect("expected writable copy path");
    let close_x = world
        .frame
        .runs
        .iter()
        .find(|run| run.text == "x" || run.text == "×")
        .map(|run| super::super::super::diagnostics::pointer_pixels(run.center()));
    if let Some(at) = close_x {
        synthetic_click(world, at);
    } else {
        let id = world.active_id();
        world
            .app()
            .owner
            .close_document_from_gui(&oblikovati_api::wire::CloseDocumentArgs { id, force: false })
            .unwrap();
        world.pump(Vec::new());
    }
    world.reopen_through_dialog(&path);
    world.pump(Vec::new());
}

#[when("the user edit the sketch and inspect the circle menu")]
fn edit_sketch_and_inspect_circle_menu(world: &mut ApplicationWorld) {
    edit_sketch1(world);
    open_circle_context_menu(world);
}

#[when("the user choose Measure for that circle")]
fn choose_measure_for_circle(world: &mut ApplicationWorld) {
    click_popup_label(world, "Measure");
    world.pump(Vec::new());
}

// construction-10
#[given("the circle has been converted to Construction since the copy was opened")]
fn circle_converted_since_opened(world: &mut ApplicationWorld) {
    open_circle_context_menu(world);
    click_popup_label(world, "Construction");
    expect_circle_construction(world, true);
}

#[when("the user press Ctrl S")]
fn press_ctrl_s(world: &mut ApplicationWorld) {
    world.command_key(ViewportPhysicalKey::S, ViewportKey::Save);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("an owned message says the current environment must be exited before saving")]
fn owned_message_exit_environment_before_saving(world: &mut ApplicationWorld) {
    world.expect_text("The current environment must be exited before saving.");
}

#[when("the user choose Cancel")]
fn choose_cancel_in_modal(world: &mut ApplicationWorld) {
    click_popup_label(world, "Cancel");
    world.pump(Vec::new());
}

#[then("the active sketch and converted circle remain visible")]
fn active_sketch_and_circle_remain_visible(world: &mut ApplicationWorld) {
    assert!(
        world.app().owner.active_sketch_edit().is_some(),
        "expected sketch edit to remain active"
    );
    expect_circle_construction(world, true);
}
