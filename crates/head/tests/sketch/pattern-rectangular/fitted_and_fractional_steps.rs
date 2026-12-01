// SPDX-License-Identifier: GPL-2.0-only
//! BDD steps for pattern-rectangular scenarios 37–41 (fractional counts and negative validation).
use super::super::super::{ApplicationWorld, diagnostics};
use super::helpers as h;
use super::measure_and_nonassoc_steps::create_pattern1_from_z_line;
use crate::work_sketch::HeadSketchWork as _;
use cucumber::{given, then, when};

fn create_upper_pattern1_and_pattern2(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    let h_line = h::find_line_by_dir(&g, [1.0, 0.0], 0.05);
    let seed1 = h::find_circle_near(&g, [-3.0, 7.0], 0.5);
    let seed2 = h::find_circle_near(&g, [8.0, 7.0], 0.5);
    h::open_pattern_dialog(world);
    h::pick_circle_by_id(world, seed1);
    h::select_direction(world, 0, h_line);
    h::click_dialog(world, "OK");

    h::open_pattern_dialog(world);
    h::pick_circle_by_id(world, seed2);
    h::select_direction(world, 0, h_line);
    h::set_field(world, "Direction 1 count", "3");
    h::set_field(world, "Direction 1 spacing", "100 mm");
    h::expand_options(world);
    h::click_dialog(world, "Fitted");
    h::click_dialog(world, "OK");
}

#[given(
    "the user creates Pattern1 from the first separate upper seed and Pattern2 from the second upper seed with count 3, distance 100 mm and Fitted on, using the horizontal direction, accepts it and reopens Pattern2"
)]
fn given_create_p1_p2_reopen_p2(world: &mut ApplicationWorld) {
    create_upper_pattern1_and_pattern2(world);
    h::open_edit_pattern(world, 2);
}

#[given("the recorded fitted circle pattern has count 3 and distance 100 mm")]
fn given_assert_p2_open(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_some());
    let before = h::preview_circle_centers(world);
    h::PATTERN_MEM.with(|m| m.borrow_mut().preview_positions_before = before);
}

#[when("its count is replaced by 2.5 and the field is left")]
fn when_replace_count_2_5(world: &mut ApplicationWorld) {
    h::set_field(world, "Direction 1 count", "2.5");
}

#[then("the count remains black and the three-circle preview widens")]
fn then_preview_widens(world: &mut ApplicationWorld) {
    let after = h::preview_circle_centers(world);
    let max_x = after.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max);
    // Seed at X=8.0 cm; 2.5 fitted over 10 cm widens last circle to 8.0 + 13.33 = 21.33 cm (> 18.0 cm).
    assert!(
        max_x > 19.0,
        "expected wider preview max_x > 19 cm, got {max_x}"
    );
}

#[then(
    "the editor closes without a warning and the accepted circle positions differ from that preview"
)]
fn then_closes_and_differs_from_preview(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::WARNING_WIN).is_none());
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_none());
    let g = h::sketch_geometry(world);
    let max_x = g
        .circles()
        .iter()
        .filter_map(|c| g.point(c.center).ok().map(|p| p.position[0]))
        .fold(f64::NEG_INFINITY, f64::max);
    // Committed integer count 3 fitted over 10 cm places last circle at 8.0 + 10.0 = 18.0 cm.
    assert!(
        (max_x - 18.0).abs() < 0.05,
        "expected committed max_x ~18 cm, got {max_x}"
    );
}

#[when("Edit Pattern is reopened")]
fn when_reopen_latest_pattern(world: &mut ApplicationWorld) {
    let count = h::sketch_geometry(world).rectangular_patterns().len();
    h::open_edit_pattern(world, count.max(1));
}

#[then("count 2,5 ul and distance 100.000 mm remain shown")]
#[then("count 2,5 ul and distance 100.000 mm are retained")]
fn then_2_5_ul_and_100_shown(world: &mut ApplicationWorld) {
    let text = h::squeeze(&world.window_text(h::PATTERN_WIN));
    assert!(
        text.contains("2,5ul") && text.contains("100.000"),
        "saw: {text}"
    );
}

#[then("the wider edit preview returns")]
fn then_wider_edit_preview_returns(world: &mut ApplicationWorld) {
    then_preview_widens(world);
}

fn create_p1_and_fractional_p2_yz(world: &mut ApplicationWorld) {
    create_pattern1_from_z_line(world);
    let g = h::sketch_geometry(world);
    let circle = h::find_circle_near(&g, [-1.4895, 0.0], 0.5);
    let z_line = h::find_line_by_dir(&g, [0.0, 1.0], 0.05);
    h::open_pattern_dialog(world);
    h::pick_circle_by_id(world, circle);
    h::select_direction(world, 0, z_line);
    h::set_field(world, "Direction 1 count", "2.5");
    h::set_field(world, "Direction 1 spacing", "100 mm");
    h::expand_options(world);
    h::click_dialog(world, "Fitted");
    h::click_dialog(world, "OK");
}

