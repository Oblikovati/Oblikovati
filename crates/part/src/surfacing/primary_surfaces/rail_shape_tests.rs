// SPDX-License-Identifier: GPL-2.0-only
//! Tests of the options of the rail surface. Each one measures the surface (#4405).
use super::*;
use crate::surfacing::primary_surfaces::{
    NurbsSurfacePatch,
    rail::{RailOptions, rail_surface_multi},
};

/// The surface is fitted to this distance.
const FIT_CM: f64 = 2e-3;
const EXACT_CM: f64 = 1e-9;

fn line(from: [f64; 3], to: [f64; 3]) -> NurbsCurve3D {
    NurbsCurve3D::line(from, to)
}

/// An arch of 4 cm from the origin along X.
fn arch() -> NurbsCurve3D {
    NurbsCurve3D::from_bezier(vec![[0.0; 3], [2.0, 0.0, 2.0], [4.0, 0.0, 0.0]]).unwrap()
}

/// A rail from the origin along Y.
fn along_y() -> NurbsCurve3D {
    line([0.0; 3], [0.0, 10.0, 0.0])
}

fn try_surface(
    curve: &NurbsCurve3D,
    rail: &NurbsCurve3D,
    second: Option<&NurbsCurve3D>,
    shape: RailShape,
) -> Result<NurbsSurfacePatch, String> {
    let options = RailOptions {
        shape,
        ..Default::default()
    };
    let made = rail_surface_multi(std::slice::from_ref(curve), rail, second, &options);
    made.map_err(|cause| cause.to_string())
}

fn single(change: impl FnOnce(&mut SingleRail)) -> RailShape {
    let mut shape = RailShape::default();
    change(&mut shape.single);
    shape
}

fn assert_near(found: [f64; 3], wanted: [f64; 3], limit: f64) {
    let gap = vec3::dist(found, wanted);
    assert!(gap <= limit, "{found:?} is {gap} cm from {wanted:?}");
}

#[test]
fn a_curve_that_only_turns_keeps_its_size_and_meets_the_second_rail() {
    let second = line([4.0, 0.0, 0.0], [2.0, 10.0, 0.0]);
    let [full, trimmed] = [
        RailTransformControl::RotateNoTrim,
        RailTransformControl::RotateAndTrim,
    ]
    .map(|transform_control| {
        let shape = RailShape {
            transform_control,
            ..Default::default()
        };
        try_surface(&arch(), &along_y(), Some(&second), shape).unwrap()
    });
    // The curve is at 2 cm from its start where t^2 (16 + 16 (1 - t)^2) = 4.
    let at = last_at_distance(&arch(), 2.0).unwrap();
    assert!((vec3::norm(arch().eval(at)) - 2.0).abs() < EXACT_CM);
    assert_near(trimmed.eval(1.0, 1.0), [2.0, 10.0, 0.0], FIT_CM);
    assert_near(full.eval(at, 1.0), [2.0, 10.0, 0.0], FIT_CM);
    for share in [0.25, 0.5, 0.75, 1.0] {
        let size = |curve: f64| vec3::norm(arch().eval(curve));
        let start = [0.0, 10.0, 0.0];
        let whole = vec3::dist(full.eval(share, 1.0), start);
        let part = vec3::dist(trimmed.eval(share, 1.0), start);
        assert!((whole - size(share)).abs() < FIT_CM, "{share}: {whole}");
        assert!((part - size(share * at)).abs() < FIT_CM, "{share}: {part}");
    }
}

#[test]
fn a_curve_that_only_turns_is_refused_when_it_is_too_short() {
    let second = line([4.0, 0.0, 0.0], [6.0, 10.0, 0.0]);
    let shape = RailShape {
        transform_control: RailTransformControl::RotateAndTrim,
        ..Default::default()
    };
    let refused = try_surface(&arch(), &along_y(), Some(&second), shape).unwrap_err();
    assert!(
        refused.contains("cannot reach the second rail"),
        "{refused}"
    );
}

