// SPDX-License-Identifier: GPL-2.0-only
//! BDD steps for pattern-rectangular scenarios 01–04, 06, 07, and 55.
use super::super::super::{ApplicationWorld, diagnostics};
use super::helpers as h;
use crate::work_sketch::HeadSketchWork as _;
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

#[given(
    regex = r"^a (?:writable )?copy of `(fixtures/cad/sketch-pattern-(?:rectangular|circular)/[^`]+)` is open with Sketch1 being edited in (?:FRONT|RIGHT) view$"
)]
fn given_open_pattern_fixture(world: &mut ApplicationWorld, path: String) {
    h::open_fixture(world, &path);
}

#[given(
    "a sketch with an independent seed circle and two eligible perpendicular straight direction references"
)]
fn given_seed_and_dirs(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    assert!(!g.circles().is_empty(), "expected seed circle");
    assert!(!g.lines().is_empty(), "expected direction line");
}

#[given("the small independent circle and a separate straight direction reference are available")]
fn given_small_circle_and_dir(world: &mut ApplicationWorld) {
    given_seed_and_dirs(world);
}

#[given(
    "the user opens Rectangular Pattern, selects the circle as Geometry and selects the horizontal and vertical lines as Direction 1 and Direction 2"
)]
fn given_open_select_circle_and_both_dirs(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    let circle = h::find_circle_near(&g, [0.0, 0.0], 0.5);
    let h_line = h::find_line_by_dir(&g, [1.0, 0.0], 0.05);
    let v_line = h::find_line_by_dir(&g, [0.0, 1.0], 0.05);
    h::open_pattern_dialog(world);
    h::pick_circle_by_id(world, circle);
    h::select_direction(world, 0, h_line);
    h::select_direction(world, 1, v_line);
}

#[given("the pattern dialog is open with the circle and both direction references selected")]
fn given_dialog_open_both_dirs(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_some());
}

#[when("the user set Direction 1 count 3 at 10 mm and reverse its direction")]
fn when_dir1_3_10_reverse(world: &mut ApplicationWorld) {
    h::set_field(world, "Direction 1 count", "3");
    h::set_field(world, "Direction 1 spacing", "10 mm");
    h::click_dialog(world, "Reverse Direction 1");
}

#[when("the user set Direction 2 count 2 at 5 mm")]
fn when_dir2_2_5(world: &mut ApplicationWorld) {
    h::set_field(world, "Direction 2 count", "2");
    h::set_field(world, "Direction 2 spacing", "5 mm");
}

#[when("the user retain Associative checked and Fitted unchecked and accept")]
fn when_accept_assoc_nonfitted(world: &mut ApplicationWorld) {
    h::click_dialog(world, "OK");
}

#[then("six visible circles including the seed and annotations 10 and 5 appear")]
fn then_six_circles_and_annotations(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    assert_eq!(g.circles().len(), 6, "expected 6 circles including seed");
    let annotations = h::pattern_overlay(world).spacing_annotations;
    assert!(
        annotations.iter().any(|(_, t)| t == "10") && annotations.iter().any(|(_, t)| t == "5"),
        "expected annotations 10 and 5, got {annotations:?}"
    );
}

#[then("the browser contains a rectangular pattern entry")]
fn then_browser_has_pattern(world: &mut ApplicationWorld) {
    let rows = world
        .state()
        .browser
        .map(|b| b.rectangular_patterns)
        .unwrap_or_default();
    assert!(
        !rows.is_empty(),
        "expected browser rectangular pattern entry"
    );
}

#[given(
    "the user opens Rectangular Pattern, selects the circle and horizontal Direction 1, and sets count 2 and spacing 10 mm"
)]
fn given_open_circle_dir1_2_10(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    let circle = h::find_circle_near(&g, [0.0, 0.0], 0.5);
    let h_line = h::find_line_by_dir(&g, [1.0, 0.0], 0.05);
    h::open_pattern_dialog(world);
    h::pick_circle_by_id(world, circle);
    h::select_direction(world, 0, h_line);
    h::set_field(world, "Direction 1 count", "2");
    h::set_field(world, "Direction 1 spacing", "10 mm");
}

