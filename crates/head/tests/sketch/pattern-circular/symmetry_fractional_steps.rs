// SPDX-License-Identifier: GPL-2.0-only
//! Partial-turn symmetry, replacement Axis, negative/fractional count and angle, odd-count symmetry, and save/reopen scenarios (28–36).
use super::ApplicationWorld;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSketchCircularPatternAction;
use oblikovati_model::sketch::SketchPatternBoundaryMode;

// --- Scenario 28 ---

#[given(
    "the user creates Circular Pattern1 from the separate line about the origin, then starts Circular Pattern2 from the crossing circle about the separate interior point, selects the rectangle as Boundary and chooses Include Geometry with count 6 and opens its editor"
)]
fn setup_scenario_28(world: &mut ApplicationWorld) {
    create_pattern1_and_pattern2_base(world, SketchPatternBoundaryMode::Geometry);
    set_count(world, "6");
}

#[given("Pattern2 uses count6 and Include Geometry")]
fn verify_pattern2_6_geometry(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.count_text.starts_with('6'));
    assert_eq!(s.boundary_mode, SketchPatternBoundaryMode::Geometry);
}

#[when("span 120 is entered one key at a time")]
fn enter_span_120(world: &mut ApplicationWorld) {
    set_angle(world, "1");
    set_angle(world, "12");
    set_angle(world, "120");
}

#[when("symmetry is enabled")]
fn enable_symmetry(world: &mut ApplicationWorld) {
    ensure_expanded(world);
    dispatch(world, GuiSketchCircularPatternAction::SetSymmetric(true));
    MEM.with(|m| m.borrow_mut().preview_before = Some(preview_circle_centers(world)));
}

#[then("two direction arrows and preview circles on both sides of the seed direction appear")]
fn two_arrows_and_both_sides(world: &mut ApplicationWorld) {
    let s = status(world);
    assert_eq!(s.direction_arrow_count, 2);
    assert!(s.symmetric);
    assert_eq!(s.preview_occurrence_count, 6);
}

#[when("Reverse is clicked")]
fn click_reverse(world: &mut ApplicationWorld) {
    dispatch(world, GuiSketchCircularPatternAction::ToggleReverse);
}

#[then("the farther even-count occurrence changes sides in the preview")]
fn farther_even_occurrence_changes_sides(world: &mut ApplicationWorld) {
    let before = MEM
        .with(|m| m.borrow().preview_before.clone())
        .unwrap_or_default();
    let after = preview_circle_centers(world);
    assert_ne!(
        before, after,
        "even-count symmetric Reverse must flip farther occurrence"
    );
}

#[then("span 120,00 deg and the selected symmetry control remain")]
fn span_120_and_symmetry_remain(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.angle_text.starts_with("120"));
    assert!(s.symmetric);
}

// --- Scenarios 29, 30, 31 ---

#[given(
    "the user creates Circular Pattern1 from the separate line about the origin, then starts Circular Pattern2 from the crossing circle about the separate interior point, selects the rectangle as Boundary and chooses Include Geometry, accepts count 6, span 120 degrees and Symmetric, and reopens Pattern2"
)]
fn setup_scenario_29_30(world: &mut ApplicationWorld) {
    create_pattern1_and_pattern2_base(world, SketchPatternBoundaryMode::Geometry);
    set_count(world, "6");
    set_angle(world, "120");
    ensure_expanded(world);
    dispatch(world, GuiSketchCircularPatternAction::SetSymmetric(true));
    click_ok(world);
    MEM.with(|m| m.borrow_mut().geometry_before = Some(world.edited_geometry()));
    open_edit_pattern(world, 2);
}

#[given("reopened Pattern2 retains count6 and symmetric span 120")]
#[given("Pattern2 retains count6 and symmetric span 120")]
fn verify_pattern2_6_sym_120(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.count_text.starts_with('6'));
    assert!(s.angle_text.starts_with("120"));
    assert!(s.symmetric);
}

#[when("Axis is activated and the rectangle lower-left vertex selected")]
fn replace_axis_lower_left_vertex(world: &mut ApplicationWorld) {
    MEM.with(|m| m.borrow_mut().preview_before = Some(preview_circle_centers(world)));
    pick_axis(world, [-2.0, -2.0]);
}

#[then("the preview redistributes about that vertex")]
fn preview_redistributes_about_vertex(world: &mut ApplicationWorld) {
    let before = MEM
        .with(|m| m.borrow().preview_before.clone())
        .unwrap_or_default();
    let after = preview_circle_centers(world);
    assert_ne!(before, after);
}

#[then("the relocated array is retained in the sketch")]
fn relocated_array_retained(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    let pat = &geom.circular_patterns()[1];
    assert!((pat.definition.center[0] + 2.0).abs() < 0.05);
    assert!((pat.definition.center[1] + 2.0).abs() < 0.05);
    MEM.with(|m| m.borrow_mut().geometry_after = Some(world.edited_geometry()));
}

