// SPDX-License-Identifier: GPL-2.0-only
//! Curves that go to a mesh along rays (#4405).
use super::{super::test_sheets::sheet, *};
use crate::surfacing::mesh::{joined_meshes, vertex_gaps};

const DOWN: Rays = Rays::Along([0.0, 0.0, -1.0]);

fn worst_gap(mesh: &TriangleMesh, curve: &[Vec3]) -> f64 {
    let middles = curve.windows(2).map(|it| vec3::lerp(it[0], it[1], 0.5));
    let places = TriangleMesh {
        vertices: curve.iter().copied().chain(middles).collect(),
        triangles: Vec::new(),
    };
    vertex_gaps(&places, mesh).into_iter().fold(0.0, f64::max)
}

#[test]
fn a_projection_is_exactly_on_each_triangle_that_it_crosses() {
    let mesh = sheet(20, |x, y| (x * 0.7).sin() + (y * 0.5).cos());
    let curves = projected_along(
        &mesh,
        &[[1.0, 1.0, 5.0], [7.0, 4.0, 6.0], [8.0, 9.0, 4.0]],
        DOWN,
    );
    let [curve] = &curves[..] else {
        panic!("expected one curve, got {}", curves.len());
    };
    assert!(
        worst_gap(&mesh, curve) < 1e-12,
        "{}",
        worst_gap(&mesh, curve)
    );
    let mut ends = [curve[0], curve[curve.len() - 1]].map(|[x, y, _]| [x, y]);
    ends.sort_by(|a, b| a[0].total_cmp(&b[0]));
    for (found, expected) in ends.concat().iter().zip([1.0, 1.0, 8.0, 9.0]) {
        assert!((found - expected).abs() < 1e-9, "{ends:?}");
    }
}

#[test]
fn each_layer_has_its_curve_and_the_border_trims_it() {
    let both = joined_meshes(&[sheet(4, |_, _| 0.0), sheet(4, |_, _| 3.0)]);
    let curves = projected_along(&both, &[[5.0, -4.0, 9.0], [5.0, 20.0, 9.0]], DOWN);
    assert_eq!(curves.len(), 2);
    for curve in curves {
        let ys = [curve[0][1], curve[curve.len() - 1][1]];
        assert_eq!([ys[0].min(ys[1]), ys[0].max(ys[1])], [0.0, 10.0]);
    }
    assert!(projected_along(&both, &[[20.0, 0.0, 9.0], [20.0, 5.0, 9.0]], DOWN).is_empty());
    assert!(projected_along(&both, &[[5.0, 5.0, 9.0], [5.0, 5.0, 7.0]], DOWN).is_empty());
}

#[test]
fn rays_from_the_eye_make_a_larger_curve_on_a_farther_mesh() {
    let eye = Rays::From([5.0, 5.0, 4.0]);
    let curves = projected_along(
        &sheet(5, |_, _| 0.0),
        &[[4.0, 5.1, 2.0], [6.0, 5.1, 2.0]],
        eye,
    );
    let xs: Vec<f64> = curves[0].iter().map(|at| at[0]).collect();
    let (low, high) = (
        xs.iter().fold(9.0_f64, |a, b| a.min(*b)),
        xs.iter().fold(0.0_f64, |a, b| a.max(*b)),
    );
    assert!(
        (low - 3.0).abs() < 1e-12 && (high - 7.0).abs() < 1e-12,
        "{low} to {high}"
    );
    // A mesh behind the eye is not seen.
    assert!(
        projected_along(
            &sheet(5, |_, _| 8.0),
            &[[4.0, 5.1, 2.0], [6.0, 5.1, 2.0]],
            eye
        )
        .is_empty()
    );
}

#[test]
fn the_chords_of_a_curve_are_near_it_and_a_polyline_stays_as_it_is() {
    let arch = [[0.0; 3], [0.0, 4.0, 0.0], [8.0, 4.0, 0.0], [8.0, 0.0, 0.0]];
    let line = NurbsCurve3D::from_cvs(1, arch.to_vec(), None).unwrap();
    assert_eq!(curve_path(&line), arch);
    let smooth = NurbsCurve3D::from_cvs(3, arch.to_vec(), None).unwrap();
    let path = curve_path(&smooth);
    let gap = |part: f64| {
        let at = smooth.eval(part);
        let chords = path
            .windows(2)
            .map(|it| distance_to_side([it[0], it[1]], at));
        chords.fold(f64::MAX, f64::min)
    };
    let worst = (0..=1000)
        .map(|it| gap(f64::from(it) / 1000.0))
        .fold(0.0, f64::max);
    assert!(
        worst < 1.1 * SOURCE_CHORD_CM && path.len() < 400,
        "{worst} cm with {}",
        path.len()
    );
}
