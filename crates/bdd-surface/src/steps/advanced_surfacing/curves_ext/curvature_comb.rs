// SPDX-License-Identifier: GPL-2.0-only
//! The curvature comb of a curve in the view and in the file (#4405).

use crate::{
    steps::advanced_surfacing::{
        audit::{
            deviation_places::look_down_from,
            drawn_panels::{click_place, look_down_at, pixel_of},
        },
        edit_panel::set_open_choice,
        geometry_probe::{Point3, edit_arguments},
        label_drag::locator_colors_in,
        locator_text::{assert_browser_row, count_browser_rows},
        shared::{add_named_feature, click_ui_widget, create_cv_curve},
        tool_windows::{fill_field, open_tool},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;
use std::time::Duration;

const CURVE: &str = "CombCurve";
/// The usual number of needles.
const SAMPLES: usize = 20;
/// The length in cm of a needle for a curvature of 1/cm.
const SCALE: f64 = 20.0;
/// Number of pictures in which the comb can come or go.
const TRIES: usize = 15;
/// Half of the side in pixels of the area where the end of a needle must be.
const REACH: i16 = 2;

/// The control points of a cubic Bezier curve in the XY plane.
#[derive(Clone, Copy)]
struct Cubic([[f64; 2]; 4]);

/// The curve of most scenarios. `height` moves its two middle control points.
fn arch(height: f64) -> Cubic {
    Cubic([[-5.0, 0.0], [-2.0, height], [2.0, height], [5.0, 0.0]])
}

/// A needle that the test calculates from the control points.
struct Needle {
    at: [f64; 2],
    /// The unit direction away from the center of the curvature.
    away: [f64; 2],
    /// The curvature in 1/cm.
    curvature: f64,
}

impl Needle {
    /// The place on the needle, or after its end, at `along` cm from the curve.
    fn place(&self, along: f64) -> Point3 {
        let [x, y] = [0, 1].map(|axis| self.at[axis] + along * self.away[axis]);
        [x, y, 0.0]
    }
}

impl Cubic {
    fn points(self) -> [Point3; 4] {
        self.0.map(|[x, y]| [x, y, 0.0])
    }

    fn needle(self, t: f64) -> Needle {
        let s = 1.0 - t;
        let sum = |parts: [f64; 4]| {
            [0, 1].map(|axis| (0..4).map(|k| parts[k] * self.0[k][axis]).sum::<f64>())
        };
        let at = sum([s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t]);
        let d1 = sum([-s * s, s * (s - 2.0 * t), t * (2.0 * s - t), t * t]).map(|it| 3.0 * it);
        let d2 = sum([s, t - 2.0 * s, s - 2.0 * t, t]).map(|it| 6.0 * it);
        let speed = d1[0].hypot(d1[1]);
        let turn = d1[0] * d2[1] - d1[1] * d2[0];
        // A curve that turns to the left has its center on the left side.
        let side = turn.signum() / speed;
        Needle {
            at,
            away: [d1[1] * side, -d1[0] * side],
            curvature: turn.abs() / speed.powi(3),
        }
    }
}

/// From this height in cm, 1 mm is about 14 pixels.
const NEAR: f64 = 8.0;

/// The view has the color of the locators at `place`, or it does not have it.
fn assert_drawn(world: &mut BddWorld, place: Point3, is_expected: bool) {
    let is_correct = (0..TRIES).any(|_| {
        std::thread::sleep(Duration::from_millis(200));
        let [x, y] = pixel_of(world, place);
        let area = [x - REACH, y - REACH, 2 * REACH + 1, 2 * REACH + 1];
        (locator_colors_in(world, area) > 0) == is_expected
    });
    assert!(
        is_correct,
        "comb at {place:?}: expected drawn = {is_expected}"
    );
}

/// The needle has the `length` in cm.
fn assert_needle(world: &mut BddWorld, needle: &Needle, length: f64) {
    look_down_from(world, NEAR, needle.place(length));
    assert_drawn(world, needle.place(length - 0.05), true);
    assert_drawn(world, needle.place(length + 0.1), false);
}

/// Needles at places with different curvatures have lengths with the same scale.
fn assert_comb(world: &mut BddWorld, curve: Cubic, scale: f64) {
    for step in [0, 4, SAMPLES - 1] {
        let needle = curve.needle(step as f64 / (SAMPLES - 1) as f64);
        assert_needle(world, &needle, scale * needle.curvature);
    }
}

/// Click the curve at `on` with the tool, after `choose` changed its panel, and keep the comb.
fn keep_comb(world: &mut BddWorld, on: Point3, choose: impl Fn(&mut BddWorld)) {
    open_tool(world, "Curve Curvature");
    choose(world);
    // The open panel covers the left part of the view.
    look_down_at(world, [-3.0, 1.5, 0.0]);
    click_place(world, on);
    click_ui_widget(world, "OK");
    assert_eq!(count_browser_rows(world, "CurveCurvature"), 1);
}

fn keep_arch_comb(world: &mut BddWorld, choose: impl Fn(&mut BddWorld)) {
    keep_comb(world, arch(3.0).needle(0.7).place(0.0), choose);
}

fn type_scale(world: &mut BddWorld, scale: f64) {
    click_ui_widget(world, "Auto Scale");
    fill_field(world, "Comb Scale", &scale.to_string());
}

fn edit_curve(world: &BddWorld, curve: Cubic) {
    edit_arguments(
        world,
        CURVE,
        &json!({ "points": curve.points(), "degree": 3 }),
    );
}

#[given("a degree 3 curve")]
fn given_degree_3_curve(world: &mut BddWorld) {
    create_cv_curve(world, CURVE, &arch(3.0).points());
}

#[when("I add a curvature comb")]
fn when_add_curvature_comb(world: &mut BddWorld) {
    keep_arch_comb(world, |world| {
        type_scale(world, SCALE);
        set_open_choice(world, "Display", "Comb");
    });
}

#[then(
    "a comb whose quill lengths are proportional to curvature is displayed and updates when the curve is edited"
)]
fn then_comb_follows_curve(world: &mut BddWorld) {
    assert_comb(world, arch(3.0), SCALE);
    edit_curve(world, arch(4.5));
    assert_comb(world, arch(4.5), SCALE);
}

