// SPDX-License-Identifier: GPL-2.0-only
//! Chains of curves and of surfaces with a gap and with an angle (#4405).
use super::*;

const POSITION: ChainLimits = ChainLimits {
    gap: 0.001,
    angle: None,
};

fn line(from: Place, to: Place) -> Vec<Joint> {
    let places = (0..4).map(|i| {
        std::array::from_fn(|axis| from[axis] + (to[axis] - from[axis]) * f64::from(i) / 3.0)
    });
    let owner = ["b".into(), "e".into()];
    curve_joints(&CvNet::new(owner, [4, 1], places.collect()).unwrap())
}

#[test]
fn a_chain_goes_in_the_two_directions_and_stops_at_a_gap() {
    let objects = [
        line([0.0; 3], [4.0, 0.0, 0.0]),
        line([8.0, 0.0, 0.0], [4.0, 0.0, 0.0]),
        line([-3.0, 2.0, 0.0], [0.0; 3]),
        line([8.005, 0.0, 0.0], [9.0, 0.0, 0.0]),
    ];
    assert_eq!(chain_from(&objects, 0, POSITION), [0, 1, 2]);
    let wide = ChainLimits {
        gap: 0.01,
        angle: None,
    };
    assert_eq!(chain_from(&objects, 2, wide), [2, 0, 1, 3]);
    let tangent = ChainLimits {
        gap: 0.001,
        angle: Some(0.01),
    };
    assert_eq!(chain_from(&objects, 0, tangent), [0, 1]);
}

#[test]
fn two_sides_meet_when_their_ends_and_their_middle_are_the_same() {
    let side = |middle: f64, turned: bool| {
        let mut lines = vec![
            [[0.0; 3], [5.0, middle, 0.0]],
            [[5.0, middle, 0.0], [10.0, 0.0, 0.0]],
        ];
        if turned {
            lines.reverse();
            lines.iter_mut().for_each(|line| line.swap(0, 1));
        }
        side_joint(&[], &lines, 0.001).unwrap()
    };
    assert!(side(1.0, false).meets(&side(1.0, true), POSITION));
    assert!(!side(1.0, false).meets(&side(2.0, false), POSITION));
    let tangent = ChainLimits {
        angle: Some(0.1),
        ..POSITION
    };
    assert!(
        !side(1.0, false).meets(&side(1.0, true), tangent),
        "no known normal"
    );
}

#[test]
fn two_flat_surfaces_are_tangent_and_an_edge_of_a_box_is_not() {
    let net = |up: Place| {
        let along = [0.0, 10.0].map(|x| [x, 0.0, 0.0]);
        let places = [
            along,
            along.map(|at| std::array::from_fn(|i| at[i] + up[i])),
        ];
        CvNet::new(["b".into(), "f".into()], [2, 2], places.concat()).unwrap()
    };
    let side = |up: Place| {
        let net = net(up);
        side_joint(&[&net], &[[[0.0; 3], [10.0, 0.0, 0.0]]], 0.001).unwrap()
    };
    let tangent = ChainLimits {
        angle: Some(0.01),
        ..POSITION
    };
    let flat = side([0.0, 5.0, 0.0]);
    assert!(flat.meets(&side([0.0, -5.0, 0.0]), tangent));
    assert!(!flat.meets(&side([0.0, 0.0, 5.0]), tangent));
}
