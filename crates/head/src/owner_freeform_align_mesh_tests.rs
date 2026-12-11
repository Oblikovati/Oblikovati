// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for Freeform Align Form vertex/symmetry picking and rigid transforms (#3918).
use super::*;
use oblikovati_model::feature::work_plane::{WorkPlaneOrigin, WorkPlaneReference};

fn default_box_with_length_symmetry() -> FreeformBoxSpec {
    FreeformBoxSpec {
        plane: WorkPlaneReference::Origin(WorkPlaneOrigin::XY),
        center_cm: [0.0, 0.0],
        length_cm: 7.5,
        width_cm: 5.0,
        height_cm: 2.5,
        length_faces: 2,
        width_faces: 2,
        height_faces: 2,
        direction: FreeformBoxDirection::OneSide,
        symmetry_length: true,
        symmetry_width: false,
        symmetry_height: false,
    }
}

#[test]
fn vertex_align_to_yz_plane_translates_vertex_onto_plane() {
    let spec = default_box_with_length_symmetry();
    let verts =
        extract_box_control_vertices(&SketchPlane::xy(), &spec, &AlignTransform::identity());
    let picked = pick_nearest_vertex([[-3.75, -2.5, 10.0], [0.0, 0.0, -1.0]], &verts)
        .expect("expected corner vertex hit");
    assert!((picked[0] - (-3.75)).abs() < 1e-6);

    let yz = AlignPlaneFrame::from_sketch_plane(
        &oblikovati_model::sketch::SketchPlane::yz(),
        "YZ Plane",
    );
    let tx = compute_vertex_align_transform(picked, &yz, false);
    let moved = tx.apply_point(picked);
    assert!(
        moved[0].abs() < 1e-6,
        "expected vertex on YZ plane, got {moved:?}"
    );
    assert!((tx.translation[0] - 3.75).abs() < 1e-6);
}

#[test]
fn symmetry_plane_pick_and_align_to_xz_plane_rotates_normal() {
    let spec = default_box_with_length_symmetry();
    let planes =
        extract_box_symmetry_planes(&SketchPlane::xy(), &spec, &AlignTransform::identity());
    assert_eq!(planes.len(), 1);
    let picked = pick_nearest_symmetry_plane([[5.0, 0.0, 2.7], [-1.0, 0.0, 0.0]], &planes)
        .expect("expected length symmetry plane hit");
    assert_eq!(picked.frame.label, "Length Symmetry");

    let xz = AlignPlaneFrame::from_sketch_plane(
        &oblikovati_model::sketch::SketchPlane::xz(),
        "XZ Plane",
    );
    let tx = compute_plane_align_transform(&picked.frame, &xz, false);
    let aligned_n = tx.apply_dir(picked.frame.normal);
    assert!((dot3(aligned_n, xz.normal) - 1.0).abs() < 1e-6);
    let aligned_o = tx.apply_point(picked.frame.origin);
    assert!(aligned_o[1].abs() < 1e-6);

    // Edge-on top-view ray parallel to the Length Symmetry plane still picks it cleanly.
    let edge_on = pick_nearest_symmetry_plane([[0.05, 0.0, 10.0], [0.0, 0.0, -1.0]], &planes)
        .expect("expected edge-on symmetry plane hit");
    assert_eq!(edge_on.frame.label, "Length Symmetry");
}

#[test]
fn compose_accumulates_sequential_translations() {
    let first = AlignTransform {
        rotation: AlignTransform::identity().rotation,
        translation: [3.75, 0.0, 0.0],
    };
    let second = AlignTransform {
        rotation: AlignTransform::identity().rotation,
        translation: [0.0, 2.5, 0.0],
    };
    let combined = second.compose(&first);
    let moved = combined.apply_point([0.0, 0.0, 0.0]);
    assert!((moved[0] - 3.75).abs() < 1e-6);
    assert!((moved[1] - 2.5).abs() < 1e-6);
}
