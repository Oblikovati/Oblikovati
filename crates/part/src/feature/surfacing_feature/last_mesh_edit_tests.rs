// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use std::cell::Cell;

fn triangle(height: f64) -> TriangleMesh {
    let corners = vec![[0.0, 0.0, height], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    TriangleMesh::new(corners, vec![[0, 1, 2]]).unwrap()
}

/// Ask for an edit whose result is the source itself, and count the edits.
fn ask(last: &LastMeshEdit, count: &Cell<u32>, mesh: &TriangleMesh, numbers: (u32, f64)) {
    let inputs = MeshToolInputs::default();
    let key = MeshEditKey {
        kind: SurfacingMeshKind::MeshReduce,
        mesh,
        numbers,
        inputs: &inputs,
    };
    let make = || {
        count.set(count.get() + 1);
        Ok::<_, String>(MeasuredMesh {
            mesh: mesh.clone(),
            deviation: Some(0.5),
        })
    };
    let made = last.get_or_make(key, make).unwrap();
    assert_eq!((&made.mesh, made.deviation), (mesh, Some(0.5)));
}

#[test]
fn equal_inputs_make_one_edit() {
    let (last, count) = (LastMeshEdit::new(), Cell::new(0));
    ask(&last, &count, &triangle(0.0), (0, 0.1));
    ask(&last, &count, &triangle(0.0), (0, 0.1));
    assert_eq!(count.get(), 1);
}

#[test]
fn a_different_mesh_or_number_makes_a_new_edit() {
    let (last, count) = (LastMeshEdit::new(), Cell::new(0));
    ask(&last, &count, &triangle(0.0), (0, 0.1));
    ask(&last, &count, &triangle(0.0), (0, 0.2));
    ask(&last, &count, &triangle(0.5), (0, 0.2));
    assert_eq!(count.get(), 3);
}

#[test]
fn a_failure_is_not_kept() {
    let (last, inputs, mesh) = (
        LastMeshEdit::new(),
        MeshToolInputs::default(),
        triangle(0.0),
    );
    let key = MeshEditKey {
        kind: SurfacingMeshKind::MeshReduce,
        mesh: &mesh,
        numbers: (0, 0.1),
        inputs: &inputs,
    };
    assert_eq!(last.get_or_make(key, || Err("no")).unwrap_err(), "no");
    let count = Cell::new(0);
    ask(&last, &count, &mesh, (0, 0.1));
    assert_eq!(count.get(), 1);
}
