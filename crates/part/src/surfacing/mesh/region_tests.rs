// SPDX-License-Identifier: GPL-2.0-only
use super::{super::test_sheets::sheet, *};

fn region(at: Vec3, reach: RegionReach, steps: &[RegionStep]) -> MeshRegion {
    MeshRegion {
        seeds: vec![at],
        reach,
        steps: steps.to_vec(),
    }
}

fn count(mesh: &TriangleMesh, region: &MeshRegion) -> usize {
    let chosen = region_triangles(mesh, region).unwrap();
    chosen.iter().filter(|it| **it).count()
}

/// The sheet has 4 x 4 cells with two triangles, and it goes up after the middle.
fn bent() -> TriangleMesh {
    sheet(4, |x, _| (x - 5.0).max(0.0))
}

#[test]
fn the_angle_limits_the_region_to_the_flat_side() {
    let mesh = bent();
    let flat = region([1.0, 1.0, 0.0], RegionReach::Angle(3.0), &[]);
    assert_eq!(count(&mesh, &flat), 16);
    let all = region([1.0, 1.0, 0.0], RegionReach::Angle(60.0), &[]);
    assert_eq!(count(&mesh, &all), 32);
}

#[test]
fn a_radius_and_one_triangle_take_less() {
    let mesh = sheet(10, |_, _| 0.0);
    let at = [5.5, 5.2, 0.0];
    assert_eq!(count(&mesh, &region(at, RegionReach::Triangle, &[])), 1);
    let near = count(&mesh, &region(at, RegionReach::Radius(1.0), &[]));
    assert!((2..40).contains(&near), "{near}");
}

#[test]
fn the_steps_change_the_region_in_their_order() {
    use RegionStep::{Grow, GrowAll, Invert};
    let mesh = bent();
    let after = |steps: &[RegionStep]| {
        count(
            &mesh,
            &region([1.0, 1.0, 0.0], RegionReach::Angle(3.0), steps),
        )
    };
    assert_eq!(after(&[Grow]), 20);
    assert_eq!(after(&[Invert]), 16);
    assert_eq!(after(&[Grow, Invert]), 12);
    assert_eq!(after(&[Invert, Grow]), 20);
    assert_eq!(after(&[GrowAll]), 32);
}

#[test]
fn a_division_keeps_all_triangles_and_refuses_an_empty_side() {
    let mesh = bent();
    let flat = region([1.0, 1.0, 0.0], RegionReach::Angle(3.0), &[]);
    let [part, rest] = divided_mesh(&mesh, &flat).unwrap();
    assert_eq!([part.triangles.len(), rest.triangles.len()], [16, 16]);
    assert_eq!([part.vertices.len(), rest.vertices.len()], [15, 15]);
    let all = region([1.0, 1.0, 0.0], RegionReach::Angle(60.0), &[]);
    let cause = divided_mesh(&mesh, &all).unwrap_err().to_string();
    assert!(cause.contains("32 of 32"), "{cause}");
    let wrong = region([1.0, 1.0, 0.0], RegionReach::Angle(0.0), &[]);
    assert!(region_triangles(&mesh, &wrong).is_err());
}