/// The two pieces have the same direction at (5, 4). Only the first one is bent there.
const PIECES: [Cubic; 2] = [
    Cubic([[0.0, 0.0], [0.0, 3.0], [4.0, 4.0], [5.0, 4.0]]),
    Cubic([[5.0, 4.0], [6.0, 4.0], [10.0, 4.0], [12.0, 1.0]]),
];

#[given("a curve with a G1-only knot")]
fn given_tangent_knot(world: &mut BddWorld) {
    let [a, b] = PIECES.map(Cubic::points);
    let args = json!({
        "points": [a[0], a[1], a[2], b[1], b[2], b[3]],
        "degree": 3,
        "knots": [0.0, 0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0, 1.0],
    });
    add_named_feature(world, "cvCurve", args, CURVE);
}

/// The scenario has no step that adds the comb, thus this step does it.
#[then("the comb envelope is broken at that knot")]
fn then_envelope_is_broken(world: &mut BddWorld) {
    const SCALE: f64 = 3.0;
    keep_comb(world, PIECES[1].needle(0.3).place(0.0), |world| {
        type_scale(world, SCALE);
    });
    // Each piece has 10 of the 20 needles.
    let end = |piece: usize, step: f64| {
        let needle = PIECES[piece].needle(step / 9.5);
        needle.place(SCALE * needle.curvature)
    };
    let middle = |a: Point3, b: Point3| std::array::from_fn(|axis| 0.5 * (a[axis] + b[axis]));
    let knot = end(0, 9.5);
    look_down_from(world, NEAR, knot);
    assert_drawn(world, middle(end(0, 9.0), knot), true);
    assert_drawn(world, middle(knot, end(1, 0.5)), false);
    let after = middle(end(1, 6.5), end(1, 7.5));
    look_down_from(world, NEAR, after);
    assert_drawn(world, after, true);
}

#[given("a curvature comb with Plot Value Radius, Samples 40 and Display Comb")]
fn given_radius_comb(world: &mut BddWorld) {
    given_degree_3_curve(world);
    keep_arch_comb(world, |world| {
        set_open_choice(world, "Plot Value", "Radius");
        fill_field(world, "Samples", "40");
        set_open_choice(world, "Display", "Comb");
    });
    assert_radius_comb(world, arch(3.0));
    assert_radius_rows(world);
}

