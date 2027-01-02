// SPDX-License-Identifier: GPL-2.0-only
//! The seam of a half cage on its symmetry plane (#4405).
use super::*;

fn plane() -> MirrorPlane {
    MirrorPlane::new([0.0; 3], [1.0, 0.0, 0.0]).unwrap()
}

/// A sheet of 4 x 4 faces from `gap` to `gap` + 4 cm. Its side at the plane is 1 cm higher.
fn half(gap: f64) -> SubdCage {
    let mut cage = SubdCage::plane_grid(4, 4, 4.0, 4.0).unwrap();
    for at in &mut cage.vertices {
        at[0] += 2.0 + gap;
        at[2] = if at[0] < 0.5 { 1.0 } else { 0.0 };
    }
    cage
}

fn column(cage: &SubdCage, x: f64) -> Vec<[f64; 3]> {
    let near = cage.vertices.iter().filter(|at| (at[0] - x).abs() < 1e-9);
    near.copied().collect()
}

#[test]
fn the_seam_is_on_the_plane_and_its_edges_are_square_to_it() {
    let made = half(0.05).aligned_to_plane(plane(), 0.1).unwrap();
    let (seam, beside) = (column(&made, 0.0), column(&made, 1.05));
    assert_eq!((seam.len(), beside.len()), (5, 5));
    for (on, next) in seam.iter().zip(&beside) {
        assert_eq!([on[1], on[2]], [next[1], next[2]]);
    }
    assert!(
        column(&made, 2.05).iter().all(|at| at[2] == 0.0),
        "these stay"
    );
}

/// The image joins the half without a bend: the two normals at the seam are the same.
#[test]
fn the_surface_is_smooth_across_the_plane() {
    let made = half(0.0).aligned_to_plane(plane(), 0.1).unwrap();
    let whole = made.joined_with_image(plane(), 1e-6).unwrap().unwrap();
    let beside = whole.vertices_beside();
    for (vertex, at) in whole.vertices.iter().enumerate() {
        if at[0] == 0.0 {
            let across = beside[vertex].iter().map(|other| whole.vertices[*other]);
            let off: Vec<_> = across.filter(|to| to[0] != 0.0).collect();
            assert_eq!(off.len(), 2);
            assert!(off.iter().all(|to| to[2] == at[2]), "{at:?} {off:?}");
        }
    }
}

#[test]
fn a_sharp_seam_keeps_the_vertices_beside_it() {
    let mut source = half(0.05);
    let seam: Vec<usize> = (0..25).filter(|it| source.vertices[*it][0] < 0.5).collect();
    for pair in seam.windows(2) {
        source
            .edge_creases
            .insert(canonical_edge(pair[0], pair[1]), 1.0);
    }
    let made = source.aligned_to_plane(plane(), 0.1).unwrap();
    assert_eq!(column(&made, 0.0).len(), 5);
    assert!(column(&made, 1.05).iter().all(|at| at[2] == 0.0));
}

#[test]
fn a_far_body_and_a_wrong_tolerance_are_refused() {
    let reason = |gap, tolerance| {
        let made = half(gap).aligned_to_plane(plane(), tolerance);
        made.unwrap_err().to_string()
    };
    assert!(reason(0.2, 0.1).contains("at most 0.1 cm"));
    let middle = reason(-2.0, 0.1);
    assert!(middle.contains("open border is 1 cm"), "{middle}");
    assert!(reason(0.0, 0.0).contains("welding tolerance 0 cm"));
    assert!(reason(0.0, f64::NAN).contains("NaN"));
}
