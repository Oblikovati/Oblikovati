// SPDX-License-Identifier: GPL-2.0-only
//! Core circular pattern creation, validation, cancel, undo/redo, fitted vs incremental, and offset center scenarios (01–06, 17–19).
use super::ApplicationWorld;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSketchCircularPatternAction;

#[given(
    "the user opens Circular Pattern, selects the construction circle as Geometry and the sketch origin as Axis"
)]
#[given("the user opens Circular Pattern and selects the construction circle and sketch origin")]
fn open_select_circle_and_origin(world: &mut ApplicationWorld) {
    open_circular_pattern(world);
    pick_circle(world, 0);
    pick_axis(world, [0.0, 0.0]);
}

#[given(
    "the user opens Circular Pattern and selects the construction circle as Geometry without selecting Axis"
)]
fn open_select_circle_only(world: &mut ApplicationWorld) {
    open_circular_pattern(world);
    pick_circle(world, 0);
}

#[given("a sketch with a seed circle and a center point")]
#[given("the construction-circle seed and sketch origin selected as Axis center")]
#[given("a construction circle seed and the sketch origin are selected")]
#[given("the inner circle and sketch origin selected as center")]
fn verify_seed_and_center_ready(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    assert!(!geom.circles().is_empty(), "expected a seed circle");
}

#[given("the user have selected an independent seed circle without selecting Axis")]
fn verify_seed_without_axis(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.selection_count >= 1);
    assert!(!s.has_axis);
}

#[given("count and angle inputs and OK are unavailable")]
fn verify_inputs_and_ok_unavailable(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(!s.has_axis, "Axis should not be selected yet");
    assert!(!s.ok_enabled, "OK must be disabled without Axis");
}

#[when("the user set count 4 and angle 180 degrees")]
fn set_count_4_angle_180(world: &mut ApplicationWorld) {
    set_count(world, "4");
    set_angle(world, "180");
}

#[when("the user retain Associative and Fitted checked and reverse direction")]
fn retain_assoc_fitted_and_reverse(world: &mut ApplicationWorld) {
    ensure_expanded(world);
    dispatch(world, GuiSketchCircularPatternAction::SetAssociative(true));
    dispatch(world, GuiSketchCircularPatternAction::SetFitted(true));
    dispatch(world, GuiSketchCircularPatternAction::ToggleReverse);
}

#[then("three additional construction-style circles and a 180-degree annotation appear")]
fn three_construction_circles_and_annotation(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    assert_eq!(geom.circles().len(), 4, "expected 1 seed + 3 copies");
    for circle in geom.circles() {
        assert!(
            geom.is_construction(circle.id).expect("construction flag"),
            "expected circle {:?} to retain construction style",
            circle.id
        );
    }
    let pat = geom
        .circular_patterns()
        .last()
        .expect("expected circular pattern");
    assert!((pat.definition.sweep_radians.abs().to_degrees() - 180.0).abs() < 1e-3);
}

#[then("the browser contains a circular pattern entry")]
fn browser_has_circular_pattern(world: &mut ApplicationWorld) {
    assert!(
        !browser_circular_patterns(world).is_empty(),
        "expected a circular pattern browser entry"
    );
}

#[when("the user select the sketch origin as Axis center")]
fn select_origin_as_axis(world: &mut ApplicationWorld) {
    pick_axis(world, [0.0, 0.0]);
}

#[then("count 6, angle 360 degrees and OK become available with distributed previews")]
fn count_6_angle_360_ok_available(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.has_axis);
    assert!(s.ok_enabled);
    assert!(s.count_text.starts_with('6'));
    assert!(s.angle_text.starts_with("360"));
    assert_eq!(s.preview_occurrence_count, 6);
}

#[when("the user replace count with zero")]
fn replace_count_with_zero(world: &mut ApplicationWorld) {
    set_count(world, "0");
}

#[then("the count is red and additional previews disappear")]
fn count_red_previews_gone(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.count_invalid, "expected count to be red/invalid");
    assert_eq!(s.preview_occurrence_count, 0);
}

#[then("a modal reports The expression evaluates out of the expected range")]
fn modal_reports_out_of_range(world: &mut ApplicationWorld) {
    if super::super::pattern_rectangular::shared_dispatch::modal_out_of_range(world) {
        return;
    }
    let s = status(world);
    let msg = s
        .range_warning
        .as_deref()
        .expect("expected out-of-range warning modal");
    assert!(
        msg.contains("The expression evaluates out of the expected range"),
        "unexpected warning: {msg}"
    );
}

