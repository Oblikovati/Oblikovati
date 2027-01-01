// SPDX-License-Identifier: GPL-2.0-only
//! Which sizes of the mesh tools follow a parameter (#4405).
use super::*;
use crate::surfacing::mesh::TriangleMesh;

fn tool(kind: SurfacingMeshKind, factor: f64) -> SurfacingOperation {
    SurfacingOperation::MeshSurface {
        kind,
        mesh: TriangleMesh {
            vertices: Vec::new(),
            triangles: Vec::new(),
        },
        iterations: 0,
        factor,
        inputs: MeshToolInputs::default(),
    }
}

fn factor_after(kind: SurfacingMeshKind, factor: f64, key: &str) -> Option<f64> {
    let mut op = tool(kind, factor);
    let is_applied = apply_mesh_size(&mut op, key, 0.25);
    let SurfacingOperation::MeshSurface { factor, .. } = op else {
        unreachable!("the operation keeps its kind");
    };
    is_applied.then_some(factor)
}

#[test]
fn the_size_of_each_mesh_tool_follows_its_parameter() {
    use SurfacingMeshKind as K;
    for (kind, key) in [
        (K::MeshReduce, "deviation"),
        (K::MeshOffset, "distance"),
        (K::MeshWeld, "tolerance"),
        (K::MeshStitch, "tolerance"),
        (K::MeshPatch, "maxEdgeLength"),
    ] {
        assert_eq!(factor_after(kind, 1.0, key), Some(0.25), "{kind:?}");
    }
    assert_eq!(factor_after(K::MeshSmooth, 0.5, "distance"), None);
}

#[test]
fn a_limit_that_the_tool_does_not_use_follows_nothing() {
    assert_eq!(
        factor_after(SurfacingMeshKind::MeshReduce, 0.0, "deviation"),
        None
    );
    let mut smooth = tool(SurfacingMeshKind::MeshSmooth, 0.5);
    assert!(!apply_mesh_size(&mut smooth, "maxMovement", 0.25));
}
