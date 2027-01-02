// SPDX-License-Identifier: GPL-2.0-only
//! The check of the knots inside a surface, and the comb with the curvature of each side (#4405).

use super::{
    continuity_tests::{assert_row, chosen, switched},
    interior::{INTERIOR, NO_KNOTS},
    tests::Model,
};
use serde_json::{Value, json};

const CHECK: &str = super::continuity::CONTINUITY;

/// A surface of 50 mm along X from `x0`. Z is `slope` times the distance from X 50 mm.
fn side(x0: f64, slope: f64) -> Value {
    let row = |y: f64| [x0, x0 + 2.5, x0 + 5.0].map(|x| [x, y, (x - 5.0) * slope]);
    json!({ "uCurves": [row(0.0), row(5.0), row(10.0)] })
}

/// One surface that has a knot at X 50 mm, with a break of `degrees` there.
fn one_surface(degrees: f64) -> Model {
    let mut model = Model::with("networkSurface", &side(0.0, 0.0));
    model.add("networkSurface", &side(5.0, degrees.to_radians().tan()));
    let faces = model.clicks(CHECK, &[[2.0, 4.0], [7.0, 4.0]]).unwrap();
    let [first, second] = [0, 1].map(|index: usize| faces[index].trim_start_matches("face:"));
    let joined = json!({ "surface": first, "secondSurface": second, "type": "connect" });
    model.add("attach", &joined);
    model
}

/// Two arcs along X that touch at X 50 mm, with these heights of their middle points.
fn two_arcs(heights: [f64; 2]) -> Model {
    arcs_with_rows(heights, [[0.0, 5.0, 10.0]; 2])
}

/// The order of the rows along Y gives the side of the normal of each surface.
fn arcs_with_rows(heights: [f64; 2], rows: [[f64; 3]; 2]) -> Model {
    let arc = |side: usize| {
        let (x0, height) = ([0.0, 5.0][side], heights[side]);
        let row = |y: f64| [[x0, y, 0.0], [x0 + 2.5, y, height], [x0 + 5.0, y, 0.0]];
        json!({ "uCurves": rows[side].map(row) })
    };
    let mut model = Model::with("networkSurface", &arc(0));
    model.add("networkSurface", &arc(1));
    model
}

/// The curvature in 1/cm at the end of the parabola with the control points of `two_arcs`. It is
/// positive when the center of curvature is below the surface.
fn curvature_at_end(height: f64) -> f64 {
    let (bend, slope) = (height / 6.25, height / 2.5);
    bend / (1.0 + slope * slope).powf(1.5)
}

#[test]
fn a_break_inside_one_surface_is_found() {
    let mut model = one_surface(12.0);
    let options = [switched(INTERIOR), chosen("find", "G1 Tangent Continuity")];
    model.measure(CHECK, &[[2.0, 4.0]], &options);
    model.reopen();
    let shown = model.shown();
    assert_eq!(shown.problem, None);
    assert!(!shown.stations.is_empty());
    assert!(
        shown
            .stations
            .iter()
            .all(|(at, _)| (at[0] - 5.0).abs() < 1e-6)
    );
    assert_row(&shown, "Check Interior: on");
    assert_row(&shown, "Knot Line 1: misses G1: 12.00 deg");
}

#[test]
fn a_smooth_knot_passes() {
    let mut model = one_surface(0.0);
    model.measure(CHECK, &[[2.0, 4.0]], &[switched(INTERIOR)]);
    assert_row(&model.shown(), "Knot Line 1: G2 met");
}

#[test]
fn a_surface_without_a_knot_has_no_inside_to_check() {
    let mut model = Model::with("networkSurface", &side(0.0, 0.0));
    model.measure(CHECK, &[[2.0, 4.0]], &[switched(INTERIOR)]);
    assert_eq!(model.shown().problem.as_deref(), Some(NO_KNOTS));
}

#[test]
fn one_surface_is_not_sufficient_for_its_shared_edges() {
    let mut model = Model::with("networkSurface", &side(0.0, 0.0));
    let anchors = model.clicks(CHECK, &[[2.0, 4.0]]).unwrap();
    let refused = model
        .doc
        .add_locator(CHECK, &anchors, &[], super::tests::DOWN);
    assert!(refused.is_err());
    assert!(!model.doc.locator_takes_more_items(CHECK, &[]));
    assert!(
        model
            .doc
            .locator_takes_more_items(CHECK, &[switched(INTERIOR)])
    );
}

#[test]
fn the_needles_go_away_from_the_center_of_each_side() {
    let mut model = two_arcs([0.5, 0.25]);
    let sides = [[2.0, 4.0], [7.0, 4.0]];
    model.measure(CHECK, &sides, &[switched("Comb")]);
    let shown = model.shown();
    assert_eq!(shown.comb.len(), 2 * (100 + 99));
    let heights = shown.comb.iter().filter(|(path, _)| path[0][2] == 0.0);
    let heights: Vec<f64> = heights.map(|(path, _)| path[1][2]).collect();
    assert!(heights.iter().all(|height| *height > 0.0), "{heights:?}");
    assert!(shown.comb.iter().all(|(_, passes)| !passes));
}

/// The direction comes from the center of curvature, for each side of the normals and for a joint
/// between a hill and a valley. The length of a needle has the ratio of the curvature.
#[test]
fn the_needles_have_the_direction_and_the_size_of_the_exact_curvature() {
    let (up, down) = ([0.0, 5.0, 10.0], [10.0, 5.0, 0.0]);
    for rows in [[up, up], [down, up], [up, down], [down, down]] {
        for heights in [[0.5, 0.25], [-0.5, -0.25], [0.5, -0.25], [-0.25, 0.5]] {
            let mut model = arcs_with_rows(heights, rows);
            let sides = [[2.0, 4.0], [7.0, 4.0]];
            model.measure(CHECK, &sides, &[switched("Comb")]);
            let comb = model.shown().comb;
            assert_eq!(comb.len(), 2 * (100 + 99), "{heights:?} {rows:?}");
            let needle = |at: usize| {
                let [base, end] = [0, 1].map(|end| comb[at].0[end]);
                let along: [f64; 3] = std::array::from_fn(|axis| end[axis] - base[axis]);
                let size = along.iter().map(|it| it * it).sum::<f64>().sqrt();
                size * along[2].signum()
            };
            let found = [needle(50), needle(199 + 50)];
            let exact = heights.map(curvature_at_end);
            let scale = exact[0] / found[0];
            assert!(scale > 0.0, "{heights:?} {rows:?}: {found:?}, {exact:?}");
            let error = (found[1] * scale - exact[1]).abs();
            assert!(error < 1e-6, "{heights:?} {rows:?}: {found:?}, {exact:?}");
        }
    }
}

#[test]
fn flat_surfaces_have_no_comb() {
    let mut model = two_arcs([0.0; 2]);
    let sides = [[2.0, 4.0], [7.0, 4.0]];
    model.measure(CHECK, &sides, &[switched("Comb")]);
    let shown = model.shown();
    assert_eq!((shown.problem, shown.comb), (None, Vec::new()));
}