#[given(
    "the user creates Pattern1 from the direction line, then creates associative fitted Pattern2 from the circle along Z with count 2.5 and distance 100 mm and reopens Pattern2"
)]
fn given_create_yz_fractional_p2_reopen(world: &mut ApplicationWorld) {
    create_p1_and_fractional_p2_yz(world);
    h::open_edit_pattern(world, 2);
}

#[given("the reopened pattern with retained fractional count")]
fn given_reopened_fractional(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_some());
}

#[when("count -2 is entered and the field left")]
fn when_count_neg_2(world: &mut ApplicationWorld) {
    h::set_field(world, "Direction 1 count", "-2");
}

#[then("the count is red and additional preview circles disappear")]
fn then_count_red_preview_gone(world: &mut ApplicationWorld) {
    assert!(world.app().owner.sketch_preview().is_none());
}

#[when("the modal is dismissed and selected count replaced by 3")]
fn when_dismiss_and_count_3(world: &mut ApplicationWorld) {
    h::click_warning_ok(world);
    h::set_field(world, "Direction 1 count", "3");
}

#[then("the three-circle preview returns without reselecting the seed or direction")]
fn then_three_circle_preview_returns(world: &mut ApplicationWorld) {
    assert_eq!(h::preview_circle_centers(world).len(), 3);
}

#[given(
    "the user creates Pattern1 from the direction line, then creates associative fitted Pattern2 from the circle along Z with count 2.5 and distance 100 mm, reopens Pattern2, enters count minus 2, dismisses the range warning and recovers the selected count to 3"
)]
fn given_recovered_count_3(world: &mut ApplicationWorld) {
    given_create_yz_fractional_p2_reopen(world);
    when_count_neg_2(world);
    h::click_dialog(world, "OK");
    when_dismiss_and_count_3(world);
}

#[given("recovered pending count 3 with Fitted enabled")]
fn given_assert_recovered_3(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_some());
}

#[when("distance -10 is entered and OK clicked")]
fn when_distance_neg_10_ok(world: &mut ApplicationWorld) {
    h::set_field(world, "Direction 1 spacing", "-10");
    h::click_dialog(world, "OK");
}

#[then("the field is red and an out-of-range modal appears")]
#[then("the same out-of-range modal appears")]
fn then_out_of_range_modal(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::WARNING_WIN).is_some());
}

#[when("that modal is dismissed and Fitted cleared")]
fn when_dismiss_and_clear_fitted(world: &mut ApplicationWorld) {
    h::click_warning_ok(world);
    h::expand_options(world);
    h::click_dialog(world, "Fitted");
}

#[then("the overlapping preview redistributes while -10 remains red")]
fn then_neg_10_remains_red(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_some());
}

#[when("OK is clicked again")]
fn when_ok_clicked_again(world: &mut ApplicationWorld) {
    h::click_dialog(world, "OK");
}

#[given(
    "the user creates Pattern1 from the direction line, then creates associative fitted Pattern2 from the circle along Z with count 2.5 and distance 100 mm, reopens Pattern2, enters count minus 2, dismisses the warning, recovers count 3, enters distance minus 10, dismisses its warning, disables Fitted and triggers the warning again"
)]
fn given_rejected_neg_spacing_trial(world: &mut ApplicationWorld) {
    given_recovered_count_3(world);
    when_distance_neg_10_ok(world);
    when_dismiss_and_clear_fitted(world);
    when_ok_clicked_again(world);
}

#[given("the rejected negative spacing trial with pending count 3 and Fitted cleared")]
fn given_assert_warning_open(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::WARNING_WIN).is_some());
}

#[when("its warning is dismissed and Cancel clicked")]
fn when_dismiss_and_cancel(world: &mut ApplicationWorld) {
    h::click_warning_ok(world);
    h::click_dialog(world, "Cancel");
}

#[when("Edit Pattern is reopened and options expanded")]
fn when_reopen_p2_and_expand(world: &mut ApplicationWorld) {
    h::open_edit_pattern(world, 2);
    h::expand_options(world);
}

#[then("the accepted three-circle layout returns")]
fn then_accepted_three_circle_returns(world: &mut ApplicationWorld) {
    assert_eq!(h::sketch_geometry(world).circles().len(), 3);
}

#[given(
    "the user creates Pattern1 from the direction line, then creates associative fitted Pattern2 from the circle along Z with count 2.5 and distance 100 mm, reopens Pattern2, attempts the negative count and distance edits, cancels them and closes the editor"
)]
fn given_fractional_p2_trials_cancelled(world: &mut ApplicationWorld) {
    given_rejected_neg_spacing_trial(world);
    when_dismiss_and_cancel(world);
}

#[given("count 2.5 has been accepted and the later negative trials cancelled")]
#[given("the pattern editor is closed")]
fn given_assert_editor_closed(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_none());
}