#[test]
fn the_sweep_modes_give_different_directions_on_a_rail_that_climbs() {
    let rail = NurbsCurve3D::from_bezier(vec![[0.0; 3], [5.0, 0.0, 0.0], [10.0, 0.0, 5.0]]);
    let (rail, post) = (rail.unwrap(), line([0.0; 3], [0.0, 1.0, 2.0]));
    let end_direction = |mode| {
        let shape = single(|it| (it.mode, it.view) = (mode, [0.0, 0.0, 1.0]));
        let patch = try_surface(&post, &rail, None, shape).unwrap();
        vec3::sub(patch.eval(1.0, 1.0), patch.eval(0.0, 1.0))
    };
    assert_near(
        end_direction(SweepMode::Parallel),
        [0.0, 1.0, 2.0],
        EXACT_CM,
    );
    assert_near(end_direction(SweepMode::View), [0.0, 1.0, 2.0], FIT_CM);
    // The tangent turns by 45 degrees about Y.
    let half = std::f64::consts::SQRT_2;
    assert_near(
        end_direction(SweepMode::Natural),
        [-half, 1.0, half],
        FIT_CM,
    );
}

#[test]
fn view_and_parallel_differ_when_the_rail_turns_about_the_view_direction() {
    let rail = NurbsCurve3D::from_bezier(vec![[0.0; 3], [5.0, 0.0, 0.0], [5.0, 5.0, 0.0]]);
    let (rail, across) = (rail.unwrap(), line([0.0; 3], [0.0, 2.0, 0.0]));
    let end = |mode| {
        let shape = single(|it| (it.mode, it.view) = (mode, [0.0, 0.0, 1.0]));
        try_surface(&across, &rail, None, shape)
            .unwrap()
            .eval(1.0, 1.0)
    };
    assert_near(end(SweepMode::View), [3.0, 5.0, 0.0], FIT_CM);
    assert_near(end(SweepMode::Parallel), [5.0, 7.0, 0.0], EXACT_CM);
}

#[test]
fn a_rail_along_the_view_direction_is_refused() {
    let shape = single(|it| (it.mode, it.view) = (SweepMode::View, [0.0, 1.0, 0.0]));
    let refused = try_surface(&arch(), &along_y(), None, shape).unwrap_err();
    assert!(
        refused.contains("parallel to the view direction"),
        "{refused}"
    );
}

#[test]
fn the_turn_and_the_scale_grow_along_the_rail() {
    let shape = single(|it| (it.rotation_rad, it.scale) = (std::f64::consts::FRAC_PI_2, 2.0));
    let post = line([0.0; 3], [1.0, 0.0, 0.0]);
    let patch = try_surface(&post, &along_y(), None, shape).unwrap();
    assert_near(patch.eval(1.0, 0.0), [1.0, 0.0, 0.0], FIT_CM);
    let half = 1.5 * std::f64::consts::FRAC_1_SQRT_2;
    assert_near(patch.eval(1.0, 0.5), [half, 5.0, -half], FIT_CM);
    assert_near(patch.eval(1.0, 1.0), [0.0, 10.0, -2.0], FIT_CM);
}

#[test]
fn a_pivot_on_the_curve_moves_the_curve_that_is_not_fixed() {
    let curve = line([7.0, 0.0, 0.0], [11.0, 0.0, 0.0]);
    let surface = |fixed| {
        let shape = single(|it| {
            (it.pivot, it.fixed) = (SweepPivot::OnCurve, fixed);
            (it.curve_pivot, it.rail_pivot) = (0.75, 0.5);
        });
        try_surface(&curve, &along_y(), None, shape).unwrap()
    };
    let moved_curve = surface(FixedCurve::Rail);
    assert_near(moved_curve.eval(0.0, 0.0), [-3.0, 0.0, 0.0], EXACT_CM);
    assert_near(moved_curve.eval(0.75, 1.0), [0.0, 10.0, 0.0], EXACT_CM);
    let moved_rail = surface(FixedCurve::Generation);
    assert_near(moved_rail.eval(0.0, 0.5), [7.0, 0.0, 0.0], EXACT_CM);
    assert_near(moved_rail.eval(0.75, 0.0), [10.0, -5.0, 0.0], EXACT_CM);
}

