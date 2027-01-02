// SPDX-License-Identifier: GPL-2.0-only
//! Rebuild and smooth surface steps (#4304). Each step uses the panel of the tool, and each result is
//! read from the surface (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            edit_panel,
            geometry_probe::distance,
            shared::click_ui_widget,
            tool_picks::{accept, made},
            tool_windows::fill_field,
            transform::known_patch::{
                CvMotion, deviation_mm, keep_cvs, keep_shape, motions, open_on_surface,
                shaped_patch, spline,
            },
        },
        expect,
        part::panel_scroll::reveal,
        shell::open_pinned_in_live_window,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::types::BSplineSurfaceDef;

const REBUILD: &str = "Surface.Rebuild";
const SMOOTH: &str = "Surface.Fair";
const RATIONAL: &str = "fixtures/cad/advanced-surfacing/rational-patch.opd";
const ACHIEVED: &str = "Achieved Deviation";
const LIMIT: &str = "Max Deviation";
/// Largest distance in cm between two positions of one CV that did not move.
const SAME_CV_CM: f64 = 1e-6; // tol:display

/// A patch with bumps of 5 mm, which one span in each direction cannot follow.
fn bumpy_patch(world: &mut BddWorld) {
    shaped_patch(world, 7, |x, y| {
        let height = 0.5 * f64::from(x).sin() * f64::from(y).cos();
        [2.0 * f64::from(x), 2.0 * f64::from(y), height]
    });
    keep_shape(world);
}

fn fill(world: &mut BddWorld, field: &str, value: &str) {
    reveal(world, field);
    fill_field(world, field, value);
}

#[given("Rebuild Surface is active with Rebuild Type Rebuild")]
fn given_rebuild_surface_active(world: &mut BddWorld) {
    keep_shape(world);
    open_on_surface(world, REBUILD);
}

#[when("I set degree 5 x 5 with 2 x 2 spans and confirm")]
fn when_set_degree_5x5_2x2_spans(world: &mut BddWorld) {
    for (field, value) in [
        ("Degree U", "5"),
        ("Degree V", "5"),
        ("Spans U", "2"),
        ("Spans V", "2"),
    ] {
        fill(world, field, value);
    }
    accept(world);
}

/// Number of spans of a knot vector: the steps between two different knots.
fn spans(knots: &[f64]) -> usize {
    knots
        .windows(2)
        .filter(|pair| pair[1] - pair[0] > 1e-9)
        .count()
}

fn shape(surface: &BSplineSurfaceDef) -> [usize; 4] {
    let count = |knots: &Option<Vec<f64>>| spans(knots.as_deref().unwrap_or_default());
    let degree = |of: i64| usize::try_from(of).expect("a degree");
    [
        degree(surface.degree_u),
        degree(surface.degree_v),
        count(&surface.knots_u),
        count(&surface.knots_v),
    ]
}

#[then("the result is degree 5 x 5 with 2 x 2 spans")]
fn then_result_is_degree_5x5_2x2_spans(world: &mut BddWorld) {
    assert_eq!(shape(&spline(world)), [5, 5, 2, 2], "degrees and spans");
}

/// The number in mm that Edit Feature shows for the accepted feature. The panel closes again.
fn achieved_deviation(world: &mut BddWorld) -> f64 {
    let feature = made(world);
    edit_panel::open(world, &feature);
    reveal(world, ACHIEVED);
    let shown = expect::number_in_field(world, ACHIEVED);
    edit_panel::close_with(world, "Cancel");
    shown
}

/// The panel of the feature shows a number that is not less than the measured distance.
#[then("its maximum deviation from the original is reported")]
fn then_max_deviation_reported(world: &mut BddWorld) {
    let measured = deviation_mm(world);
    let shown = achieved_deviation(world);
    assert!(
        shown > 0.0 && shown + 1e-3 >= measured,
        "shown {shown} mm, measured {measured} mm"
    );
}

fn has_equal_weights(surface: &BSplineSurfaceDef) -> bool {
    let weights = surface.weights.as_deref().unwrap_or_default();
    weights.iter().all(|weight| (weight - 1.0).abs() < 1e-12)
}

#[given("Rebuild Surface with Rebuild Type Non-rational")]
fn given_rebuild_non_rational(world: &mut BddWorld) {
    open_pinned_in_live_window(world, RATIONAL);
    let start = spline(world);
    assert!(
        !has_equal_weights(&start),
        "expected a rational patch, got {start:?}"
    );
    open_on_surface(world, REBUILD);
    reveal(world, "Non-Rational");
    click_ui_widget(world, "Non-Rational");
    expect::widget_checked(world, &["Non-Rational"], true);
}

#[when("I rebuild the rational patch")]
fn when_rebuild_rational_patch(world: &mut BddWorld) {
    accept(world);
}

#[then("all control point weights equal 1")]
fn then_all_control_point_weights_equal_1(world: &mut BddWorld) {
    let result = spline(world);
    assert_eq!(shape(&result)[..2], [3, 3], "the degrees of the panel");
    assert!(has_equal_weights(&result), "{:?}", result.weights);
}