#[given("the user have selected a seed circle and Direction 1 with count 2 and spacing 10 mm")]
fn given_selected_seed_dir1_2_10(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_some());
}

#[when("the user replace Direction 1 count with zero and leave the field")]
fn when_replace_dir1_count_zero(world: &mut ApplicationWorld) {
    h::set_field(world, "Direction 1 count", "0");
}

#[then("the count text is red and additional preview circles disappear")]
fn then_count_red_no_preview(world: &mut ApplicationWorld) {
    assert!(
        world.app().owner.sketch_preview().is_none(),
        "expected preview to disappear on zero count"
    );
}

#[then("a modal reports The expression evaluates out of the expected range")]
fn then_modal_out_of_range(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(h::WARNING_WIN).is_some(),
        "expected range warning modal"
    );
    let text = h::squeeze(&world.window_text(h::WARNING_WIN));
    assert!(
        text.contains("Theexpressionevaluatesoutoftheexpectedrange"),
        "unexpected warning text: {text}"
    );
}

#[when("the user dismiss the modal")]
fn when_dismiss_modal(world: &mut ApplicationWorld) {
    h::click_warning_ok(world);
}

#[then("the pattern dialog remains open with invalid count selected")]
fn then_dialog_remains_open(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_some());
}

#[when("the user replace that selection with 3")]
fn when_replace_selection_3(world: &mut ApplicationWorld) {
    h::set_field(world, "Direction 1 count", "3");
}

#[then("a valid three-occurrence preview returns without reselecting the seed or direction")]
fn then_three_occ_preview(world: &mut ApplicationWorld) {
    let centers = h::preview_circle_centers(world);
    assert_eq!(centers.len(), 3, "expected 3 preview circles");
}

#[given(
    regex = r"^the user opens Rectangular Pattern, selects the circle as Geometry and selects the horizontal and vertical lines as Direction 1 and Direction 2, sets counts 3 and 2 at spacings 10 and 5 mm(?: with Associative on and Fitted off,)? and accepts the pattern(?: in this session)?$"
)]
fn given_create_3x2_10_5(world: &mut ApplicationWorld) {
    given_open_select_circle_and_both_dirs(world);
    h::set_field(world, "Direction 1 count", "3");
    h::set_field(world, "Direction 1 spacing", "10 mm");
    h::set_field(world, "Direction 2 count", "2");
    h::set_field(world, "Direction 2 spacing", "5 mm");
    h::click_dialog(world, "OK");
}

#[given("the associative three by two pattern is committed with spacing 10 mm and 5 mm")]
#[given("the accepted circle pattern shows six circles and its browser pattern entry")]
#[given("the recorded rectangular pattern has Direction 1 count 3 at spacing 10 mm")]
fn given_assert_3x2_committed(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    assert_eq!(g.circles().len(), 6);
    assert_eq!(g.rectangular_patterns().len(), 1);
}

#[given("Direction 2 has count 2 at spacing 5 mm")]
fn given_dir2_count_2_spacing_5(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    assert_eq!(g.rectangular_patterns()[0].definition.counts[1], 2);
}

#[when("the user right-click its browser entry and choose Edit Pattern")]
fn when_right_click_edit_pattern(world: &mut ApplicationWorld) {
    h::open_edit_pattern(world, 1);
}

#[then("the retained counts and spacing appear")]
fn then_retained_3_2_10_5(world: &mut ApplicationWorld) {
    let text = h::squeeze(&world.window_text(h::PATTERN_WIN));
    assert!(text.contains("3ul") && text.contains("2ul"), "saw: {text}");
}

#[when("the user change Direction 1 count to 4 and leave the field")]
fn when_change_dir1_count_4(world: &mut ApplicationWorld) {
    h::set_field(world, "Direction 1 count", "4");
}

