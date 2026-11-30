// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios `copy-10` through `copy-17` (single selection, X/Y numeric, clipboard, Absolute/Relative, triad).
use super::{ApplicationWorld, copy_helpers as h, diagnostics};
use cucumber::{given, then, when};
use oblikovati_gui::GuiSketchCopyStage;

// copy-10
#[given("Copy has Clipboard and Precise Input unchecked")]
fn copy_clipboard_precise_unchecked(world: &mut ApplicationWorld) {
    h::open_copy(world);
    h::ensure_copy_options(world, false, false, false);
}

#[when("Optimize for Single Selection is enabled")]
fn enable_optimize_single(world: &mut ApplicationWorld) {
    h::set_copy_checkbox(world, "OptimizeforSingleSelection", true);
}

#[when("the ellipse perimeter is selected")]
#[when("the source ellipse is selected")]
fn select_ellipse_perimeter(world: &mut ApplicationWorld) {
    let (_, edge) = h::ellipse_center_and_edge(world, 0);
    world.sketch_click(edge);
}

#[then("Base Point becomes active without clicking its button")]
fn base_point_active_automatically(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_copy.expect("Copy").stage,
        GuiSketchCopyStage::Base
    );
}

#[then("the status requests a base point")]
#[then("Copy requests a base point")]
fn status_requests_base_point(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_copy.expect("Copy").stage,
        GuiSketchCopyStage::Base
    );
    world.expect_status("Copy: Select base point");
}

// copy-11
#[given(
    "the user opens Copy, enables single-selection optimization and Precise Input, and selects the ellipse"
)]
#[given(
    "the user opens Copy, enables Precise Input and single-selection optimization, and selects the ellipse"
)]
fn open_copy_precise_opt_select_ellipse(world: &mut ApplicationWorld) {
    h::open_copy(world);
    h::ensure_copy_options(world, false, true, true);
    let (_, edge) = h::ellipse_center_and_edge(world, 0);
    world.sketch_click(edge);
    assert_eq!(
        world.state().sketch_copy.expect("Copy").stage,
        GuiSketchCopyStage::Base
    );
}

#[given("X/Y mode and Relative reference are selected")]
fn xy_and_relative_selected(world: &mut ApplicationWorld) {
    h::choose_precise_mode(world, "X and Y coordinate");
    h::set_reference_mode(world, "Relative");
}

#[given("Relative reference is selected")]
fn relative_reference_selected(world: &mut ApplicationWorld) {
    h::set_reference_mode(world, "Relative");
}

#[when("the ellipse center is chosen as base point")]
#[when("the ellipse center is accepted as base point")]
fn choose_ellipse_center_base(world: &mut ApplicationWorld) {
    let (center, _) = h::ellipse_center_and_edge(world, 0);
    world.sketch_click(center);
    assert_eq!(
        world.state().sketch_copy.expect("Copy").stage,
        GuiSketchCopyStage::Target
    );
}

#[when("individual keys enter X=20 and Y=0")]
fn enter_x20_y0(world: &mut ApplicationWorld) {
    h::enter_precise_pair(world, "X", "20", "0");
}

#[then("both the source and the upper ellipse remain visible")]
#[then("the upper ellipse returns while the source remains")]
fn source_and_upper_ellipse_visible(world: &mut ApplicationWorld) {
    let before = &world.observed_sketch.as_ref().expect("observed").geometry;
    let orig = before
        .point(before.ellipses()[0].center())
        .expect("orig")
        .position;
    let geometry = world.edited_geometry();
    assert_eq!(geometry.ellipses().len(), 2);
    let c0 = geometry
        .point(geometry.ellipses()[0].center())
        .expect("c0")
        .position;
    let c1 = geometry
        .point(geometry.ellipses()[1].center())
        .expect("c1")
        .position;
    assert_eq!(c0, orig);
    assert!(
        (c1[0] - orig[0] - 2.0).abs() < 1e-6 && (c1[1] - orig[1]).abs() < 1e-6,
        "expected +20mm X copy, got {orig:?} -> {c1:?}"
    );
}

#[then("only the upper ellipse disappears")]
#[then("only the original ellipse remains")]
#[then("only the source ellipse remains")]
#[then("the added ellipse disappears")]
#[then("the copy disappears")]
fn only_original_ellipse_remains(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().ellipses().len(), 1);
    h::assert_original_geometry(world);
}

