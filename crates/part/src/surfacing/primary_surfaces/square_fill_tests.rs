// SPDX-License-Identifier: GPL-2.0-only
//! Tests of the blend and of the boundaries of the four-sided surface (#4405).
use super::{SquareBlendType, SquareFill};
use crate::{
    surfacing::{
        curves::NurbsCurve3D,
        primary_surfaces::{NurbsSurfacePatch, square_coons_patch},
    },
    vec3,
};

/// Boundaries of 10 cm. The second one of each pair rises to 3 cm and to 1.5 cm at its middle.
fn boundaries() -> [NurbsCurve3D; 4] {
    let curve = |from: [f64; 3], to: [f64; 3], lift: f64| {
        let at = |share: f64, z: f64| vec3::add(vec3::lerp(from, to, share), [0.0, 0.0, z]);
        let points = vec![from, at(1.0 / 3.0, lift), at(2.0 / 3.0, lift), to];
        NurbsCurve3D::from_bezier(points).unwrap()
    };
    let corner = |x: f64, y: f64| [x, y, 0.0];
    [
        curve(corner(0.0, 0.0), corner(10.0, 0.0), 0.0),
        curve(corner(0.0, 10.0), corner(10.0, 10.0), 4.0),
        curve(corner(0.0, 0.0), corner(0.0, 10.0), 0.0),
        curve(corner(10.0, 0.0), corner(10.0, 10.0), 2.0),
    ]
}

fn elevated(curves: &[NurbsCurve3D; 4]) -> [NurbsCurve3D; 4] {
    let raise = |curve: &NurbsCurve3D| {
        crate::surfacing::align_rebuild::elevate_curve_degree(curve, 4).unwrap()
    };
    [0, 1, 2, 3].map(|side| raise(&curves[side]))
}

fn patch(fill: SquareFill) -> NurbsSurfacePatch {
    let curves = elevated(&boundaries());
    fill.patch(curves.each_ref()).unwrap()
}

fn assert_has_boundaries(patch: &NurbsSurfacePatch) {
    let [c0, c1, d0, d1] = boundaries();
    for at in [0.0, 0.2, 0.5, 0.9, 1.0] {
        let pairs = [
            (patch.eval(at, 0.0), c0.eval(at)),
            (patch.eval(at, 1.0), c1.eval(at)),
            (patch.eval(0.0, at), d0.eval(at)),
            (patch.eval(1.0, at), d1.eval(at)),
        ];
        for (found, wanted) in pairs {
            assert!(vec3::dist(found, wanted) < 1e-10, "{found:?} {wanted:?}");
        }
    }
}

fn cubic() -> SquareFill {
    SquareFill {
        blend_type: SquareBlendType::Cubic,
        ..SquareFill::default()
    }
}

#[test]
fn the_default_fill_is_the_coons_surface_bit_for_bit() {
    let [c0, c1, d0, d1] = boundaries();
    let plain = square_coons_patch(&c0, &c1, &d0, &d1).unwrap();
    let filled = SquareFill::default().patch([&c0, &c1, &d0, &d1]).unwrap();
    assert_eq!(plain, filled);
}

#[test]
fn a_weight_moves_the_middle_to_its_boundary() {
    for (blend_type, near, far) in [
        (SquareBlendType::Linear, 0.35, 0.6),
        (SquareBlendType::Cubic, 0.3875, 0.575),
    ] {
        let fill = SquareFill {
            blend_type,
            weights: [0.8, 0.3],
            ..SquareFill::default()
        };
        let made = patch(fill);
        assert_has_boundaries(&made);
        let wanted = near * 3.0 + far * 1.5;
        assert!(
            (made.eval(0.5, 0.5)[2] - wanted).abs() < 1e-10,
            "{blend_type:?}"
        );
    }
}

#[test]
fn a_cubic_blend_leaves_each_boundary_without_a_slope_to_the_other() {
    let made = patch(cubic());
    assert_has_boundaries(&made);
    let step = 1e-4;
    let rise = |fill: &NurbsSurfacePatch| {
        // The side at U = 1 has its own slope, which the surface follows there.
        let side = boundaries()[3].eval(step)[2] * 0.5;
        (fill.eval(0.5, step)[2] - side) / step
    };
    assert!(rise(&made).abs() < 1e-2, "{}", rise(&made));
    assert!(rise(&patch(SquareFill::default())) > 2.0);
}

#[test]
fn the_influence_changes_only_the_interior() {
    let fill = SquareFill {
        influence: [0.0, 0.0],
        ..cubic()
    };
    let made = patch(fill);
    assert_has_boundaries(&made);
    assert!(made.eval(0.5, 0.5)[2] < patch(cubic()).eval(0.5, 0.5)[2] - 0.5);
}

#[test]
fn a_blend_above_the_degree_of_the_boundaries_is_refused() {
    let curves = boundaries();
    let fill = SquareFill {
        weights: [0.3, 0.5],
        ..cubic()
    };
    let refused = fill.patch(curves.each_ref()).unwrap_err().to_string();
    assert!(refused.contains("the blend needs"), "{refused}");
}

#[test]
fn a_rebuilt_boundary_has_a_uniform_speed() {
    let mut curves = boundaries();
    let uneven = vec![[0.0; 3], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0], [10.0, 0.0, 0.0]];
    curves[0] = NurbsCurve3D::from_bezier(uneven).unwrap();
    let fill = SquareFill {
        rebuild: [true, false, false, false],
        ..SquareFill::default()
    };
    let made = fill.boundaries(curves.each_ref()).unwrap();
    let middle = made[0].eval(0.5);
    assert!(vec3::dist(middle, [5.0, 0.0, 0.0]) < 1e-2, "{middle:?}");
    assert_eq!(made[1..], curves[1..]);
}

#[test]
fn values_out_of_their_limits_are_named() {
    let base = SquareFill::default();
    let cases = [
        (
            SquareFill {
                weights: [1.5, 0.5],
                ..base
            },
            "0 to 1",
        ),
        (
            SquareFill {
                influence: [f64::NAN, 1.0],
                ..cubic()
            },
            "a finite number",
        ),
        (
            SquareFill {
                influence: [0.5, 1.0],
                ..base
            },
            "a cubic blend",
        ),
        (
            SquareFill {
                tangent_angles: [0.0, 2.0, 0.0, 0.0],
                ..base
            },
            "less than 90",
        ),
    ];
    for (fill, expected) in cases {
        let refused = fill.require_limits().unwrap_err().to_string();
        assert!(refused.contains(expected), "{refused}");
    }
}
