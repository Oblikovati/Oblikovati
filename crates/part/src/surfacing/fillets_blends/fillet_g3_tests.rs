// SPDX-License-Identifier: GPL-2.0-only
//! A G3 fillet on surfaces whose curvature changes across the contact line (#4405).
use super::{
    FilletContact, FilletCurvatureSide, SurfaceFilletMode, SurfaceFilletSpec, measured_sides,
};
use crate::surfacing::{
    curves::NurbsCurve3D, primary_surfaces::NurbsSurfacePatch, tool_contract::ContinuityOrder,
};

/// A bicubic surface with the heights `profile` in cm above the square, across the contact line.
fn cubic(profile: [f64; 4], place: impl Fn(f64, f64, f64) -> [f64; 3]) -> NurbsSurfacePatch {
    let part = |i: usize| i as f64 / 3.0;
    let row = |i: usize| {
        (0..4)
            .map(|j| place(part(i), part(j), profile[i]))
            .collect()
    };
    let knots = [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0].to_vec();
    NurbsSurfacePatch::new(3, 3, knots.clone(), knots, (0..4).map(row).collect(), None).unwrap()
}

/// A floor of 10 cm and a wall at x = 8 cm. The curvature of both changes toward the other one.
fn supports() -> [NurbsSurfacePatch; 2] {
    [
        cubic([0.0, 0.0, 0.0, 2.5], |u, v, h| {
            [10.0 * u, 10.0 * v, h + 0.2 * v]
        }),
        cubic([1.0, 0.0, 0.0, -1.0], |u, v, h| {
            [8.0 + h, 10.0 * v, 8.0 * u - 2.0]
        }),
    ]
}

fn spec(mode: SurfaceFilletMode, ends: [f64; 2]) -> SurfaceFilletSpec {
    let [floor, wall] = supports();
    let at = |i: u32| {
        let part = f64::from(i) / 40.0;
        floor.eval(ends[0] + part * (ends[1] - ends[0]), 0.1 + 0.8 * part)
    };
    let points: Vec<_> = (0..=40).map(at).collect();
    let line = NurbsCurve3D::interpolate_edit_points(3, &points).unwrap();
    let contact = FilletContact::along(vec![line]);
    SurfaceFilletSpec {
        mode,
        ..SurfaceFilletSpec::from_contact([floor, wall], contact)
    }
}

/// The rate of the supports was taken as zero, thus the fillet was G2 and not G3.
#[test]
fn a_g3_fillet_has_the_curvature_rate_of_its_surfaces() {
    for ends in [[0.6, 0.6], [0.58, 0.64]] {
        let sides = measured_sides(&spec(SurfaceFilletMode::G3Curvature, ends)).unwrap();
        for side in sides {
            assert_eq!(side.achieved, ContinuityOrder::G3CurvatureRate, "{side:?}");
        }
    }
}

#[test]
fn a_g2_fillet_does_not_tell_g3() {
    let sides = measured_sides(&spec(SurfaceFilletMode::G2Curvature, [0.6, 0.6])).unwrap();
    for side in sides {
        assert_eq!(side.achieved, ContinuityOrder::G2Curvature, "{side:?}");
    }
}

#[test]
fn the_side_without_a_request_for_g3_keeps_its_level() {
    let mut spec = spec(SurfaceFilletMode::G3Curvature, [0.6, 0.6]);
    spec.curvature_side = FilletCurvatureSide::First;
    let found = measured_sides(&spec).unwrap().map(|side| side.achieved);
    let expected = [ContinuityOrder::G3CurvatureRate, ContinuityOrder::G1Tangent];
    assert_eq!(found, expected);
}

/// The planes and the straight line have no rate, and rounding noise is not a difference.
#[test]
fn a_g3_fillet_between_planes_is_g3() {
    let flat = |place: fn(f64, f64, f64) -> [f64; 3]| cubic([0.0; 4], place);
    let mut spec = spec(SurfaceFilletMode::G3Curvature, [0.6, 0.6]);
    spec.surface_a = flat(|u, v, _| [10.0 * u, 10.0 * v, 0.0]);
    spec.surface_b = flat(|u, v, _| [8.0, 10.0 * v, 8.0 * u - 2.0]);
    let line = NurbsCurve3D::line([6.0, 1.0, 0.0], [6.0, 9.0, 0.0]);
    spec.contact = Some(FilletContact::along(vec![line]));
    let found = measured_sides(&spec).unwrap();
    let achieved = found.map(|side| side.achieved);
    assert_eq!(achieved, [ContinuityOrder::G3CurvatureRate; 2], "{found:?}");
}
