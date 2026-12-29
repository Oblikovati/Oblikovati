// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for tangent-continuous face chaining (#4432).

use super::*;

fn quad_face(key: u8, pts: [[f64; 3]; 4], normal: [f64; 3]) -> NamedFaceMesh {
    NamedFaceMesh {
        key: vec![key],
        triangles: vec![[pts[0], pts[1], pts[2]], [pts[0], pts[2], pts[3]]],
        normals: vec![[normal; 3], [normal; 3]],
    }
}

#[test]
fn tangent_curved_faces_chain_while_orthogonal_or_planar_do_not() {
    let cyl = quad_face(
        1,
        [
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [1.0, 1.0, 2.0],
            [1.0, 0.0, 2.0],
        ],
        [1.0, 0.0, 0.0],
    );
    let fillet = quad_face(
        2,
        [
            [1.0, 0.0, 2.0],
            [1.0, 1.0, 2.0],
            [0.8, 1.0, 2.5],
            [0.8, 0.0, 2.5],
        ],
        [0.998, 0.0, 0.06],
    );
    let cap = quad_face(
        3,
        [
            [0.8, 0.0, 2.5],
            [0.8, 1.0, 2.5],
            [0.0, 1.0, 2.5],
            [0.0, 0.0, 2.5],
        ],
        [0.0, 0.0, 1.0],
    );
    let meshes = [cyl, fillet, cap];
    let is_planar = [false, false, true];
    let vertices: Vec<_> = meshes.iter().map(face_sample_vertices).collect();
    let chain = bfs_face_chain(
        &meshes,
        &is_planar,
        &vertices,
        (0, FaceChainMode::TangentSameClass),
    );
    assert_eq!(chain, vec![vec![1], vec![2]]);
}

#[test]
fn shell_tangent_expands_curved_seed_to_tangent_planes_but_keeps_planar_seed_single() {
    // A cylindrical fillet smoothly bridging two orthogonal planar faces, plus an orthogonal cap.
    let plane_x = quad_face(
        1,
        [
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [1.0, 1.0, 2.0],
            [1.0, 0.0, 2.0],
        ],
        [1.0, 0.0, 0.0],
    );
    let fillet = NamedFaceMesh {
        key: vec![2],
        triangles: vec![
            [[1.0, 0.0, 2.0], [1.0, 1.0, 2.0], [0.8, 1.0, 2.2]],
            [[1.0, 0.0, 2.0], [0.8, 1.0, 2.2], [0.8, 0.0, 2.2]],
        ],
        normals: vec![
            [[1.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
            [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0, 1.0]],
        ],
    };
    let plane_z = quad_face(
        3,
        [
            [0.8, 0.0, 2.2],
            [0.8, 1.0, 2.2],
            [0.0, 1.0, 2.2],
            [0.0, 0.0, 2.2],
        ],
        [0.0, 0.0, 1.0],
    );
    let end_cap = quad_face(
        4,
        [
            [1.0, 0.0, 0.0],
            [1.0, 0.0, 2.0],
            [0.8, 0.0, 2.2],
            [0.0, 0.0, 0.0],
        ],
        [0.0, -1.0, 0.0],
    );
    let meshes = [plane_x, fillet, plane_z, end_cap];
    let is_planar = [true, false, true, true];
    let vertices: Vec<_> = meshes.iter().map(face_sample_vertices).collect();

    let from_fillet = bfs_face_chain(
        &meshes,
        &is_planar,
        &vertices,
        (1, FaceChainMode::ShellTangent),
    );
    assert_eq!(from_fillet, vec![vec![2], vec![1], vec![3]]);

    let from_plane = bfs_face_chain(
        &meshes,
        &is_planar,
        &vertices,
        (0, FaceChainMode::ShellTangent),
    );
    assert_eq!(from_plane, vec![vec![1]]);

    let connected = bfs_face_chain(
        &meshes,
        &is_planar,
        &vertices,
        (0, FaceChainMode::Connected),
    );
    assert_eq!(connected, vec![vec![1], vec![2], vec![4], vec![3]]);
}

#[test]
fn decode_and_encode_face_item_roundtrip() {
    let bytes = decode_face_item("face:01abff").expect("valid hex");
    assert_eq!(bytes, vec![0x01, 0xab, 0xff]);
    assert_eq!(encode_hex(&bytes), "01abff");
    assert!(decode_face_item("face:zz").is_err());
    assert!(decode_face_item("face:1").is_err());
}