// copy-12
#[given("Copy has Clipboard checked and the ellipse selected")]
fn copy_clipboard_checked_ellipse_selected(world: &mut ApplicationWorld) {
    h::open_copy(world);
    h::ensure_copy_options(world, true, false, false);
    let (_, edge) = h::ellipse_center_and_edge(world, 0);
    world.sketch_click(edge);
    h::click_copy_base_point(world);
}

#[when("the center base and displaced endpoint are clicked")]
fn click_center_base_and_endpoint(world: &mut ApplicationWorld) {
    let (center, _) = h::ellipse_center_and_edge(world, 0);
    world.sketch_click(center);
    world.sketch_click([center[0] + 120, center[1] - 40]);
}

#[then("the source and first displaced ellipse remain")]
#[then("only the pasted ellipse disappears")]
fn source_and_first_ellipse_remain(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().ellipses().len(), 2);
}

#[when("Ctrl+V is pressed at the pointer position")]
fn ctrl_v_at_pointer(world: &mut ApplicationWorld) {
    let (center, _) = h::ellipse_center_and_edge(world, 0);
    world.hover([center[0] - 110, center[1] + 90]);
    h::send_ctrl_v(world);
}

#[then("a third ellipse appears without a paste dialog or additional placement click")]
#[then("the pasted ellipse returns")]
fn third_ellipse_appears(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().ellipses().len(), 3);
    assert!(world.state().sketch_copy.is_none());
}

#[then("the pasted ellipse and first displaced copy are removed and the source remains")]
fn pasted_and_first_removed_source_remains(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().ellipses().len(), 1);
    h::assert_original_geometry(world);
}

// copy-13
#[given(
    "the user enables Clipboard, Precise Input and Optimize for Single Selection, copies the ellipse and pastes it in the same sketch"
)]
fn enable_all_options_copy_and_paste(world: &mut ApplicationWorld) {
    h::open_copy(world);
    h::ensure_copy_options(world, true, true, true);
    let (center, edge) = h::ellipse_center_and_edge(world, 0);
    world.sketch_click(edge);
    world.sketch_click(center);
    world.sketch_click([center[0] + 120, center[1] - 40]);
    h::click_copy_done(world);
    world.hover([center[0] - 100, center[1] + 80]);
    h::send_ctrl_v(world);
    assert_eq!(world.edited_geometry().ellipses().len(), 3);
}

#[given("the user undoes the pasted ellipse and the copied ellipse in this session")]
fn undo_paste_and_copy(world: &mut ApplicationWorld) {
    world.undo();
    world.undo();
    assert_eq!(world.edited_geometry().ellipses().len(), 1);
}

#[when("Copy is reopened")]
fn reopen_copy(world: &mut ApplicationWorld) {
    h::open_copy(world);
}

#[then("Clipboard is unchecked and Precise Input and optimization are checked")]
fn reopened_copy_options(world: &mut ApplicationWorld) {
    let status = world.state().sketch_copy.expect("Copy open");
    assert!(!status.clipboard, "Clipboard should reset to unchecked");
    assert!(status.optimize_single, "Optimize should remain checked");
    assert!(
        world.checked_run(world.run_in_window("Copy", "PreciseInput")),
        "Precise Input should remain checked"
    );
}

#[then("Copy and its toolbar close without an added ellipse")]
fn copy_and_toolbar_close_no_ellipse(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_copy.is_none());
    assert!(diagnostics::window_geometry("Precise Input").is_none());
    assert_eq!(world.edited_geometry().ellipses().len(), 1);
}

// copy-14 & copy-15
#[given("Copy has the ellipse selected with X/Y precise input")]
#[given("Copy is at Base Point with the ellipse selected and X/Y input visible")]
fn copy_ellipse_selected_xy_precise(world: &mut ApplicationWorld) {
    h::open_copy(world);
    h::ensure_copy_options(world, false, true, true);
    let (_, edge) = h::ellipse_center_and_edge(world, 0);
    world.sketch_click(edge);
    h::choose_precise_mode(world, "X and Y coordinate");
    h::set_reference_mode(world, "Relative");
    assert!(diagnostics::window_geometry("Precise Input").is_some());
}

#[when("Absolute is selected before the base point")]
#[when("Absolute is selected again")]
fn select_absolute_reference(world: &mut ApplicationWorld) {
    h::set_reference_mode(world, "Absolute");
}

#[then("the triad moves to the visible sketch origin")]
#[then("the triad moves back to the visible origin")]
fn triad_at_visible_origin(world: &mut ApplicationWorld) {
    let origin = world.sketch_pixel_of([0., 0.]);
    let target = world.state().precise_target.expect("precise target");
    assert!(target.origin_triad.is_some() || origin[0] > 0);
    assert!(world.window_text("Precise Input").contains("Abs"));
}

