// SPDX-License-Identifier: GPL-2.0-only
//! The placement of a body, and its angles (#4405).
use super::*;

const POINT: [f64; 3] = [0.3, -1.7, 2.9];
const AXES: [[f64; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

fn turn(origin: [f64; 3], direction: [f64; 3], degrees: f64) -> ResolvedBodyMotion {
    ResolvedBodyMotion::Rotation {
        origin,
        direction,
        radians: degrees.to_radians(),
    }
}

fn assert_close(found: [f64; 3], expected: [f64; 3]) {
    let is_same = |at: usize| (found[at] - expected[at]).abs() < 1.0e-9;
    assert!(
        [0, 1, 2].into_iter().all(is_same),
        "{found:?}, not {expected:?}"
    );
}

fn placement(motions: &[ResolvedBodyMotion]) -> BodyPlacement {
    motions
        .iter()
        .fold(BodyPlacement::default(), BodyPlacement::moved)
}

/// X, then Y, then Z about the fixed axes.
fn turned_by(degrees: [f64; 3]) -> BodyPlacement {
    let turns = [0, 1, 2].map(|at| turn(ORIGIN, AXES[at], degrees[at]));
    placement(&turns)
}

#[test]
fn a_placement_moves_a_point_as_its_motions_do() {
    let motions = [
        ResolvedBodyMotion::Translation([4.0, -2.0, 0.5]),
        turn([1.0, 2.0, 3.0], [1.0, 1.0, 0.0], 35.0),
        ResolvedBodyMotion::Translation([0.0, 7.0, 0.0]),
        turn([-5.0, 0.0, 1.0], [0.0, 0.2, -1.0], 210.0),
    ];
    let moved = motions.iter().fold(POINT, |at, motion| motion.moved(at));
    assert_close(placement(&motions).placed(POINT), moved);
}

#[test]
fn the_angles_are_about_x_then_y_then_z() {
    for degrees in [[30.0, 40.0, 50.0], [-120.0, -80.0, 170.0], [10.0, 0.0, 0.0]] {
        assert_close(turned_by(degrees).rotation_deg(), degrees);
    }
}

#[test]
fn a_right_angle_about_y_puts_the_complete_turn_into_x() {
    for y in [90.0, -90.0] {
        let placed = turned_by([25.0, y, 40.0]);
        let [x, found, z] = placed.rotation_deg();
        assert!((found - y).abs() < 1.0e-6 && z == 0.0, "{x} {found} {z}");
        assert_close(turned_by([x, y, 0.0]).placed(POINT), placed.placed(POINT));
    }
}

#[test]
fn a_return_to_the_start_is_the_identity() {
    let placed = placement(&[
        ResolvedBodyMotion::Translation([4.0, 0.0, 0.0]),
        turn(ORIGIN, AXES[2], 90.0),
        turn(ORIGIN, AXES[2], -90.0),
        ResolvedBodyMotion::Translation([-4.0, 0.0, 0.0]),
    ]);
    assert_close(placed.translation(), ORIGIN);
    assert_close(placed.rotation_deg(), ORIGIN);
}