#[test]
fn a_pivot_off_the_curve_keeps_the_distance_that_the_closest_pivot_refuses() {
    let curve = line([3.0, 0.0, 0.0], [5.0, 0.0, 0.0]);
    let refused = try_surface(&curve, &along_y(), None, RailShape::default()).unwrap_err();
    assert!(refused.contains("must intersect"), "{refused}");
    let shape = single(|it| it.pivot = SweepPivot::OffCurve);
    let patch = try_surface(&curve, &along_y(), None, shape).unwrap();
    assert_near(patch.eval(0.0, 1.0), [3.0, 10.0, 0.0], EXACT_CM);
}

#[test]
fn only_the_used_parts_of_the_curves_make_the_surface() {
    let second = line([4.0, 0.0, 0.0], [4.0, 10.0, 0.0]);
    let parts = CurveSegments {
        generation: [0.0, 1.0],
        first: [0.0, 0.5],
        second: [0.0, 0.75],
    };
    let shape = RailShape {
        segments: Some(parts),
        ..Default::default()
    };
    let patch = try_surface(&arch(), &along_y(), Some(&second), shape).unwrap();
    assert_near(patch.eval(0.0, 1.0), [0.0, 5.0, 0.0], EXACT_CM);
    assert_near(patch.eval(1.0, 1.0), [4.0, 7.5, 0.0], FIT_CM);
    let kept = part(&arch(), [0.25, 0.75]).unwrap();
    for at in [0.0, 0.5, 1.0] {
        assert_near(kept.eval(at), arch().eval(0.25 + 0.5 * at), EXACT_CM);
    }
    assert!(part(&arch(), [0.5, 0.5]).unwrap_err().contains("used part"));
}

#[test]
fn a_rational_rail_needs_the_rebuild() {
    let poles = vec![[0.0; 3], [0.0, 5.0, 0.0], [0.0, 5.0, 5.0]];
    let knots = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    let weights = Some(vec![1.0, std::f64::consts::FRAC_1_SQRT_2, 1.0]);
    let arc = NurbsCurve3D::from_explicit(2, poles, weights, knots).unwrap();
    assert!(try_surface(&arch(), &arc, None, RailShape::default()).is_ok());
    let shape = RailShape {
        without_rebuild: true,
        ..Default::default()
    };
    let refused = try_surface(&arch(), &arc, None, shape).unwrap_err();
    assert!(refused.contains("needs Rebuild"), "{refused}");
    assert!(try_surface(&arch(), &along_y(), None, shape).is_ok());
}

#[test]
fn options_without_a_meaning_are_refused() {
    let second = line([4.0, 0.0, 0.0], [4.0, 10.0, 0.0]);
    let turned = single(|it| it.rotation_rad = 1.0);
    let refused = try_surface(&arch(), &along_y(), Some(&second), turned).unwrap_err();
    assert!(refused.contains("expected one rail"), "{refused}");
    let shape = RailShape {
        transform_control: RailTransformControl::RotateNoTrim,
        ..Default::default()
    };
    let refused = try_surface(&arch(), &along_y(), None, shape).unwrap_err();
    assert!(refused.contains("expected two rails"), "{refused}");
    let flat = single(|it| it.scale = 0.0);
    let refused = try_surface(&arch(), &along_y(), None, flat).unwrap_err();
    assert!(refused.contains("larger than zero"), "{refused}");
    let several = NurbsCurve3D::from_cvs(
        2,
        vec![[0.0; 3], [1.0, 0.0, 2.0], [3.0, 0.0, 2.0], [4.0, 0.0, 0.0]],
        None,
    );
    let shape = RailShape {
        transform_control: RailTransformControl::RotateAndTrim,
        ..Default::default()
    };
    let refused = try_surface(&several.unwrap(), &along_y(), Some(&second), shape).unwrap_err();
    assert!(refused.contains("expected 1 span"), "{refused}");
}