#[when("the user dismiss it and enter 4 in the selected count field")]
fn dismiss_and_enter_4(world: &mut ApplicationWorld) {
    dismiss_warning(world);
    set_count(world, "4");
}

#[then("a valid preview returns without reselecting the seed or center")]
fn valid_preview_returns_without_reselecting(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.range_warning.is_none());
    assert!(!s.count_invalid);
    assert!(s.selection_count >= 1);
    assert!(s.has_axis);
    assert_eq!(s.preview_occurrence_count, 4);
}

// --- Scenario 03 ---

#[given(
    "the user creates and accepts an associative fitted pattern of the construction circle about the origin with count 4 and span 180 degrees"
)]
fn create_assoc_fitted_4_180(world: &mut ApplicationWorld) {
    open_circular_pattern(world);
    pick_circle(world, 0);
    pick_axis(world, [0.0, 0.0]);
    set_count(world, "4");
    set_angle(world, "180");
    ensure_expanded(world);
    dispatch(world, GuiSketchCircularPatternAction::SetAssociative(true));
    dispatch(world, GuiSketchCircularPatternAction::SetFitted(true));
    click_ok(world);
    MEM.with(|m| m.borrow_mut().geometry_before = Some(world.edited_geometry()));
}

#[given("a fitted associative four-occurrence pattern over 180 degrees is committed")]
fn verify_4_180_committed(world: &mut ApplicationWorld) {
    assert_eq!(browser_circular_patterns(world).len(), 1);
    assert_eq!(world.edited_geometry().circles().len(), 4);
}

#[when("the user choose Edit Pattern from its browser context menu")]
fn choose_edit_pattern(world: &mut ApplicationWorld) {
    open_edit_pattern(world, 1);
}

#[then("its retained count and angle are displayed")]
fn retained_count_and_angle_displayed(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.count_text.starts_with('4'), "got {}", s.count_text);
    assert!(s.angle_text.starts_with("180"), "got {}", s.angle_text);
}

#[when("the user reverse its direction and click Cancel")]
fn reverse_and_cancel(world: &mut ApplicationWorld) {
    dispatch(world, GuiSketchCircularPatternAction::ToggleReverse);
    click_cancel(world);
}

#[then("its committed direction and four-circle distribution are restored")]
fn committed_direction_restored(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_circular_pattern.is_none());
    let before = MEM
        .with(|m| m.borrow().geometry_before.clone())
        .expect("before");
    assert_eq!(world.edited_geometry(), before);
}

#[then("its browser entry remains")]
fn browser_entry_remains(world: &mut ApplicationWorld) {
    assert_eq!(browser_circular_patterns(world).len(), 1);
}

// --- Scenario 04 ---

#[given(
    "the user creates and accepts an associative fitted pattern of the construction circle about the origin in this session"
)]
fn create_default_assoc_pattern(world: &mut ApplicationWorld) {
    open_circular_pattern(world);
    pick_circle(world, 0);
    pick_axis(world, [0.0, 0.0]);
    click_ok(world);
}

#[given("an associative circular pattern has been created")]
#[given("the user have exited the pattern editor")]
fn verify_pattern_created_and_closed(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_circular_pattern.is_none());
    assert_eq!(browser_circular_patterns(world).len(), 1);
}

#[then("the created pattern disappears")]
fn created_pattern_disappears(world: &mut ApplicationWorld) {
    assert!(browser_circular_patterns(world).is_empty());
    assert_eq!(world.edited_geometry().circles().len(), 1);
}

#[then("the visible distribution and pattern browser entry return")]
fn distribution_and_browser_entry_return(world: &mut ApplicationWorld) {
    assert_eq!(browser_circular_patterns(world).len(), 1);
    assert_eq!(world.edited_geometry().circles().len(), 6);
}

// --- Scenario 05 ---

#[when("the user retain count 6 and angle 360 degrees")]
fn retain_count_6_angle_360(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.count_text.starts_with('6'));
    assert!(s.angle_text.starts_with("360"));
}

