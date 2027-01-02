// SPDX-License-Identifier: GPL-2.0-only
//! Curves through the nearest places of a mesh (#4405).
use super::{super::test_sheets::sheet, *};
use crate::surfacing::mesh::joined_meshes;

/// A half pipe along X with a radius of 6 cm.
fn pipe() -> TriangleMesh {
    sheet(20, |_, y| (36.0 - (y - 5.0).powi(2)).sqrt() - 6.0)
}

#[test]
fn the_curve_is_on_the_mesh_and_goes_through_the_nearest_places() {
    let mesh = pipe();
    let path = [[3.0, 1.0, 2.0], [7.0, 9.0, 2.0]];
    let curves = projected_normal(&mesh, &path).unwrap();
    assert_eq!(curves.len(), 1);
    let grid = TriangleGrid::new(&mesh).unwrap();
    let middles = curves[0].windows(2).map(|it| vec3::lerp(it[0], it[1], 0.5));
    let worst = middles.map(|at| grid.distance(at)).fold(0.0, f64::max);
    assert!(worst < 1e-9, "{worst} cm from the mesh");
    for step in 0..=20 {
        let at = vec3::lerp(path[0], path[1], f64::from(step) / 20.0);
        let lines = curves[0]
            .windows(2)
            .map(|it| distance_to_side([it[0], it[1]], at));
        let gap = lines.fold(f64::MAX, f64::min);
        assert!((gap - grid.distance(at)).abs() < 1e-3, "{at:?}: {gap}");
    }
}

#[test]
fn a_part_past_the_border_has_no_curve() {
    let curves =
        projected_normal(&sheet(5, |_, _| 0.0), &[[5.0, -3.0, 1.0], [5.0, 4.0, 1.0]]).unwrap();
    assert_eq!(curves.len(), 1);
    let ends = [curves[0][0], curves[0][curves[0].len() - 1]];
    assert!(vec3::dist(ends[0], [5.0, 0.0, 0.0]) < 1e-9, "{ends:?}");
    assert!(vec3::dist(ends[1], [5.0, 4.0, 0.0]) < 1e-9, "{ends:?}");
    let off = projected_normal(&sheet(5, |_, _| 0.0), &[[-3.0, 2.0, 0.0], [-3.0, 8.0, 0.0]]);
    assert!(
        off.unwrap_err()
            .to_string()
            .contains("Curve projects onto the mesh border only")
    );
}

#[test]
fn a_jump_to_another_part_starts_a_new_curve() {
    let mut far = sheet(5, |_, _| 0.0);
    far.vertices.iter_mut().for_each(|at| at[0] += 12.0);
    let both = joined_meshes(&[sheet(5, |_, _| 0.0), far]);
    let curves = projected_normal(&both, &[[2.0, 5.0, 1.0], [20.0, 5.0, 1.0]]).unwrap();
    let spans: Vec<[f64; 2]> = curves
        .iter()
        .map(|it| [it[0][0], it[it.len() - 1][0]])
        .collect();
    assert_eq!(spans.len(), 2, "{spans:?}");
    for (found, expected) in spans.concat().iter().zip([2.0, 10.0, 12.0, 20.0]) {
        assert!((found - expected).abs() < 1e-8, "{spans:?}");
    }
}

/// Below a point that goes across a deep valley, the nearest place jumps from one side to the other.
#[test]
fn a_jump_over_a_deep_valley_starts_a_new_curve() {
    let valley = |x: f64, _| -10.0 * (1.0 - (x - 5.0).abs() / 3.0).max(0.0);
    let path = [[1.0, 5.0, 1.0], [9.0, 5.0, 1.0]];
    let curves = projected_normal(&sheet(20, valley), &path).unwrap();
    let ends: Vec<f64> = curves.iter().map(|it| it[it.len() - 1][0]).collect();
    assert_eq!(curves.len(), 2, "{ends:?}");
    let shallow = |x: f64, _| -0.5 * (1.0 - (x - 5.0).abs() / 3.0).max(0.0);
    assert_eq!(
        projected_normal(&sheet(20, shallow), &path).unwrap().len(),
        1
    );
}