#[given("Reduce Spans with Tolerance 0.01")]
fn given_reduce_spans_tol_001(world: &mut BddWorld) {
    bumpy_patch(world);
    open_on_surface(world, REBUILD);
    fill(world, LIMIT, "0.01 mm");
}

#[when("I rebuild a surface")]
fn when_rebuild_a_surface(world: &mut BddWorld) {
    accept(world);
    let feature = made(world);
    let row = world.right_click_widget(&feature);
    row.unwrap_or_else(|e| panic!("right-click the feature: {e}"));
    let edit = world.click_widget_with_role("Edit Feature", "list item");
    edit.unwrap_or_else(|e| panic!("click Edit Feature: {e}"));
}

/// The number is true only when the surface is also as near as that to the original.
#[then("a Max Deviation value of at most 0.01 mm is shown")]
fn then_max_deviation_at_most_001_mm(world: &mut BddWorld) {
    reveal(world, LIMIT);
    let shown = expect::number_in_field(world, LIMIT);
    let measured = deviation_mm(world);
    assert!(
        shown <= 0.01 + 1e-9 && measured <= shown + 1e-6,
        "shown {shown} mm, measured {measured} mm"
    );
}

/// The Lock Boundary field of the panel holds the edges.
fn open_smooth(world: &mut BddWorld) {
    keep_cvs(world);
    open_on_surface(world, SMOOTH);
    expect::widget_checked(world, &["Lock Boundary"], true);
}

#[given("Smooth is active with Fixed Edges on and Check Deviation on")]
fn given_smooth_fixed_edges_check_dev(world: &mut BddWorld) {
    keep_shape(world);
    open_smooth(world);
}

#[when("I apply three smoothing steps")]
fn when_apply_three_smoothing_steps(world: &mut BddWorld) {
    fill(world, "Iterations", "3");
    accept(world);
}

fn is_moved(motion: &CvMotion) -> bool {
    distance(motion.by, [0.0; 3]) > SAME_CV_CM
}

/// The CVs of the first and the last row and column stay, and other CVs move.
#[then("boundary CVs do not move")]
#[then("the boundary CVs have not moved")]
fn then_boundary_cvs_do_not_move(world: &mut BddWorld) {
    let surface = spline(world);
    let [rows, columns] =
        [surface.poles_u, surface.poles_v].map(|n| usize::try_from(n).expect("a count"));
    let is_side = |index: usize| {
        let (row, column) = (index / columns, index % columns);
        row == 0 || column == 0 || row + 1 == rows || column + 1 == columns
    };
    let all = motions(world);
    let (side, inner): (Vec<_>, Vec<_>) = all
        .iter()
        .enumerate()
        .partition(|(index, _)| is_side(*index));
    let moved: Vec<_> = side.iter().filter(|(_, motion)| is_moved(motion)).collect();
    assert!(moved.is_empty(), "boundary CVs that moved: {moved:?}");
    assert!(
        inner.iter().any(|(_, motion)| is_moved(motion)),
        "no CV moved: {inner:?}"
    );
}

#[then("the displayed maximum deviation updates after each step")]
fn then_displayed_max_deviation_updates_each_step(world: &mut BddWorld) {
    let after_three = checked_deviation(world);
    let feature = made(world);
    edit_panel::open(world, &feature);
    fill(world, "Iterations", "4");
    edit_panel::close_with(world, "OK");
    let after_four = checked_deviation(world);
    assert!(
        after_four > after_three,
        "one more step: shown {after_three} mm, then {after_four} mm"
    );
}

/// The shown deviation, which must be the distance that the surface has from its first shape.
fn checked_deviation(world: &mut BddWorld) -> f64 {
    let measured = deviation_mm(world);
    let shown = achieved_deviation(world);
    assert!(
        (shown - measured).abs() < 0.01,
        "shown {shown} mm, measured {measured} mm"
    );
    shown
}

#[given("three smoothing steps were applied")]
fn given_three_smoothing_steps_applied(world: &mut BddWorld) {
    bumpy_patch(world);
    open_smooth(world);
    when_apply_three_smoothing_steps(world);
}

/// The value 0.5 goes back half of the way to the original. The application has no such field.
#[when("I set Undo to 0.5")]
fn when_set_undo_to_half(world: &mut BddWorld) {
    keep_cvs(world);
    fill_field(world, "Undo", "0.5");
}

#[then("the result is midway between the original and the smoothed shape")]
fn then_result_midway_between_original_and_smoothed(_world: &mut BddWorld) {
    expect::not_implemented("the result is midway between the original and the smoothed shape");
}

#[given("a surface with Fixed Edges on")]
fn given_surface_with_fixed_edges_on(world: &mut BddWorld) {
    bumpy_patch(world);
    open_smooth(world);
}

#[when("I apply smoothing with Smoothing Factor 0.5")]
fn when_apply_smoothing_factor_05(world: &mut BddWorld) {
    fill(world, "Smoothing Factor", "0.5");
    accept(world);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_repeated_knot_is_no_span() {
        assert_eq!(spans(&[0.0, 0.0, 0.5, 0.5, 1.0, 1.0]), 2);
    }
}
