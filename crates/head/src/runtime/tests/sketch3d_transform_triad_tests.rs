// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use std::f64::consts::FRAC_PI_2;

fn near(at: [f64; 3], wanted: [f64; 3]) -> bool {
    at.iter().zip(wanted).all(|(a, b)| (a - b).abs() < 1e-9)
}

fn world(origin: [f64; 3]) -> TriadFrame {
    TriadFrame {
        origin,
        axes: WORLD_AXES,
    }
}

#[test]
fn a_motion_rotates_about_the_triad_and_then_moves_along_its_axes() {
    let mut motion = TriadMotion::default();
    assert!(motion.is_zero());
    motion.set_value(5, FRAC_PI_2);
    motion.set_value(2, 3.0);
    let moved = motion.apply(&world([1.0, 0.0, 0.0]), [2.0, 0.0, 0.0]);
    assert!(near(moved, [1.0, 1.0, 3.0]), "{moved:?}");
    assert_eq!((motion.value(5), motion.value(2)), (FRAC_PI_2, 3.0));
}

#[test]
fn a_motion_uses_the_axes_of_the_triad() {
    let frame = TriadFrame {
        origin: [0.0; 3],
        axes: axes_along([0.0, 2.0, 0.0]).expect("axes"),
    };
    let motion = TriadMotion {
        shift: [2.0, 0.0, 0.0],
        ..Default::default()
    };
    let moved = motion.apply(&frame, [1.0, 1.0, 1.0]);
    assert!(near(moved, [1.0, 3.0, 1.0]), "{moved:?}");
    assert_eq!(axes_along([0.0; 3]), None);
}

#[test]
fn a_view_line_holds_each_handle_at_the_value_below_the_pointer() {
    let from = |x: f64, y: f64| ViewRay {
        origin: [x, y, 10.0],
        direction: [0.0, 0.0, -1.0],
    };
    let frame = world([1.0, 0.0, 0.0]);
    let held = |handle: TriadHandle, x, y| handle.held_at(&from(x, y), &frame);
    let along = held(TriadHandle::Axis(0), 3.0, 0.5).expect("a place on X");
    assert!(near(along.shift, [2.0, 0.0, 0.0]), "{along:?}");
    let square = held(TriadHandle::Plane(2), 3.0, 0.5).expect("a place in XY");
    assert!(near(square.shift, [2.0, 0.5, 0.0]), "{square:?}");
    let turned = held(TriadHandle::Turn(2), 1.0, 4.0).expect("an angle");
    assert!((turned.turn[2] - FRAC_PI_2).abs() < 1e-9, "{turned:?}");
    assert_eq!(held(TriadHandle::Turn(0), 1.0, 4.0), None);
}

#[test]
fn a_handle_that_the_view_shows_from_its_edge_is_not_open() {
    let frame = world([0.0; 3]);
    let open = TriadHandle::ALL.map(|handle| handle.is_open_to(&frame, [0.0, 0.0, -5.0]));
    let [x, y, z, yz, xz, xy, turn_x, turn_y, turn_z] = open;
    assert!(x && y && xy && turn_z);
    assert!(!(z || yz || xz || turn_x || turn_y));
}

#[test]
fn a_turn_goes_the_short_way() {
    assert!((turn_between(3.0, -3.0) - (TAU - 6.0)).abs() < 1e-12);
    assert!((turn_between(0.5, 0.2) + 0.3).abs() < 1e-12);
}

#[test]
fn the_outline_of_a_reference_gives_its_direction() {
    let line: Line = [[0.0; 3], [0.0, 3.0, 0.0]];
    assert_eq!(direction_of(&[line], [9.0; 3]), Some([0.0, 1.0, 0.0]));
    let point: Line = [[0.0, 0.0, 2.0]; 2];
    assert_eq!(direction_of(&[point], [0.0; 3]), Some([0.0, 0.0, 1.0]));
    let edge: Line = [[0.0, 3.0, 0.0], [1.0, 3.0, 0.0]];
    let normal = direction_of(&[line, edge], [0.0; 3]).expect("the normal of a plane");
    assert!(near(normal.map(f64::abs), [0.0, 0.0, 1.0]), "{normal:?}");
    let above: Line = [[1.0, 3.0, 0.0], [1.0, 3.0, 1.0]];
    assert_eq!(direction_of(&[line, edge, above], [0.0; 3]), None);
    assert_eq!(middle_of(&[line, edge]), Some([0.5, 1.5, 0.0]));
    assert_eq!(middle_of(&[]), None);
}

#[test]
fn the_pointer_is_near_the_line_of_a_handle_and_not_near_its_extension() {
    let path = [[0, 0], [10, 0]];
    assert_eq!(pixels_to_path([5, 3], &path), 3.0);
    assert_eq!(pixels_to_path([14, 3], &path), 5.0);
}