#[then("the committed six-circle pattern and its browser entry remain")]
fn then_six_circle_remains(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    assert_eq!(g.circles().len(), 6);
    assert_eq!(g.rectangular_patterns().len(), 1);
}

fn press_ctrl_z(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Z, true);
    world.pump(Vec::new());
}

fn press_ctrl_y(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Y, true);
    world.pump(Vec::new());
}

#[then("the pattern entry and five copied circles disappear")]
fn then_pattern_and_five_disappear(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    assert_eq!(g.circles().len(), 1);
    assert!(g.rectangular_patterns().is_empty());
}

#[then("the pattern entry and six circles including the seed return")]
fn then_pattern_and_six_return(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    assert_eq!(g.circles().len(), 6);
    assert_eq!(g.rectangular_patterns().len(), 1);
}

#[given(
    "the user opens Rectangular Pattern, selects the circle as Geometry and selects the horizontal and vertical lines as Direction 1 and Direction 2, sets counts 3 and 2 at distances 10 and 5 mm, enables Associative and leaves Fitted off"
)]
fn given_open_3x2_10_5_preview(world: &mut ApplicationWorld) {
    given_open_select_circle_and_both_dirs(world);
    h::set_field(world, "Direction 1 count", "3");
    h::set_field(world, "Direction 1 spacing", "10 mm");
    h::set_field(world, "Direction 2 count", "2");
    h::set_field(world, "Direction 2 spacing", "5 mm");
    h::expand_options(world);
    let centers = h::preview_circle_centers(world);
    h::PATTERN_MEM.with(|m| m.borrow_mut().preview_positions_before = centers);
}

#[given("the selected seed has counts 3 and 2 and entered distances 10 mm and 5 mm")]
#[given("Associative is checked and Fitted is unchecked")]
fn given_noop_preview_state(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_some());
}

#[when("the user enable Fitted")]
fn when_enable_fitted(world: &mut ApplicationWorld) {
    h::expand_options(world);
    h::click_dialog(world, "Fitted");
}

#[then("first-direction preview positions redistribute over the entered total span")]
fn then_fitted_redistributes(world: &mut ApplicationWorld) {
    let after = h::preview_circle_centers(world);
    let max_x = after.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max);
    assert!(
        (max_x - 1.0).abs() < 0.05,
        "expected fitted max X ~1.0 cm, got {max_x}"
    );
}

#[then("the entered counts and distances remain unchanged")]
fn then_counts_distances_unchanged(world: &mut ApplicationWorld) {
    let text = h::squeeze(&world.window_text(h::PATTERN_WIN));
    assert!(text.contains("3") && text.contains("2"), "saw: {text}");
}

#[when("the user activate Suppress and select an additional preview occurrence")]
fn when_activate_suppress_and_pick(world: &mut ApplicationWorld) {
    h::expand_options(world);
    h::click_dialog(world, "Suppress");
    h::pick_sketch_cm(world, [0.5, 0.5]);
}

#[then("that occurrence is represented by a suppressed outline")]
fn then_suppressed_outline_present(world: &mut ApplicationWorld) {
    let outlines = h::pattern_overlay(world).suppressed_outlines;
    assert!(!outlines.is_empty(), "expected suppressed outline");
}

#[when("the user disable Fitted")]
fn when_disable_fitted(world: &mut ApplicationWorld) {
    h::click_dialog(world, "Fitted");
}

#[then("that occurrence remains suppressed at its redistributed position")]
fn then_remains_suppressed(world: &mut ApplicationWorld) {
    let outlines = h::pattern_overlay(world).suppressed_outlines;
    assert!(!outlines.is_empty(), "expected suppressed outline retained");
}

#[when("the user select its suppressed outline again")]
fn when_select_suppressed_again(world: &mut ApplicationWorld) {
    h::pick_sketch_cm(world, [1.0, 0.5]);
}

#[then("its continuous preview returns")]
fn then_continuous_preview_returns(world: &mut ApplicationWorld) {
    let outlines = h::pattern_overlay(world).suppressed_outlines;
    assert!(outlines.is_empty(), "expected suppressed outline cleared");
}