#[then("the previous interior-point distribution returns")]
fn previous_interior_distribution_returns(world: &mut ApplicationWorld) {
    let before = MEM
        .with(|m| m.borrow().geometry_before.clone())
        .expect("before");
    assert_eq!(world.edited_geometry(), before);
}

#[then("the relocated array returns")]
fn relocated_array_returns(world: &mut ApplicationWorld) {
    let after = MEM
        .with(|m| m.borrow().geometry_after.clone())
        .expect("after");
    assert_eq!(world.edited_geometry(), after);
}

#[when("count minus2 is entered one key at a time")]
fn enter_count_minus_2(world: &mut ApplicationWorld) {
    set_count(world, "-");
    set_count(world, "-2");
}

#[then("the count turns red and added previews disappear")]
fn count_red_added_previews_gone(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.count_invalid);
    assert_eq!(s.preview_occurrence_count, 0);
}

#[then("an out-of-expected-range warning appears")]
#[then("an out-of-expected-range warning opens")]
fn out_of_range_warning_appears(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.range_warning.is_some(), "expected range warning modal");
}

#[when("the warning is dismissed and6 entered")]
fn dismiss_warning_enter_6(world: &mut ApplicationWorld) {
    dismiss_warning(world);
    set_count(world, "6");
}

#[then("the preview returns without reselecting Geometry or Axis")]
fn preview_returns_no_reselect(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.range_warning.is_none());
    assert!(!s.count_invalid);
    assert!(s.selection_count >= 1);
    assert!(s.has_axis);
    assert_eq!(s.preview_occurrence_count, 6);
}

#[given(
    "the user creates Circular Pattern1 from the separate line about the origin, then starts Circular Pattern2 from the crossing circle about the separate interior point, selects the rectangle as Boundary and chooses Include Geometry, accepts count 6, span 120 degrees and Symmetric, reopens Pattern2, enters minus 2 for count, dismisses the warning and recovers the count to 6"
)]
fn setup_scenario_31(world: &mut ApplicationWorld) {
    setup_scenario_29_30(world);
    set_count(world, "-2");
    click_ok(world);
    dismiss_warning(world);
    set_count(world, "6");
}

#[given("the recovered count field is selected")]
fn verify_recovered_count_6(world: &mut ApplicationWorld) {
    assert!(!status(world).count_invalid);
}

#[when("2 then period then 5 are entered separately")]
fn enter_2_dot_5(world: &mut ApplicationWorld) {
    set_count(world, "2");
    set_count(world, "2.");
    set_count(world, "2.5");
}

#[then("the fractional configuration is accepted")]
fn fractional_configuration_accepted(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_circular_pattern.is_none());
    MEM.with(|m| m.borrow_mut().geometry_after = Some(world.edited_geometry()));
}

#[when("the editor is reopened")]
fn reopen_pattern2_editor(world: &mut ApplicationWorld) {
    open_edit_pattern(world, 2);
}

#[then("count2,5 ul and span 120,00 deg remain")]
fn count_2_5_span_120_remain(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.count_text.starts_with("2.5"), "got {}", s.count_text);
    assert!(s.angle_text.starts_with("120"), "got {}", s.angle_text);
}

#[when("the unchanged editor is cancelled and Undo then Redo are pressed")]
fn cancel_unchanged_and_undo_redo_31(world: &mut ApplicationWorld) {
    click_cancel(world);
    world.undo();
    let before = MEM
        .with(|m| m.borrow().geometry_before.clone())
        .expect("before");
    assert_eq!(world.edited_geometry(), before);
    world.redo();
}

#[then("the prior six-occurrence and fractional appearances return in turn")]
fn six_and_fractional_return_in_turn(world: &mut ApplicationWorld) {
    let after = MEM
        .with(|m| m.borrow().geometry_after.clone())
        .expect("after");
    assert_eq!(world.edited_geometry(), after);
}

// --- Scenarios 32, 33, 34, 35, 36 ---

#[given(
    "the user creates line Pattern1 and circle Pattern2, selects the rectangle Boundary and Include Geometry for Pattern2, accepts Symmetric with span 120 degrees, changes its Axis to the rectangle lower-left vertex, then accepts count 2.5"
)]
fn setup_scenario_32(world: &mut ApplicationWorld) {
    create_pattern1_and_pattern2_base(world, SketchPatternBoundaryMode::Geometry);
    set_count(world, "6");
    set_angle(world, "120");
    ensure_expanded(world);
    dispatch(world, GuiSketchCircularPatternAction::SetSymmetric(true));
    click_ok(world);
    open_edit_pattern(world, 2);
    pick_axis(world, [-2.0, -2.0]);
    set_count(world, "2.5");
    click_ok(world);
}

