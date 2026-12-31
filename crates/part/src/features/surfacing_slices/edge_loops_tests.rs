// SPDX-License-Identifier: GPL-2.0-only
//! One side of a loop finds the other sides (#4405).
use super::*;

const CORNERS: [[f64; 3]; 5] = [
    [0.0, 0.0, 0.0],
    [4.0, 0.0, 0.0],
    [4.0, 4.0, 0.0],
    [0.0, 4.0, 0.0],
    [0.0, 0.0, 0.0],
];

fn sides(name: &str, x: f64) -> Vec<KeyedCurve> {
    let at = |corner: [f64; 3]| [corner[0] + x, corner[1], corner[2]];
    let side = |(index, side): (usize, &[[f64; 3]])| {
        let line = NurbsCurve3D::line(at(side[0]), at(side[1]));
        (format!("{name}{index}"), line)
    };
    CORNERS.windows(2).enumerate().map(side).collect()
}

#[test]
fn one_side_of_each_loop_completes_both_loops() {
    let (mut a, mut b) = (sides("a", 0.0), sides("b", 9.0));
    let picked = vec![b.remove(1), a.remove(2)];
    a.extend(b);
    let keys = completed(picked, a).expect("two loops");
    assert_eq!(keys.len(), 8);
    assert_eq!((keys[0].as_str(), keys[4].as_str()), ("b1", "a2"));
}

#[test]
fn a_branch_or_an_open_path_completes_nothing() {
    let mut free = sides("a", 0.0);
    let picked = free.remove(0);
    let branch = NurbsCurve3D::line(CORNERS[1], [9.0, 9.0, 0.0]);
    let mut branched = free.clone();
    branched.push(("branch".into(), branch));
    assert!(completed(vec![picked.clone()], branched).is_none());
    free.pop();
    assert!(completed(vec![picked], free).is_none());
}
