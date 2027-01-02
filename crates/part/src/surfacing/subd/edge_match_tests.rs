// SPDX-License-Identifier: GPL-2.0-only
//! An edge of a cage reaches a target curve (#4405).
use super::*;

/// The edge at the low side of the first cell of a flat sheet with 4 x 4 cells.
fn sheet() -> (SubdCage, [usize; 2]) {
    let cage = SubdCage::plane_grid(4, 4, 8.0, 8.0).unwrap();
    let middle = |at: &[f64; 3]| at[0].abs() < 1e-9 && at[1].abs() < 1e-9;
    let center = cage.vertices.iter().position(middle).unwrap();
    let beside = cage.faces.iter().find_map(|face| {
        let at = face.iter().position(|vertex| *vertex == center)?;
        Some(face[(at + 1) % 4])
    });
    (cage, [center, beside.unwrap()])
}

/// A curve above the edge that starts and ends at the height `rise`.
fn above(cage: &SubdCage, edge: [usize; 2], rise: f64, bend: f64) -> NurbsCurve3D {
    let samples = edge_samples(cage, 1, edge).unwrap();
    let [start, end] = [samples[0].place, samples[samples.len() - 1].place];
    let up = |at: [f64; 3], z: f64| [at[0], at[1], at[2] + z];
    let middle = up(vec3::lerp(start, end, 0.5), rise + bend);
    let points = vec![up(start, rise), middle, up(end, rise)];
    NurbsCurve3D::from_cvs(2, points, None).unwrap()
}

/// The largest distance of the changed form from the curve, measured from the cage again.
fn measured(cage: &SubdCage, edge: [usize; 2], found: &EdgeMatch, curve: &NurbsCurve3D) -> f64 {
    let mut cage = cage.clone();
    for (vertex, shift) in &found.moves {
        cage.vertices[*vertex] = vec3::add(cage.vertices[*vertex], *shift);
    }
    let samples = edge_samples(&cage, 1, edge).unwrap();
    let points = curve.sample_like(&samples);
    points.into_iter().fold(0.0, f64::max)
}

impl NurbsCurve3D {
    fn sample_like(&self, samples: &[EdgeSample]) -> Vec<f64> {
        let (low, high) = self.domain();
        let near = |sample: &EdgeSample| {
            let at = (0..=2000).map(|i| low + (high - low) * f64::from(i) / 2000.0);
            let far = at.map(|t| vec3::dist(self.eval(t), sample.place));
            far.fold(f64::MAX, f64::min)
        };
        samples.iter().map(near).collect()
    }
}

#[test]
fn a_match_of_the_position_moves_only_the_edge_and_tells_the_gap() {
    let (cage, edge) = sheet();
    let curve = above(&cage, edge, 0.5, 0.0);
    let target = EdgeTarget {
        curve,
        faces: Vec::new(),
    };
    let found = match_edge(&cage, 1, edge, &target).unwrap();
    let moved: Vec<usize> = found.moves.iter().map(|(vertex, _)| *vertex).collect();
    assert_eq!(moved, edge);
    let real = measured(&cage, edge, &found, &target.curve);
    assert!((real - found.gap).abs() < 1e-4, "{real} != {}", found.gap);
    assert!(found.gap < 0.25, "{} is not near", found.gap);
}

#[test]
fn a_smooth_match_reaches_the_curve_and_the_direction_of_the_face() {
    let (cage, edge) = sheet();
    let curve = above(&cage, edge, 0.5, 0.2);
    let flat = |x: f64| [-8.0, 8.0].map(|y| [x, y, 0.5]).to_vec();
    let knots = || vec![0.0, 0.0, 1.0, 1.0];
    let face = NurbsSurfacePatch::new(1, 1, knots(), knots(), vec![flat(-8.0), flat(8.0)], None);
    let target = EdgeTarget {
        curve,
        faces: vec![face.unwrap()],
    };
    let found = match_edge(&cage, 1, edge, &target).unwrap();
    assert!(found.gap < 1e-3, "the gap is {} cm", found.gap);
    let mut cage = cage;
    for (vertex, shift) in &found.moves {
        cage.vertices[*vertex] = vec3::add(cage.vertices[*vertex], *shift);
    }
    for sample in edge_samples(&cage, 1, edge).unwrap() {
        let across = vec3::normalize(sample.across, 1e-9).unwrap();
        assert!(across[2].abs() < 1e-2, "{across:?} leaves the face");
    }
}

#[test]
fn an_edge_that_is_on_the_target_stays() {
    let (cage, edge) = sheet();
    let curve = above(&cage, edge, 0.0, 0.0);
    let target = EdgeTarget {
        curve,
        faces: Vec::new(),
    };
    let found = match_edge(&cage, 1, edge, &target).unwrap();
    assert!(found.gap < 1e-9);
    assert!(
        found
            .moves
            .iter()
            .all(|(_, shift)| vec3::norm(*shift) < 1e-6)
    );
}

#[test]
fn two_vertices_without_an_edge_are_refused() {
    let (cage, edge) = sheet();
    let curve = above(&cage, edge, 0.0, 0.0);
    let target = EdgeTarget {
        curve,
        faces: Vec::new(),
    };
    assert!(match_edge(&cage, 1, [0, cage.vertices.len() - 1], &target).is_err());
}
