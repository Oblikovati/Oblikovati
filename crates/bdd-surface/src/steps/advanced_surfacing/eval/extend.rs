// SPDX-License-Identifier: GPL-2.0-only
//! Class-A extend steps (#4304). Each result is read from the surfaces (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            audit::collections::body_box,
            edit_panel::set_open_choice,
            joints::assert_curvature_with_others,
            shared::click_ui_widget,
            tool_picks::{accept, begin, made, pick_edge_near},
            tool_windows::fill_field,
            transform::known_patch::{shaped_patch, spline},
        },
        expect,
        part::panel_scroll::reveal,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const EXTEND: &str = "Surface.Extend";
const MERGE: &str = "Merge with Surface";
/// The middle in cm of the side of P1 that no other surface touches. P1 goes from x = 0 to 10 cm.
const FREE_SIDE: [f64; 3] = [0.0, 5.0, 0.0];
/// Width in cm of the patch that the second scenario makes.
const WIDTH: f64 = 9.0;

fn open_extend(world: &mut BddWorld, mode: &str) {
    begin(world, EXTEND);
    set_open_choice(world, "Extend Mode", mode);
}

fn extend_by(world: &mut BddWorld, side: [f64; 3], distance_mm: f64) {
    pick_edge_near(world, "Boundary Edge", side);
    reveal(world, "Distance");
    fill_field(world, "Distance", &format!("{distance_mm} mm"));
    accept(world);
}

#[given("Extend is active with Extend Type Extrapolate and Merge off")]
fn given_extend_extrapolate_merge_off(world: &mut BddWorld) {
    open_extend(world, "Extrapolate");
    reveal(world, MERGE);
    expect::widget_checked(world, &[MERGE], false);
}

/// The distance field has the same effect as the drag of the extension.
#[when("I select P1's free edge and drag the extension to 10 mm")]
fn when_select_p1_free_edge_drag_10mm(world: &mut BddWorld) {
    extend_by(world, FREE_SIDE, 10.0);
}

#[then("a separate extension surface is created that is curvature continuous with P1")]
fn then_separate_extension_curvature_continuous(world: &mut BddWorld) {
    let extension = made(world);
    let [low, high] = body_box(world, &extension);
    assert!(
        low[0] < -0.9 && high[0].abs() < 1e-3,
        "extension from x = {} to {} cm, expected about -1 to 0",
        low[0],
        high[0]
    );
    assert_curvature_with_others(world, &extension, 1);
}

/// A patch that is straight along X, thus its linear extension has an exact length.
#[given("Extend is active with Extend Type Linear and Merge on")]
fn given_extend_linear_merge_on(world: &mut BddWorld) {
    shaped_patch(world, 4, |x, y| {
        let height = 0.5 * f64::from(y).sin();
        [WIDTH / 3.0 * f64::from(x), 3.0 * f64::from(y), height]
    });
    open_extend(world, "Linear");
    reveal(world, MERGE);
    click_ui_widget(world, MERGE);
    expect::widget_checked(world, &[MERGE], true);
}

#[when("I extend P1's free edge by 10 mm")]
fn when_extend_p1_free_edge_10mm(world: &mut BddWorld) {
    extend_by(world, [WIDTH, 4.5, 0.0], 10.0);
}

/// How often the inner knot with the most repetitions occurs.
fn most_repeated(knots: &[f64]) -> usize {
    let [first, last] = [knots[0], knots[knots.len() - 1]];
    let is_inner = |knot: &&f64| **knot > first && **knot < last;
    let count = |at: &f64| {
        knots
            .iter()
            .filter(|knot| (*knot - at).abs() < 1e-9)
            .count()
    };
    knots.iter().filter(is_inner).map(count).max().unwrap_or(0)
}

#[then("P1 becomes one surface with a multi-knot at the old edge")]
fn then_p1_one_surface_with_multi_knot(world: &mut BddWorld) {
    let surface = spline(world);
    let along = [&surface.knots_u, &surface.knots_v]
        .map(|knots| most_repeated(knots.as_deref().expect("knots")));
    assert!(
        along.iter().any(|count| *count > 1),
        "expected a multi-knot, got {surface:?}"
    );
    let poles = surface.poles.unwrap_or_default();
    let reach = poles
        .iter()
        .map(|pole| pole.x)
        .fold(f64::NEG_INFINITY, f64::max);
    assert!(
        (reach - WIDTH - 1.0).abs() < 1e-6,
        "the surface ends at x = {reach} cm"
    );
    let on_old_side = poles
        .iter()
        .filter(|pole| (pole.x - WIDTH).abs() < 1e-6)
        .count();
    assert!(on_old_side > 1, "expected CVs on the old edge: {poles:?}");
}

#[given("Extend By is Distance")]
fn given_extend_by_distance(world: &mut BddWorld) {
    begin(world, EXTEND);
    expect::field_value(world, "Extent", "Distance");
}

#[then("Percentage is disabled")]
fn then_percentage_is_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Percentage"], false);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_inner_knots_count() {
        assert_eq!(most_repeated(&[0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0]), 2);
        assert_eq!(most_repeated(&[0.0, 0.0, 1.0, 1.0]), 0);
    }
}
