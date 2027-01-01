// SPDX-License-Identifier: GPL-2.0-only
//! The pitch and the diameter of a helix with rows, measured on the curve (#4405).
use super::*;

/// The step in turns of a measured slope.
const STEP: f64 = 1e-6;
const NEAR: f64 = 1e-6;

fn row(revolution: f64, pitch: f64, diameter: f64) -> HelixRow {
    HelixRow {
        revolution,
        pitch,
        diameter,
    }
}

/// A helix about Z that starts at X.
fn helix(variation: HelixVariation) -> SpatialSketchHelix {
    let (first, last) = (variation.rows.first(), variation.rows.last());
    SpatialSketchHelix {
        id: SketchEntityId(7),
        axis_start: [0.0; 3],
        axis_end: [0.0, 0.0, 1.0],
        start_point: [1.0, 0.0, 0.0],
        diameter: first.map_or(2.0, |row| row.diameter),
        pitch: first.map_or(0.5, |row| row.pitch),
        revolutions: last.map_or(3.0, |row| row.revolution),
        taper_radians: 0.0,
        clockwise: false,
        start_angle_radians: 0.0,
        construction: false,
        endpoints: None,
        variation,
    }
}

fn with_rows(rows: &[HelixRow]) -> SpatialSketchHelix {
    let rows = rows.to_vec();
    helix(HelixVariation {
        rows,
        ..Default::default()
    })
}

fn flat(transition: f64, flat: f64) -> Option<HelixFlatEnd> {
    Some(HelixFlatEnd {
        transition_radians: transition.to_radians(),
        flat_radians: flat.to_radians(),
    })
}

fn height(helix: &SpatialSketchHelix, turn: f64) -> f64 {
    helix.point_at(turn).unwrap()[2]
}

fn diameter(helix: &SpatialSketchHelix, turn: f64) -> f64 {
    let [x, y, _] = helix.point_at(turn).unwrap();
    2.0 * x.hypot(y)
}

/// The rise for each turn between two places of the curve.
fn pitch(helix: &SpatialSketchHelix, from: f64, to: f64) -> f64 {
    (height(helix, to) - height(helix, from)) / (to - from)
}

fn assert_near(found: f64, wanted: f64, what: &str) {
    assert!(
        (found - wanted).abs() < 1e-5,
        "{what}: {found}, expected {wanted}"
    );
}

#[test]
fn the_curve_has_the_sizes_of_each_row_and_no_jump_there() {
    let rows = [
        row(0.0, 0.5, 2.0),
        row(2.0, 1.5, 3.0),
        row(3.0, 0.8, 2.5),
        row(6.0, 1.0, 4.0),
    ];
    let helix = with_rows(&rows);
    helix.validate().unwrap();
    for row in rows {
        let turn = row.revolution;
        assert_near(diameter(&helix, turn), row.diameter, "diameter");
        if turn > 0.0 {
            assert_near(pitch(&helix, turn - STEP, turn), row.pitch, "pitch before");
        }
        if turn < helix.turns() {
            assert_near(pitch(&helix, turn, turn + STEP), row.pitch, "pitch after");
        }
    }
    let wanted = 2.0 * 1.0 + 1.15 + 3.0 * 0.9;
    assert_near(height(&helix, 6.0), wanted, "height");
}

/// The tangent before and after a row is the same, thus a sweep has no corner.
#[test]
fn the_direction_does_not_jump_at_a_row() {
    let helix = with_rows(&[row(0.0, 0.5, 2.0), row(2.0, 1.5, 3.0), row(3.0, 0.8, 7.0)]);
    let [before, after] = [2.0 - NEAR, 2.0 + NEAR].map(|turn| helix.tangent_at(turn).unwrap());
    for axis in 0..3 {
        assert!(
            (before[axis] - after[axis]).abs() < 1e-4,
            "{before:?} {after:?}"
        );
    }
}

/// The tangent of the formula is the direction that the points of the curve have.
#[test]
fn the_tangent_is_the_direction_of_the_curve() {
    let mut helix = with_rows(&[row(0.0, 0.5, 2.0), row(2.0, 1.5, 3.0), row(3.0, 0.8, 7.0)]);
    helix.variation.start = flat(90.0, 45.0);
    for turn in [0.05, 0.3, 1.1, 2.6, 3.2] {
        let [a, b] = [turn - NEAR, turn + NEAR].map(|turn| helix.point_at(turn).unwrap());
        let step: [f64; 3] = std::array::from_fn(|axis| b[axis] - a[axis]);
        let length = crate::vec3::norm(step);
        let tangent = helix.tangent_at(turn).unwrap();
        for axis in 0..3 {
            assert_near(step[axis] / length, tangent[axis], "direction");
        }
    }
}

