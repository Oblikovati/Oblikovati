// SPDX-License-Identifier: GPL-2.0-only
//! Positions with a known movement (#4405).
use super::{super::test_sheets::sheet, *};

/// A surface whose shape tells each of the six movements.
fn wave(x: f64, y: f64) -> f64 {
    (x * 0.7).sin() + 0.8 * (y * 0.6).cos() + 0.05 * x * y
}

fn moved(mesh: &TriangleMesh, pose: &RigidPose) -> TriangleMesh {
    let mut moved = mesh.clone();
    moved
        .vertices
        .iter_mut()
        .for_each(|at| *at = pose.apply(*at));
    moved
}

fn position(target: TriangleMesh) -> MeshPosition {
    MeshPosition {
        target,
        pairs: Vec::new(),
        steps: 50,
        tolerance: 1e-7,
    }
}

fn greatest_gap(one: &TriangleMesh, other: &TriangleMesh) -> f64 {
    let pairs = one.vertices.iter().zip(&other.vertices);
    pairs.map(|(a, b)| vec3::dist(*a, *b)).fold(0.0, f64::max)
}

const SMALL: ([f64; 3], [f64; 3]) = ([0.05, -0.04, 0.08], [0.2, -0.15, 0.3]);

#[test]
fn a_moved_copy_goes_back_to_its_place_without_pairs() {
    let target = sheet(20, wave);
    let pose = RigidPose::around([5.0, 5.0, 0.0], SMALL.0, SMALL.1);
    let found = aligned_mesh(&moved(&target, &pose), &position(target.clone())).unwrap();
    let gap = greatest_gap(&found, &target);
    assert!(gap < 1e-6, "{gap} cm");
    let [average, standard, largest] = target_deviation(&found, &target).unwrap();
    assert!(
        average <= largest && standard <= largest && largest < 1e-6,
        "{largest} cm"
    );
}

#[test]
fn pairs_bring_a_mesh_from_far_away_near_its_target() {
    let target = sheet(20, wave);
    let pose = RigidPose::around([5.0, 5.0, 0.0], [0.3, 0.2, 2.5], [40.0, 3.0, 9.0]);
    let scan = moved(&target, &pose);
    let mut far = position(target.clone());
    let cause = aligned_mesh(&scan, &far).unwrap_err().to_string();
    assert!(cause.contains("Meshes do not overlap"), "{cause}");
    // The points of a user have errors, and the search removes them.
    let pair = |at: usize| {
        [
            scan.vertices[at],
            vec3::add(target.vertices[at], [0.1, -0.1, 0.05]),
        ]
    };
    far.pairs = [0, 20, 430].map(pair).to_vec();
    let gap = greatest_gap(&aligned_mesh(&scan, &far).unwrap(), &target);
    assert!(gap < 1e-6, "{gap} cm");
}

/// On a flat target only the height and two turns have a best value, and the mesh keeps the rest.
#[test]
fn a_mesh_does_not_slide_on_a_flat_target() {
    let target = sheet(4, |_, _| 0.0);
    let scan = moved(
        &target,
        &RigidPose::around([5.0, 5.0, 0.0], [0.0; 3], [3.0, 0.0, 0.5]),
    );
    let found = aligned_mesh(&scan, &position(target.clone())).unwrap();
    let expected = moved(
        &target,
        &RigidPose::around([0.0; 3], [0.0; 3], [3.0, 0.0, 0.0]),
    );
    assert!(greatest_gap(&found, &expected) < 1e-9);
}

/// The part of the mesh that is not over the target does not pull it, and it is not measured.
#[test]
fn a_mesh_with_half_of_it_on_the_target_finds_its_place() {
    let whole = sheet(20, wave);
    let mut half = whole.clone();
    half.triangles
        .retain(|it| it.iter().all(|at| whole.vertices[*at][0] <= 5.01));
    let pose = RigidPose::around([5.0, 5.0, 0.0], [0.01, -0.01, 0.01], [0.02, -0.02, 0.05]);
    let found = aligned_mesh(&moved(&whole, &pose), &position(half.clone())).unwrap();
    let gap = greatest_gap(&found, &whole);
    assert!(gap < 1e-5, "{gap} cm");
    let [.., largest] = target_deviation(&found, &half).unwrap();
    assert!(largest < 1e-5, "{largest} cm");
}

#[test]
fn a_shifted_sheet_has_its_height_as_each_deviation() {
    let target = sheet(4, |_, _| 0.0);
    let high = sheet(8, |_, _| 0.25);
    let [average, standard, largest] = target_deviation(&high, &target).unwrap();
    assert!((average - 0.25).abs() < 1e-12 && (largest - 0.25).abs() < 1e-12);
    assert!(standard < 1e-12);
}
