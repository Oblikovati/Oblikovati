// SPDX-License-Identifier: GPL-2.0-only
//! The surface has its section everywhere on the rail, not only at the solved places (#4405).

use super::*;
use crate::surfacing::fit_axis::SURFACE_FIT_TOL_CM;

const STRAIGHT: [f64; 4] = [0.0, 0.0, 1.0, 1.0];

/// An arc of 90 degrees with the radius `r` around the point x on the X axis.
fn arc([x, r]: [f64; 2]) -> SectionPoles {
    let half = std::f64::consts::FRAC_1_SQRT_2;
    let corner = [x, r, r, 1.0].map(|part| part * half);
    vec![plain_pole([x, r, 0.0]), corner, plain_pole([x, 0.0, r])]
}

#[test]
fn an_arc_with_a_radius_that_changes_has_its_radius_between_the_places() {
    let rail = FitAxis::new(1, &STRAIGHT);
    let section = FitAxis::new(2, &[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]);
    let radius = |t: f64| 2.0 + (6.0 * t).sin();
    let tube = section_along_rail(rail, &section, SURFACE_FIT_TOL_CM, &|t| {
        Ok(arc([10.0 * t, radius(t)]))
    });
    let tube = tube.expect("a tube").patch;
    assert_eq!((tube.u_degree, tube.v_degree), (3, 2));
    for step in 0..=60 {
        let t = f64::from(step) / 60.0;
        let [_, y, z] = tube.eval(t, 0.37);
        let gap = (y.hypot(z) - radius(t)).abs();
        assert!(gap < 1.2 * SURFACE_FIT_TOL_CM, "{gap} cm at {t}");
    }
}

#[test]
fn a_straight_section_on_a_straight_rail_keeps_the_rail() {
    let line = FitAxis::new(1, &STRAIGHT);
    let ends = |t: f64| Ok(vec![plain_pole([t, 0.0, 0.0]), plain_pole([t, 0.0, 2.0])]);
    let ruled = section_along_rail(line.clone(), &line, SURFACE_FIT_TOL_CM, &ends);
    let ruled = ruled.expect("a ruled surface").patch;
    assert_eq!((ruled.u_degree, &ruled.u_knots), (1, &line.knots));
    assert_eq!(ruled.weights, None);
}

#[test]
fn a_section_that_jumps_is_refused() {
    let line = FitAxis::new(1, &STRAIGHT);
    let jump = |t: f64| f64::from(u8::from(t > 0.3));
    let ends = |t: f64| {
        Ok(vec![
            plain_pole([t, 0.0, 0.0]),
            plain_pole([t, jump(t), 2.0]),
        ])
    };
    let refusal =
        section_along_rail(line.clone(), &line, SURFACE_FIT_TOL_CM, &ends).expect_err("a jump");
    assert!(refusal.contains("edge inside"), "{refusal}");
}

#[test]
fn a_section_without_a_place_tells_where() {
    let line = FitAxis::new(1, &STRAIGHT);
    let height = |t: f64| if t == 0.25 { f64::NAN } else { 2.0 };
    let lost = |t: f64| {
        Ok(vec![
            plain_pole([t, 0.0, 0.0]),
            plain_pole([t, 0.0, height(t)]),
        ])
    };
    let refusal =
        section_along_rail(line.clone(), &line, SURFACE_FIT_TOL_CM, &lost).expect_err("no place");
    assert!(refusal.contains("section at 0.25 of the rail"), "{refusal}");
}

/// The place of each solved section, and the surface with one curved edge.
fn wave(limit: f64) -> (Vec<f64>, NurbsSurfacePatch) {
    let line = FitAxis::new(1, &STRAIGHT);
    let solved = RefCell::new(Vec::new());
    let ends = |t: f64| {
        solved.borrow_mut().push(t);
        let height = (9.0 * t).sin();
        Ok(vec![
            plain_pole([10.0 * t, height, 0.0]),
            plain_pole([10.0 * t, height, 2.0]),
        ])
    };
    let made = section_along_rail(line.clone(), &line, limit, &ends).expect("a wave");
    (solved.into_inner(), made.patch)
}

fn largest_wave_gap(patch: &NurbsSurfacePatch) -> f64 {
    let gap = |step: i32| {
        let t = f64::from(step) / 200.0;
        (patch.eval(t, 0.5)[1] - (9.0 * t).sin()).abs()
    };
    (0..=200).map(gap).fold(0.0, f64::max)
}

#[test]
fn a_smaller_limit_gives_a_nearer_surface() {
    let gap = |limit: f64| largest_wave_gap(&wave(limit).1);
    let (coarse, fine) = (gap(SURFACE_FIT_TOL_CM), gap(5.0e-5));
    assert!(coarse > 5.0e-5, "{coarse} cm");
    assert!(fine < 1.2 * 5.0e-5, "{fine} cm");
}

/// A section can be the solution of a ball between two surfaces, which is slow.
#[test]
fn each_section_is_solved_one_time() {
    let (mut solved, _) = wave(5.0e-5);
    let calls = solved.len();
    solved.sort_by(f64::total_cmp);
    solved.dedup();
    assert_eq!(calls, solved.len());
}