#[test]
fn the_diameter_stays_between_its_rows() {
    let helix = with_rows(&[
        row(0.0, 1.0, 2.0),
        row(1.0, 1.0, 2.1),
        row(2.0, 1.0, 9.0),
        row(5.0, 1.0, 9.0),
    ]);
    for step in 0..=500 {
        let found = diameter(&helix, 0.01 * f64::from(step));
        assert!((2.0 - 1e-9..=9.0 + 1e-9).contains(&found), "{found}");
    }
}

/// The two rows of a new table are at 1 and 2 turns, and the curve starts at 0.
#[test]
fn the_curve_before_the_first_row_has_its_sizes() {
    let helix = with_rows(&[row(1.0, 1.0, 1.0), row(2.0, 1.0, 1.0)]);
    assert_near(height(&helix, 1.0), 1.0, "height of row 1");
    assert_near(height(&helix, helix.turns()), 2.0, "height of row 2");
    assert_near(diameter(&helix, 0.0), 1.0, "diameter");
}

#[test]
fn a_flat_end_has_a_transition_and_then_no_pitch() {
    let helix = helix(HelixVariation {
        end: flat(90.0, 180.0),
        start: flat(180.0, 90.0),
        ..Default::default()
    });
    assert_near(helix.turns(), 0.25 + 0.5 + 3.0 + 0.25 + 0.5, "turns");
    assert_near(height(&helix, 0.25), 0.0, "flat start");
    assert_near(
        pitch(&helix, 0.5, 0.5 + STEP),
        0.25,
        "middle of the start transition",
    );
    assert_near(pitch(&helix, 0.75, 0.75 + STEP), 0.5, "constant part");
    assert_near(pitch(&helix, 4.0 - STEP, 4.0), 0.0, "end of the transition");
    let wanted = 0.5 * 0.5 * 0.5 + 1.5 + 0.5 * 0.5 * 0.25;
    assert_near(height(&helix, 4.0), wanted, "start of the flat end");
    assert_near(height(&helix, 4.5), wanted, "end");
}

/// The angle of a cone is the same in its transitions.
#[test]
fn a_cone_with_flat_ends_stays_on_its_cone() {
    let mut helix = helix(HelixVariation {
        end: flat(90.0, 90.0),
        start: flat(90.0, 90.0),
        ..Default::default()
    });
    helix.taper_radians = 0.2;
    helix.validate().unwrap();
    for turn in [0.1, 0.4, 2.0, 3.6, 4.0] {
        let wanted = 2.0 + 2.0 * height(&helix, turn) * 0.2_f64.tan();
        assert_near(diameter(&helix, turn), wanted, "diameter");
    }
}

/// A constant helix is bit for bit as before the rows, thus an old file has the same curve.
#[test]
fn a_constant_helix_has_its_earlier_curve() {
    let mut helix = helix(HelixVariation::default());
    helix.taper_radians = 0.1;
    for turn in [0.0, 0.3, 1.7, 3.0] {
        let (sine, cosine) = ((TAU * turn).sin(), (TAU * turn).cos());
        let rise = 0.5 * turn;
        let radius = 2.0 * 0.5 + rise * 0.1_f64.tan();
        let old = [
            0.0 + radius * (cosine * 1.0 + sine * 0.0) + rise * 0.0,
            0.0 + radius * (cosine * 0.0 + sine * 1.0) + rise * 0.0,
            0.0 + radius * (cosine * 0.0 + sine * 0.0) + rise * 1.0,
        ];
        assert_eq!(helix.point_at(turn).unwrap(), old);
    }
    let text = serde_json::to_string(&helix).unwrap();
    assert!(!text.contains("variation"), "{text}");
}

#[test]
fn sizes_that_make_no_curve_are_refused() {
    let first = row(0.0, 1.0, 2.0);
    let refused = [
        (vec![first], "got 1 row"),
        (vec![first, row(0.0, 1.0, 2.0)], "row 2: revolution 0"),
        (vec![first, row(1.0, 0.0, 2.0)], "row 2: pitch 0"),
        (vec![first, row(1.0, 1.0, -2.0)], "row 2: diameter -2"),
    ];
    for (rows, reason) in refused {
        let cause = with_rows(&rows).validate().unwrap_err();
        assert!(cause.contains(reason), "{cause}");
    }
    let mut cone = with_rows(&[first, row(1.0, 1.0, 2.0)]);
    cone.taper_radians = 0.1;
    assert!(cone.validate().unwrap_err().contains("rows and a taper"));
    let corner = helix(HelixVariation {
        end: flat(0.0, 90.0),
        ..Default::default()
    });
    let cause = corner.validate().unwrap_err();
    assert!(cause.contains("flat end: transition angle 0"), "{cause}");
}