#[when("the user retain Associative and Fitted checked and accept")]
fn retain_assoc_fitted_and_accept(world: &mut ApplicationWorld) {
    ensure_expanded(world);
    dispatch(world, GuiSketchCircularPatternAction::SetAssociative(true));
    dispatch(world, GuiSketchCircularPatternAction::SetFitted(true));
    click_ok(world);
}

#[then("five additional circles and distribution annotations appear")]
fn five_additional_circles_appear(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().circles().len(), 6);
    assert_eq!(browser_circular_patterns(world).len(), 1);
}

#[when("the user undo and immediately redo")]
fn undo_and_immediately_redo(world: &mut ApplicationWorld) {
    world.undo();
    assert_eq!(world.edited_geometry().circles().len(), 1);
    assert!(browser_circular_patterns(world).is_empty());
    world.redo();
}

#[then("the visible circular-array copies and annotations disappear and return")]
fn copies_disappear_and_return(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().circles().len(), 6);
    assert_eq!(browser_circular_patterns(world).len(), 1);
}

// --- Scenario 06 ---

#[when("the user set count 4 and angle 180 degrees with Associative and Fitted checked")]
fn set_4_180_assoc_fitted(world: &mut ApplicationWorld) {
    set_count(world, "4");
    set_angle(world, "180");
    ensure_expanded(world);
    dispatch(world, GuiSketchCircularPatternAction::SetAssociative(true));
    dispatch(world, GuiSketchCircularPatternAction::SetFitted(true));
    MEM.with(|m| m.borrow_mut().preview_before = Some(preview_circle_centers(world)));
}

#[then("four distinct circle positions span the half-turn about the selected center")]
fn four_distinct_positions(world: &mut ApplicationWorld) {
    assert_eq!(status(world).preview_occurrence_count, 4);
}

#[when("the user disable Fitted")]
fn disable_fitted(world: &mut ApplicationWorld) {
    if super::super::pattern_rectangular::shared_dispatch::disable_fitted(world) {
        return;
    }
    ensure_expanded(world);
    dispatch(world, GuiSketchCircularPatternAction::SetFitted(false));
}

#[then("only two circle positions are visually distinguishable")]
fn only_two_circle_positions(world: &mut ApplicationWorld) {
    assert_eq!(status(world).preview_occurrence_count, 2);
}

#[when("the user reenable Fitted and reverse direction")]
fn reenable_fitted_and_reverse(world: &mut ApplicationWorld) {
    dispatch(world, GuiSketchCircularPatternAction::SetFitted(true));
    dispatch(world, GuiSketchCircularPatternAction::ToggleReverse);
}

#[then("four distinct positions span the opposite half-turn")]
fn four_distinct_opposite_positions(world: &mut ApplicationWorld) {
    assert_eq!(status(world).preview_occurrence_count, 4);
    let after = preview_circle_centers(world);
    let before = MEM
        .with(|m| m.borrow().preview_before.clone())
        .unwrap_or_default();
    assert_ne!(
        after, before,
        "reversed half-turn must differ from original"
    );
}

#[when("the user accept")]
fn user_accept(world: &mut ApplicationWorld) {
    if super::diagnostics::window_geometry("Constraint Inference Scope").is_some() {
        let point = world
            .run_in_window("Constraint Inference Scope", "OK")
            .center();
        world.click(super::diagnostics::pointer_pixels(point));
        world.pump(Vec::new());
        return;
    }
    click_ok(world);
}

#[then(
    "three additional circles, the half-turn annotation, and a browser pattern entry are created"
)]
fn three_circles_annotation_and_browser(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().circles().len(), 4);
    assert_eq!(browser_circular_patterns(world).len(), 1);
}

#[then("the added circle representations retain construction-style outlines")]
fn added_circles_retain_construction(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    for circle in geom.circles() {
        assert!(geom.is_construction(circle.id).expect("construction"));
    }
}

// --- Scenarios 17, 18, 19 ---

#[given(
    "the user opens Circular Pattern and selects the independent horizontal line and sketch origin"
)]
fn open_select_line_and_origin(world: &mut ApplicationWorld) {
    open_circular_pattern(world);
    pick_independent_line(world);
    pick_axis(world, [0.0, 0.0]);
}

#[given("the independent horizontal line is selected as Geometry")]
#[given("the origin is selected as Axis")]
fn verify_line_and_origin(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.selection_count >= 1);
    assert!(s.has_axis);
}

