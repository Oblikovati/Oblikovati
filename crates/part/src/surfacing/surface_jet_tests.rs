// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::vec3::dist;

/// A surface of degree 3 and 2 with two spans in U, and with weights that are not equal.
fn weighted_patch() -> NurbsSurfacePatch {
    let height = |i: usize, j: usize| ((i * i * 3 + j * 5) % 7) as f64 * 0.2;
    let row = |i: usize| (0..3).map(move |j| [i as f64, 1.5 * j as f64, height(i, j)]);
    let weight = |i: usize, j: usize| 1.0 + 0.3 * ((i + 2 * j) % 3) as f64;
    NurbsSurfacePatch::new(
        3,
        2,
        vec![0.0, 0.0, 0.0, 0.0, 0.4, 1.0, 1.0, 1.0, 1.0],
        vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        (0..5).map(|i| row(i).collect()).collect(),
        Some(
            (0..5)
                .map(|i| (0..3).map(|j| weight(i, j)).collect())
                .collect(),
        ),
    )
    .unwrap()
}

#[test]
fn each_derivative_is_the_change_of_the_one_below_it() {
    let patch = weighted_patch();
    let step = 1e-5;
    let jet = |u, v| SurfaceJet::of_patch(&patch, [u, v]);
    let slope = |a: [f64; 3], b: [f64; 3]| scale(sub(a, b), 0.5 / step);
    let (here, in_u) = (jet(0.3, 0.6), [jet(0.3 + step, 0.6), jet(0.3 - step, 0.6)]);
    let in_v = [jet(0.3, 0.6 + step), jet(0.3, 0.6 - step)];
    let (_, du, dv) = patch.eval_with_partials(0.3, 0.6);
    assert!(dist(here.first[0], du) < 1e-12 && dist(here.first[1], dv) < 1e-12);
    for k in 0..2 {
        let expected = slope(in_u[0].first[k], in_u[1].first[k]);
        assert!(dist(here.second[k], expected) < 1e-7, "second {k}");
    }
    for k in 0..3 {
        let along_u = slope(in_u[0].second[k], in_u[1].second[k]);
        let along_v = slope(in_v[0].second[k], in_v[1].second[k]);
        assert!(dist(here.third[k], along_u) < 1e-6, "third {k}");
        assert!(dist(here.third[k + 1], along_v) < 1e-6, "third {}", k + 1);
    }
}

fn assert_near(found: f64, expected: f64) {
    assert!(
        (found - expected).abs() < 1.0e-12,
        "{found}, not {expected}"
    );
}

/// The surface `z = x²/2 + 0.5 x³` with `x = u + v + u²` and `y = v`: the lines of the
/// parameters are not square, and one has a changing speed.
#[test]
fn the_rate_of_a_surface_does_not_come_from_its_parameters() {
    let jet = SurfaceJet {
        first: [[1.0, 0.0, 0.0], [1.0, 1.0, 0.0]],
        second: [[2.0, 0.0, 1.0], [0.0, 0.0, 1.0], [0.0, 0.0, 1.0]],
        third: [
            [0.0, 0.0, 9.0],
            [0.0, 0.0, 5.0],
            [0.0, 0.0, 3.0],
            [0.0, 0.0, 3.0],
        ],
    };
    let up = [0.0, 0.0, 1.0];
    let rate = |direction| section_curvature_rate(&jet, up, direction).unwrap();
    assert_near(rate([1.0, 0.0, 0.0]), 3.0);
    assert_near(rate([-1.0, 0.0, 0.0]), -3.0);
    assert_near(rate([0.0, 1.0, 0.0]), 0.0);
    let bend = |direction| section_curvature(&jet, up, direction).unwrap();
    assert_near(bend([1.0, 0.0, 0.0]), 1.0);
    assert_near(bend([0.0, 1.0, 0.0]), 0.0);
}

#[test]
fn a_point_without_a_tangent_plane_has_no_rate() {
    let jet = SurfaceJet {
        first: [[1.0, 0.0, 0.0]; 2],
        second: [[0.0; 3]; 3],
        third: [[0.0; 3]; 4],
    };
    let rate = section_curvature_rate(&jet, [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    assert_eq!(rate, None);
    assert_eq!(jet.normal(), None);
}