#[given("fractional count and prior accepted symmetry and Axis edits remain")]
fn verify_fractional_and_axis_remain(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    let pat = &geom.circular_patterns()[1];
    assert!((pat.definition.display_count() - 2.5).abs() < 1e-6);
    assert!(pat.definition.symmetric);
}

#[given(
    "the user creates Circular Pattern1 from the independent line about the origin and Circular Pattern2 from the crossing circle about the separate interior point, selecting the rectangle as Boundary, accepts Pattern2 with count 2.5, span 120 degrees, Symmetric and Include Geometry, finishes the sketch and saves the working native document"
)]
fn setup_scenario_33(world: &mut ApplicationWorld) {
    create_pattern1_and_pattern2_base(world, SketchPatternBoundaryMode::Geometry);
    set_count(world, "2.5");
    set_angle(world, "120");
    ensure_expanded(world);
    dispatch(world, GuiSketchCircularPatternAction::SetSymmetric(true));
    click_ok(world);
    finish_and_save(world);
}

#[when("the user close it and reopen it from Documents")]
#[when("the user close and reopen the saved part in the same session")]
fn close_and_reopen_same_session(world: &mut ApplicationWorld) {
    close_and_reopen_saved(world);
}

#[when("edit the saved sketch and circular pattern")]
fn edit_saved_sketch_and_pattern(world: &mut ApplicationWorld) {
    open_edit_pattern(world, 2);
}

#[then("count 2.5, span 120, Symmetric and the Geometry boundary rule are retained")]
fn count_2_5_span_120_sym_geom_retained(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.count_text.starts_with("2.5"), "got {}", s.count_text);
    assert!(s.angle_text.starts_with("120"), "got {}", s.angle_text);
    assert!(s.symmetric);
    assert!(s.has_boundary);
    assert_eq!(s.boundary_mode, SketchPatternBoundaryMode::Geometry);
}

#[given(
    "the user creates Circular Pattern1 from the independent line about the origin and Circular Pattern2 from the crossing circle about the separate interior point, selecting the rectangle as Boundary, accepts Pattern2 with count 2.5 and reopens its editor"
)]
fn setup_scenario_34(world: &mut ApplicationWorld) {
    create_pattern1_and_pattern2_base(world, SketchPatternBoundaryMode::Geometry);
    set_count(world, "2.5");
    click_ok(world);
    open_edit_pattern(world, 2);
}

#[given("the recorded circular pattern is open with count 2.5")]
fn verify_open_with_2_5(world: &mut ApplicationWorld) {
    assert!(status(world).count_text.starts_with("2.5"));
}

#[when("the user enter minus 1 degree and click OK")]
fn enter_minus_1_and_ok(world: &mut ApplicationWorld) {
    set_angle(world, "-1");
    click_ok(world);
}

#[when("the user dismiss it and replace the selected expression with 1.5")]
fn dismiss_and_enter_1_5(world: &mut ApplicationWorld) {
    dismiss_warning(world);
    set_angle(world, "1.5");
}

#[when("accept and reopen the pattern")]
fn accept_and_reopen_pattern2(world: &mut ApplicationWorld) {
    click_ok(world);
    open_edit_pattern(world, 2);
}

#[then("angle 1.50 degrees and count 2.5 are retained")]
fn angle_1_50_count_2_5_retained(world: &mut ApplicationWorld) {
    let s = status(world);
    assert_eq!(s.angle_text, "1.50 deg");
    assert!(s.count_text.starts_with("2.5"));
}

#[given(
    "the user creates Circular Pattern1 from the independent line about the origin and Circular Pattern2 from the crossing circle about the separate interior point, selecting the rectangle as Boundary, accepts Pattern2 with fractional count 2.5 and angle 1.5 degrees, reopens it, enters count 5 and span 120 degrees and enables Symmetric without accepting"
)]
fn setup_scenario_35(world: &mut ApplicationWorld) {
    create_pattern1_and_pattern2_base(world, SketchPatternBoundaryMode::Geometry);
    set_count(world, "2.5");
    set_angle(world, "1.5");
    click_ok(world);
    MEM.with(|m| m.borrow_mut().geometry_before = Some(world.edited_geometry()));
    open_edit_pattern(world, 2);
    set_count(world, "5");
    set_angle(world, "120");
    ensure_expanded(world);
    dispatch(world, GuiSketchCircularPatternAction::SetSymmetric(true));
}

#[given("the recorded circular pattern has count 5 and span 120 in its preview")]
fn verify_5_120_preview(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.count_text.starts_with('5'));
    assert!(s.angle_text.starts_with("120"));
    assert!(s.symmetric);
    MEM.with(|m| m.borrow_mut().preview_before = Some(preview_circle_centers(world)));
}