#[when("the options show count6 and angle360 degrees")]
fn options_show_6_360(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.count_text.starts_with('6'));
    assert!(s.angle_text.starts_with("360"));
}

#[when("Fitted is cleared and OK is clicked")]
fn clear_fitted_and_ok(world: &mut ApplicationWorld) {
    ensure_expanded(world);
    dispatch(world, GuiSketchCircularPatternAction::SetFitted(false));
    assert_eq!(status(world).preview_occurrence_count, 1);
    click_ok(world);
}

#[then("a circular pattern browser entry is created")]
fn circular_pattern_entry_created(world: &mut ApplicationWorld) {
    assert_eq!(browser_circular_patterns(world).len(), 1);
}

#[then("only the seed-side line position is visually distinguishable")]
fn only_seed_side_line_distinguishable(world: &mut ApplicationWorld) {
    let pat = world
        .edited_geometry()
        .circular_patterns()
        .last()
        .expect("pattern")
        .clone();
    assert!(!pat.definition.fitted);
}

#[then("reopening retains 6 ul and 360,00 deg with Fitted cleared")]
fn reopening_retains_6_360_unfitted(world: &mut ApplicationWorld) {
    open_edit_pattern(world, 1);
    let s = status(world);
    assert!(s.count_text.starts_with('6'));
    assert!(s.angle_text.starts_with("360"));
    assert!(!s.fitted);
    click_cancel(world);
}

#[given(
    "the user creates and accepts a line pattern about the origin with count 6, angle 360 degrees and Fitted off, then reopens its editor"
)]
fn create_unfitted_line_pattern_and_reopen(world: &mut ApplicationWorld) {
    open_circular_pattern(world);
    pick_independent_line(world);
    pick_axis(world, [0.0, 0.0]);
    ensure_expanded(world);
    dispatch(world, GuiSketchCircularPatternAction::SetFitted(false));
    click_ok(world);
    MEM.with(|m| m.borrow_mut().geometry_before = Some(world.edited_geometry()));
    open_edit_pattern(world, 1);
}

#[given("the accepted line pattern has count6 and angle360 with Fitted cleared")]
fn verify_unfitted_line_pattern_open(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.count_text.starts_with('6'));
    assert!(s.angle_text.starts_with("360"));
    assert!(!s.fitted);
}

#[when("Fitted is enabled and accepted")]
fn enable_fitted_and_accept(world: &mut ApplicationWorld) {
    ensure_expanded(world);
    dispatch(world, GuiSketchCircularPatternAction::SetFitted(true));
    click_ok(world);
    MEM.with(|m| m.borrow_mut().geometry_after = Some(world.edited_geometry()));
}

#[then("six separated line positions appear around the origin")]
fn six_separated_lines(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    let pat = geom.circular_patterns().last().expect("pattern");
    assert!(pat.definition.fitted);
    assert_eq!(pat.members.len(), 5);
}

#[then("the seed-side appearance returns")]
fn seed_side_appearance_returns(world: &mut ApplicationWorld) {
    let before = MEM
        .with(|m| m.borrow().geometry_before.clone())
        .expect("before");
    assert_eq!(world.edited_geometry(), before);
}

#[then("the distributed line positions return")]
fn distributed_lines_return(world: &mut ApplicationWorld) {
    let after = MEM
        .with(|m| m.borrow().geometry_after.clone())
        .expect("after");
    assert_eq!(world.edited_geometry(), after);
}

#[given("the user opens Circular Pattern with no geometry or axis selected")]
fn open_empty_circular_pattern(world: &mut ApplicationWorld) {
    open_circular_pattern(world);
}

#[given("a clicked circle crosses the rectangle right edge")]
#[given("a separate sketch point is placed inside the rectangle")]
fn verify_boundary_sources_geometry(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    assert!(!geom.circles().is_empty());
    assert!(geom.lines().len() >= 5);
}

#[when("the circle is selected as Geometry and the point as Axis")]
fn select_circle_and_interior_point(world: &mut ApplicationWorld) {
    let center = interior_point(world);
    pick_circle(world, 0);
    pick_axis(world, center);
}

#[then("count6 and angle360 become enabled with six distinct circle previews")]
fn count_6_angle_360_six_distinct_circles(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.has_axis);
    assert!(s.count_text.starts_with('6'));
    assert!(s.angle_text.starts_with("360"));
    assert_eq!(s.preview_occurrence_count, 6);
}
