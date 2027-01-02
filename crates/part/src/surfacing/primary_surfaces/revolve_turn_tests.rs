// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::surfacing::primary_surfaces::revolve_nurbs_surface;

const Z: ([f64; 3], [f64; 3]) = ([0.0; 3], [0.0, 0.0, 1.0]);

fn turn(segments: usize, degree: usize) -> RevolveTurn {
    RevolveTurn {
        start_rad: 0.0,
        segments,
        degree,
        pitch: 0.0,
        barrel: false,
        periodic: false,
    }
}

fn profile() -> NurbsCurve3D {
    NurbsCurve3D::line([2.0, 0.0, 0.0], [3.0, 0.0, 4.0])
}

/// The place on the surface, as radius, angle in radians from 0 to a full turn, and height.
fn polar(patch: &NurbsSurfacePatch, u: f64, v: f64) -> [f64; 3] {
    let [x, y, z] = patch.eval(u, v);
    [x.hypot(y), y.atan2(x).rem_euclid(TAU), z]
}

#[test]
fn a_degree_two_turn_is_the_surface_without_options() {
    for (angle, segments) in [(1.0, 1), (3.0, 2), (TAU, 4)] {
        let plain = revolve_nurbs_surface(&profile(), Z.0, Z.1, angle).unwrap();
        let made = turned_surface(&profile(), Z, angle, &turn(segments, 2)).unwrap();
        assert_eq!(plain, made);
    }
}

#[test]
fn each_degree_and_start_angle_gives_exact_circles() {
    for degree in 2..=6 {
        let options = RevolveTurn {
            start_rad: 0.5,
            ..turn(3, degree)
        };
        let patch = turned_surface(&profile(), Z, 2.0, &options).unwrap();
        assert_eq!(patch.u_degree, degree);
        for step in 0..=12 {
            let [radius, angle, height] = polar(&patch, f64::from(step) / 12.0, 0.5);
            assert!((radius - 2.5).abs() < 1e-9 && (height - 2.0).abs() < 1e-9);
            assert!((0.5 - 1e-9..=2.5 + 1e-9).contains(&angle), "{angle}");
        }
        let ends = [0.0, 1.0].map(|u| polar(&patch, u, 0.0)[1]);
        assert!((ends[0] - 0.5).abs() < 1e-9 && (ends[1] - 2.5).abs() < 1e-9);
    }
}

#[test]
fn a_pitch_makes_a_helix_of_more_than_one_turn() {
    let options = RevolveTurn {
        pitch: 0.5,
        ..turn(6, 3)
    };
    let patch = turned_surface(&profile(), Z, 1.5 * TAU, &options).unwrap();
    for step in 0..=60 {
        let [radius, angle, height] = polar(&patch, f64::from(step) / 60.0, 0.0);
        let rest = (height - 0.5 * angle / TAU).rem_euclid(0.5);
        assert!((radius - 2.0).abs() < 1e-9);
        assert!(rest.min(0.5 - rest) < 2e-6, "{height} at {angle}");
    }
    assert!((polar(&patch, 1.0, 0.0)[2] - 0.75).abs() < 1e-9);
}

#[test]
fn a_wrong_turn_is_refused_with_its_value() {
    let barrel = RevolveTurn {
        barrel: true,
        ..turn(1, 2)
    };
    let cases = [
        (1.0, turn(0, 3), "segments 0"),
        (1.0, turn(1, 12), "degree 12"),
        (0.0, turn(1, 3), "angle 0"),
        (4.0, barrel, "side glass turn 229"),
        (7.0, turn(4, 3), "revolve angle 7"),
    ];
    for (angle, options, reason) in cases {
        let error = turned_surface(&profile(), Z, angle, &options).unwrap_err();
        assert!(error.to_string().contains(reason), "{error}");
    }
}

#[test]
fn only_a_full_freeform_turn_without_a_pitch_is_periodic() {
    let options = RevolveTurn {
        periodic: true,
        ..turn(4, 3)
    };
    let make = |angle, options| turned_surface(&profile(), Z, angle, &options);
    let open = make(TAU, turn(4, 3)).unwrap();
    assert_eq!(make(TAU, options).unwrap(), open);
    let helix = RevolveTurn {
        pitch: 0.5,
        ..options
    };
    let glass = RevolveTurn {
        barrel: true,
        ..options
    };
    for (angle, options) in [(PI, options), (TAU, helix), (PI, glass)] {
        let error = make(angle, options).unwrap_err().to_string();
        assert!(error.contains("periodic turn of"), "{error}");
    }
}