#[when("the user disable and reenable Symmetric")]
fn disable_and_reenable_symmetric(world: &mut ApplicationWorld) {
    dispatch(world, GuiSketchCircularPatternAction::SetSymmetric(false));
    let nonsym = preview_circle_centers(world);
    let sym = MEM
        .with(|m| m.borrow().preview_before.clone())
        .unwrap_or_default();
    assert_ne!(
        nonsym, sym,
        "disabling Symmetric must change circle distribution"
    );
    dispatch(world, GuiSketchCircularPatternAction::SetSymmetric(true));
}

#[then("the circle distribution changes and returns")]
fn circle_distribution_changes_and_returns(world: &mut ApplicationWorld) {
    let sym = MEM
        .with(|m| m.borrow().preview_before.clone())
        .unwrap_or_default();
    let returned = preview_circle_centers(world);
    assert_eq!(sym, returned);
}

#[when("the user toggle Reverse with Symmetric enabled")]
fn toggle_reverse_with_symmetric(world: &mut ApplicationWorld) {
    dispatch(world, GuiSketchCircularPatternAction::ToggleReverse);
}

#[then("the same five positions remain distinguishable in this trial")]
fn same_five_positions_remain(world: &mut ApplicationWorld) {
    let sym = MEM
        .with(|m| m.borrow().preview_before.clone())
        .unwrap_or_default();
    let reversed = preview_circle_centers(world);
    assert_eq!(sym.len(), reversed.len());
    for (a, b) in sym.iter().zip(&reversed) {
        assert!((a[0] - b[0]).abs() < 1e-4 && (a[1] - b[1]).abs() < 1e-4);
    }
}

#[when("the user accept and reopen")]
fn user_accept_and_reopen(world: &mut ApplicationWorld) {
    click_ok(world);
    MEM.with(|m| m.borrow_mut().geometry_after = Some(world.edited_geometry()));
    open_edit_pattern(world, 2);
}

#[then("count 5 and span 120 persist with Symmetric enabled and Reverse cleared")]
fn count_5_span_120_sym_reverse_cleared(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.count_text.starts_with('5'));
    assert!(s.angle_text.starts_with("120"));
    assert!(s.symmetric);
    assert!(!s.reverse);
}

#[when("the user cancel inspection and undo then redo")]
fn cancel_inspection_undo_redo(world: &mut ApplicationWorld) {
    click_cancel(world);
    world.undo();
    let before = MEM
        .with(|m| m.borrow().geometry_before.clone())
        .expect("before");
    assert_eq!(world.edited_geometry(), before);
    world.redo();
}

#[then("the prior fractional-angle appearance and accepted odd-count appearance return in turn")]
fn prior_fractional_and_odd_count_return(world: &mut ApplicationWorld) {
    let after = MEM
        .with(|m| m.borrow().geometry_after.clone())
        .expect("after");
    assert_eq!(world.edited_geometry(), after);
}

#[given(
    "the user creates Circular Pattern1 from the independent line about the origin and Circular Pattern2 from the crossing circle about the separate interior point, selecting the rectangle as Boundary, accepts Pattern2 with count 5, span 120 degrees, Symmetric and Include Geometry, finishes the sketch and saves the working native document"
)]
fn setup_scenario_36(world: &mut ApplicationWorld) {
    create_pattern1_and_pattern2_base(world, SketchPatternBoundaryMode::Geometry);
    set_count(world, "5");
    set_angle(world, "120");
    ensure_expanded(world);
    dispatch(world, GuiSketchCircularPatternAction::SetSymmetric(true));
    click_ok(world);
    finish_and_save(world);
}

#[given("the accepted five-occurrence symmetric pattern is saved")]
fn verify_five_sym_saved(_world: &mut ApplicationWorld) {
    let exists = MEM.with(|m| m.borrow().saved_path.as_ref().is_some_and(|p| p.exists()));
    assert!(exists);
}

#[then("count 5 and span 120 remain with Symmetric enabled and Reverse cleared")]
fn count_5_span_120_remain_sym(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.count_text.starts_with('5'));
    assert!(s.angle_text.starts_with("120"));
    assert!(s.symmetric);
    assert!(!s.reverse);
}

#[then("Include Geometry and the shaded rectangular boundary remain")]
fn include_geometry_and_rect_remain(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.has_boundary);
    assert_eq!(s.boundary_mode, SketchPatternBoundaryMode::Geometry);
}

#[when("the user cancel inspection")]
fn user_cancel_inspection(world: &mut ApplicationWorld) {
    click_cancel(world);
}

#[then("the accepted pattern remains")]
fn accepted_pattern_remains(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_circular_pattern.is_none());
    assert_eq!(browser_circular_patterns(world).len(), 2);
}
