// SPDX-License-Identifier: GPL-2.0-only
//! Offsets of a tight bend (#4405).
use super::cut_loops::*;
use crate::surfacing::curves::NurbsCurve3D;

const UP: [f64; 3] = [0.0, 0.0, 1.0];

/// A narrow bow, whose bend has a radius of less than 0.5 cm.
fn tight_bend() -> NurbsCurve3D {
    let cvs = vec![[0.0; 3], [4.0, 6.0, 0.0], [4.0, 6.0, 0.0], [5.0, 0.0, 0.0]];
    NurbsCurve3D::from_cvs(3, cvs, None).expect("bow")
}

fn places(curve: &NurbsCurve3D) -> Vec<Flat> {
    let (start, end) = curve.domain();
    let at = |i: usize| curve.eval(start + (end - start) * i as f64 / 400.0);
    (0..=400).map(|i| [at(i)[0], at(i)[1]]).collect()
}

#[test]
fn an_offset_of_a_tight_bend_has_no_loop() {
    let source = tight_bend();
    let raw = FlatOffset::new(&source, UP, -0.5).expect("offset");
    assert_eq!(
        raw.kept_ranges().expect("ranges").len(),
        2,
        "one loop to cut"
    );
    let clean = offset_without_loops(&source, UP, -0.5).expect("clean offset");
    assert_eq!(next_loop(&places(&clean), 0), None);
    let far = places(&clean).into_iter().map(|at| nearest(&source, at));
    assert!(
        far.into_iter().all(|gap| gap > 0.5 - 1e-3),
        "the offset keeps its distance"
    );
}

fn nearest(source: &NurbsCurve3D, at: Flat) -> f64 {
    let gaps = places(source)
        .into_iter()
        .map(|q| (q[0] - at[0]).hypot(q[1] - at[1]));
    gaps.fold(f64::INFINITY, f64::min)
}

#[test]
fn an_offset_without_a_loop_stays_one_curve() {
    let source = tight_bend();
    let offset = FlatOffset::new(&source, UP, 0.5).expect("offset");
    assert_eq!(offset.kept_ranges().expect("ranges").len(), 1);
}
