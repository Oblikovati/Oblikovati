// SPDX-License-Identifier: GPL-2.0-only
use super::{
    super::{
        region::{RegionReach, RegionStep},
        test_sheets::sheet,
    },
    *,
};

const TAUBIN: [f64; 2] = [0.5, -0.53];

/// Heights that change their sign from each vertex to the next one.
fn noisy(height: f64) -> TriangleMesh {
    sheet(10, |x, y| {
        let is_even = (x + y).round() as i64 % 2 == 0;
        if is_even { height } else { -height }
    })
}

fn smoothed(mesh: &TriangleMesh, limits: SmoothLimits) -> TriangleMesh {
    smoothed_mesh(mesh, (TAUBIN, 4), &limits).unwrap()
}

fn moved(before: &TriangleMesh, after: &TriangleMesh) -> Vec<bool> {
    let pairs = before.vertices.iter().zip(&after.vertices);
    pairs.map(|(a, b)| a != b).collect()
}

#[test]
fn a_limit_of_the_travel_holds_each_vertex_near_its_first_place() {
    let mesh = noisy(0.1);
    let free = greatest_travel(&mesh, &smoothed(&mesh, SmoothLimits::default()));
    let limits = SmoothLimits {
        most_travel: Some(0.02),
        ..SmoothLimits::default()
    };
    let held = greatest_travel(&mesh, &smoothed(&mesh, limits));
    assert!(
        free > 0.05 && (held - 0.02).abs() < 1e-12,
        "{free} and {held}"
    );
}

#[test]
fn the_vertices_of_an_edge_with_an_angle_stay() {
    let roof = sheet(10, |x, y| (5.0 - (x - 5.0).abs()) + 0.01 * (y * 3.0).sin());
    let ridge = |mesh: &TriangleMesh| {
        let all = mesh.vertices.iter().copied();
        all.filter(|at| at[0] > 4.5 && at[2] > 4.9 && at[1] > 0.5 && at[1] < 9.5)
            .collect::<Vec<_>>()
    };
    let limits = SmoothLimits {
        keeps_features: true,
        ..SmoothLimits::default()
    };
    assert_eq!(ridge(&smoothed(&roof, limits)), ridge(&roof));
    let all = smoothed(&roof, SmoothLimits::default());
    assert_ne!(all.vertices[5 * 11 + 5], roof.vertices[5 * 11 + 5]);
}

#[test]
fn a_free_border_slides_along_itself_and_keeps_its_corners() {
    let mut mesh = sheet(4, |_, _| 0.0);
    mesh.vertices[2][1] = 5.8;
    let limits = SmoothLimits {
        frees_border: true,
        ..SmoothLimits::default()
    };
    let after = smoothed(&mesh, limits);
    assert!(after.vertices[2][1] < 5.7, "{:?}", after.vertices[2]);
    for (before, after) in mesh.vertices.iter().zip(&after.vertices).take(5) {
        assert_eq!(
            [before[0], before[2]],
            [after[0], after[2]],
            "off the border line"
        );
    }
    assert_eq!(after.vertices[0], mesh.vertices[0]);
    assert!(!moved(&mesh, &smoothed(&mesh, SmoothLimits::default()))[2]);
}

#[test]
fn only_the_region_changes_and_its_limit_is_feathered() {
    let mesh = noisy(0.05);
    let region = MeshRegion {
        seeds: vec![[5.2, 5.1, 0.0]],
        reach: RegionReach::Radius(3.0),
        steps: vec![RegionStep::Grow],
    };
    let run = |feather: f64| {
        let region = Some(region.clone());
        smoothed(
            &mesh,
            SmoothLimits {
                region,
                feather,
                ..SmoothLimits::default()
            },
        )
    };
    let (sharp, soft) = (run(0.0), run(2.5));
    let away = mesh.vertices.iter().zip(moved(&mesh, &sharp));
    let mut away = away.filter(|(at, _)| vec3::dist(**at, [5.0, 5.0, 0.0]) > 6.0);
    assert!(away.all(|(_, moved)| !moved));
    assert!(moved(&mesh, &sharp).iter().any(|it| *it));
    let total = |after: &TriangleMesh| {
        let pairs = mesh.vertices.iter().zip(&after.vertices);
        pairs.map(|(a, b)| vec3::dist(*a, *b)).sum::<f64>()
    };
    assert!(total(&soft) < total(&sharp));
    assert_eq!([feathered(0.0, 2.0), feathered(2.0, 2.0)], [0.0, 1.0]);
    assert!((feathered(1.0, 2.0) - 0.5).abs() < 1e-12);
}