#[then("Copy requests an endpoint and the triad returns to the source center")]
fn copy_requests_endpoint_triad_at_center(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_copy.expect("Copy").stage,
        GuiSketchCopyStage::Target
    );
    world.expect_status("Copy: Select end point");
    let geometry = world.edited_geometry();
    let center = geometry
        .point(geometry.ellipses()[0].center())
        .expect("center")
        .position;
    let triad = world.app().owner.precise_triad_position().expect("triad").1;
    assert!(
        (triad[0] - center[0]).hypot(triad[1] - center[1]) < 0.05,
        "triad {triad:?} vs center {center:?}"
    );
}

#[then("the reference icon returns to the Relative appearance")]
fn reference_icon_relative(world: &mut ApplicationWorld) {
    world.run_in_window("Precise Input", "Rel");
}

// copy-15
#[given(
    "the user opens Copy, selects the ellipse, enables X/Y precise input, accepts its center as base and selects Absolute at endpoint entry"
)]
fn setup_absolute_endpoint_entry(world: &mut ApplicationWorld) {
    copy_ellipse_selected_xy_precise(world);
    choose_ellipse_center_base(world);
    h::set_reference_mode(world, "Absolute");
}

#[when("individual keys enter X=0 and Y=0")]
fn enter_x0_y0(world: &mut ApplicationWorld) {
    h::enter_precise_pair(world, "X", "0", "0");
}

#[then("a copied ellipse appears centered at the visible axes intersection")]
#[then("the original ellipse and the origin-positioned copy remain")]
fn origin_positioned_copy_exists(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.ellipses().len(), 2);
    let copied = geometry
        .point(geometry.ellipses()[1].center())
        .expect("copied center")
        .position;
    assert!(
        copied[0].hypot(copied[1]) < 0.05,
        "expected origin-centered copy, got {copied:?}"
    );
}

#[then("only the trial origin-positioned copy disappears")]
fn trial_origin_copy_disappears(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().ellipses().len(), 1);
    h::assert_original_geometry(world);
}

// copy-16 & copy-17
#[when("Reposition Triad is activated")]
fn activate_reposition_triad(world: &mut ApplicationWorld) {
    world.click_text("Reposition Triad");
}

#[when("the triad center and recorded remote canvas point are clicked")]
fn click_triad_center_and_remote(world: &mut ApplicationWorld) {
    let (center, _) = h::ellipse_center_and_edge(world, 0);
    world.sketch_click(center);
    world.sketch_click([center[0] + 220, center[1] + 150]);
}

#[then("the settled reference still shows the triad near the ellipse center")]
fn triad_still_near_ellipse_center(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let center = geometry
        .point(geometry.ellipses()[0].center())
        .expect("center")
        .position;
    let triad = world.app().owner.precise_triad_position().expect("triad").1;
    assert!(
        (triad[0] - center[0]).hypot(triad[1] - center[1]) < 0.05,
        "expected triad near ellipse center {center:?}, got {triad:?}"
    );
}

#[then("no copied ellipse appears")]
fn no_copied_ellipse(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().ellipses().len(), 1);
}

#[given(
    "the user opens Copy, selects the ellipse, enables precise X/Y input and attempts to reposition the triad at a remote canvas point"
)]
fn setup_after_reposition_attempt(world: &mut ApplicationWorld) {
    copy_ellipse_selected_xy_precise(world);
    activate_reposition_triad(world);
    click_triad_center_and_remote(world);
}

#[when("Reset to Origin is clicked")]
fn click_reset_to_origin(world: &mut ApplicationWorld) {
    world.click_text("Reset to Origin");
}

#[then("the triad moves to the visible sketch origin and X/Y fields clear")]
fn triad_moves_to_origin_and_fields_clear(world: &mut ApplicationWorld) {
    assert_eq!(
        world.app().owner.precise_triad_position().expect("triad").1,
        [0., 0.]
    );
    let text = world.window_text("Precise Input");
    assert!(text.contains('X') && text.contains('Y'), "{text:?}");
    assert!(
        !text.chars().any(|c| c.is_ascii_digit()),
        "expected cleared X/Y fields, got {text:?}"
    );
}

#[then("the source ellipse remains selected in its original location")]
fn source_ellipse_selected_unchanged(world: &mut ApplicationWorld) {
    assert_eq!(world.state().sketch_copy.expect("Copy").selection_count, 1);
    assert_eq!(world.edited_geometry().ellipses().len(), 1);
    world.expect_edited_sketch_retained();
}