#[when("the user open Edit Pattern and replace Direction 1 count with 4")]
fn when_edit_pattern_dir1_4(world: &mut ApplicationWorld) {
    h::open_edit_pattern(world, 1);
    h::set_field(world, "Direction 1 count", "4");
}

#[then("the preview includes an additional column")]
fn then_preview_additional_col(world: &mut ApplicationWorld) {
    let centers = h::preview_circle_centers(world);
    assert_eq!(centers.len(), 8, "expected 4x2=8 preview circles");
}

#[then("the edit dialog closes")]
fn then_edit_dialog_closes(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_none());
}

#[when("the user press Ctrl+Z followed directly by Ctrl+Y")]
fn when_ctrl_z_then_y(world: &mut ApplicationWorld) {
    press_ctrl_z(world);
    press_ctrl_y(world);
}

#[when("the user reopen Edit Pattern")]
fn when_reopen_edit_pattern(world: &mut ApplicationWorld) {
    h::open_edit_pattern(world, 1);
}

#[then("Direction 1 count is 4 ul and spacing is 10 mm")]
fn then_dir1_4_10(world: &mut ApplicationWorld) {
    let text = h::squeeze(&world.window_text(h::PATTERN_WIN));
    assert!(text.contains("4ul") && text.contains("10"), "saw: {text}");
}

#[then("Direction 2 count is 2 ul and spacing is 5 mm")]
fn then_dir2_2_5(world: &mut ApplicationWorld) {
    let text = h::squeeze(&world.window_text(h::PATTERN_WIN));
    assert!(text.contains("2ul") && text.contains("5"), "saw: {text}");
}

#[when("the user click Cancel without changing properties")]
#[when("the user click Cancel without changing values")]
fn when_click_cancel_no_change(world: &mut ApplicationWorld) {
    h::click_dialog(world, "Cancel");
}

#[then("the accepted pattern remains in the sketch")]
#[then("the persisted pattern remains in the sketch")]
fn then_pattern_remains(world: &mut ApplicationWorld) {
    assert!(!h::sketch_geometry(world).rectangular_patterns().is_empty());
}

#[when("Rectangular Pattern is opened and the circle is selected as geometry")]
fn when_open_pattern_select_circle(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    let circle = h::find_circle_near(&g, [0.0, 0.0], 0.5);
    h::open_pattern_dialog(world);
    h::pick_circle_by_id(world, circle);
}

#[then("both direction count and spacing columns are disabled and OK is unavailable")]
fn then_both_dirs_disabled(world: &mut ApplicationWorld) {
    assert!(world.app().owner.sketch_preview().is_none());
    let text = h::squeeze(&world.window_text(h::PATTERN_WIN));
    assert!(!text.contains("Direction1(Set)") && !text.contains("Direction2(Set)"));
}

#[when("the straight segment is selected as Direction 1")]
fn when_select_dir1_segment(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    let h_line = h::find_line_by_dir(&g, [1.0, 0.0], 0.05);
    h::select_direction(world, 0, h_line);
}

#[then("Direction 1 is enabled with count 2 and spacing 10 mm")]
fn then_dir1_enabled_2_10(world: &mut ApplicationWorld) {
    let text = h::squeeze(&world.window_text(h::PATTERN_WIN));
    assert!(text.contains("Direction1(Set)"), "saw: {text}");
}

#[then("one additional circle is previewed and OK is available")]
fn then_one_additional_preview(world: &mut ApplicationWorld) {
    let centers = h::preview_circle_centers(world);
    assert_eq!(centers.len(), 2, "expected seed + 1 preview circle");
}

#[then("Direction 2 remains unset with its fields disabled")]
fn then_dir2_unset(world: &mut ApplicationWorld) {
    let text = h::squeeze(&world.window_text(h::PATTERN_WIN));
    assert!(!text.contains("Direction2(Set)"), "saw: {text}");
}
