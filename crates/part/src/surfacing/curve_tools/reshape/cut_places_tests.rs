// SPDX-License-Identifier: GPL-2.0-only
//! The places of the cuts.
use super::{super::test_curves::*, CutPlaces, Cutters};
use crate::surfacing::curves::NurbsCurve3D;

const NONE: Cutters<'static> = Cutters {
    curves: &[],
    plane: None,
};

fn line() -> NurbsCurve3D {
    curve(&[[0.0; 3], [4.0, 0.0, 0.0]])
}

#[track_caller]
fn assert_places(found: Result<Vec<f64>, String>, expected: &[f64]) {
    let found = found.expect("places");
    assert_eq!(found.len(), expected.len(), "{found:?}");
    for (at, wanted) in found.iter().zip(expected) {
        assert!((at - wanted).abs() < 1e-6, "{found:?} != {expected:?}");
    }
}

/// Scenario curve-section-20.
#[test]
fn three_cuts_are_at_each_quarter() {
    assert_places(
        CutPlaces::Even { count: 3 }.find(&line(), &NONE),
        &[0.25, 0.5, 0.75],
    );
    let given = CutPlaces::Fractions {
        fractions: vec![0.9, 0.1],
    };
    assert_places(given.find(&line(), &NONE), &[0.1, 0.9]);
}

#[test]
fn a_distance_goes_along_the_curve() {
    let twice = CutPlaces::Distance {
        distance: 1.0,
        repeat: 2,
    };
    assert_places(twice.find(&line(), &NONE), &[0.25, 0.5]);
}

#[test]
fn a_plane_cuts_where_the_curve_crosses_or_touches_it() {
    let places = |height: f64| {
        let plane = Some(([0.0, height, 0.0], [0.0, 1.0, 0.0]));
        let bow = curve(&[[0.0; 3], [1.0, 1.0, 0.0], [2.0, 0.0, 0.0]]);
        CutPlaces::Plane {}.find(&bow, &Cutters { plane, ..NONE })
    };
    assert_places(places(0.375), &[0.25, 0.75]);
    assert_places(places(0.5), &[0.5]);
    assert!(places(0.8).expect_err("above").contains("no intersections"));
}

#[test]
fn a_curve_in_the_plane_has_no_cut() {
    let plane = Some(([0.0; 3], [0.0, 0.0, 1.0]));
    let found = CutPlaces::Plane {}.find(&line(), &Cutters { plane, ..NONE });
    assert!(found.expect_err("in the plane").contains("expected"));
}

#[test]
fn a_loop_crosses_itself_only_when_the_rule_says_so() {
    let bend = curve(&[[0.0; 3], [6.0, 4.0, 0.0], [-2.0, 4.0, 0.0], [4.0, 0.0, 0.0]]);
    let places = |with_itself| CutPlaces::Crossings { with_itself }.find(&bend, &NONE);
    assert_eq!(places(true).expect("a loop").len(), 2);
    assert!(places(false).is_err());
}

#[test]
fn an_s_curve_is_cut_at_its_inflection() {
    let bow = curve(&[[0.0; 3], [3.0, 2.0, 0.0], [6.0, -2.0, 0.0], [9.0, 0.0, 0.0]]);
    assert_places(CutPlaces::Inflections {}.find(&bow, &NONE), &[0.5]);
}

#[test]
fn places_beside_the_curve_are_refused() {
    let wrong = [
        CutPlaces::Fractions {
            fractions: vec![1.0],
        },
        CutPlaces::Distance {
            distance: 0.0,
            repeat: 1,
        },
        CutPlaces::Distance {
            distance: 2.0,
            repeat: 2,
        },
        CutPlaces::Even { count: 0 },
        CutPlaces::Plane {},
    ];
    for places in wrong {
        let reason = places.find(&line(), &NONE).expect_err("refused");
        assert!(reason.contains("expected"), "{reason}");
    }
}