/// The longest needle of the automatic scale is a tenth of the 10 cm from end to end.
fn assert_radius_comb(world: &mut BddWorld, curve: Cubic) {
    let needles: Vec<Needle> = (0..40)
        .map(|step| curve.needle(f64::from(step) / 39.0))
        .collect();
    let radius = |needle: &Needle| needle.curvature.recip();
    let longest = needles.iter().map(radius).fold(0.0, f64::max);
    for step in [0, 9, 39] {
        assert_needle(world, &needles[step], radius(&needles[step]) / longest);
    }
}

fn assert_radius_rows(world: &BddWorld) {
    for row in ["Plot Value: Radius", "Samples: 40", "Display: Comb"] {
        assert_browser_row(world, row);
    }
}

#[then("the comb is still attached to its curve")]
fn then_comb_is_attached(world: &mut BddWorld) {
    assert_radius_comb(world, arch(3.0));
    edit_curve(world, arch(4.5));
    assert_radius_comb(world, arch(4.5));
}

#[then("its settings read Plot Value Radius, Samples 40 and Display Comb")]
fn then_radius_settings(world: &mut BddWorld) {
    assert_radius_rows(world);
}

/// The range is below the shown part of the panel, thus the wheel of the mouse shows it first.
fn fill_scrolled(world: &mut BddWorld, field: &str, value: &str) {
    let shown = world.hover_widget(field);
    shown.unwrap_or_else(|cause| panic!("the field {field:?}: {cause}"));
    fill_field(world, field, value);
}

#[given("a curvature comb whose range is limited to Start 0.25 and End 0.75")]
fn given_limited_comb(world: &mut BddWorld) {
    given_degree_3_curve(world);
    keep_arch_comb(world, |world| {
        type_scale(world, SCALE);
        fill_scrolled(world, "Start", "0.25");
        fill_scrolled(world, "End", "0.75");
    });
    assert_limited_comb(world);
}

#[then("the comb covers the curve from 0.25 to 0.75 only")]
fn then_limited_comb(world: &mut BddWorld) {
    assert_limited_comb(world);
}

/// The first needle and the last one are at the two limits. A comb of the full curve has a needle
/// at 2 / 19 and at 17 / 19.
fn assert_limited_comb(world: &mut BddWorld) {
    let shown = [
        (0.25, true),
        (0.75, true),
        (2.0 / 19.0, false),
        (17.0 / 19.0, false),
    ];
    look_down_at(world, [0.0, 1.5, 0.0]);
    for (part, is_shown) in shown {
        let needle = arch(3.0).needle(part);
        assert_drawn(
            world,
            needle.place(0.5 * SCALE * needle.curvature),
            is_shown,
        );
    }
    assert_browser_row(world, "Range: 0.25 to 0.75");
}

#[given("a curvature comb with Auto Scale off and a scale value of 5")]
fn given_scaled_comb(world: &mut BddWorld) {
    given_degree_3_curve(world);
    keep_arch_comb(world, |world| {
        type_scale(world, 5.0);
        set_open_choice(world, "Display", "Comb");
    });
    assert_scaled_comb(world);
}

#[then("Auto Scale is off and the scale value reads 5")]
fn then_scaled_comb(world: &mut BddWorld) {
    assert_scaled_comb(world);
}

fn assert_scaled_comb(world: &mut BddWorld) {
    assert_browser_row(world, "Auto Scale: off");
    assert_browser_row(world, "Comb Scale: 5");
    assert_comb(world, arch(3.0), 5.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_needle_leaves_the_center_of_the_curvature() {
        let start = arch(3.0).needle(0.0);
        assert!((start.curvature - 216.0 / 162.0_f64.powf(1.5)).abs() < 1e-12);
        assert!(start.away[0] < 0.0 && start.away[1] > 0.0);
        let middle = arch(3.0).needle(0.5);
        assert_eq!(middle.at, [0.0, 2.25]);
        assert!((middle.curvature - 18.0 / 110.25).abs() < 1e-12);
    }
}
