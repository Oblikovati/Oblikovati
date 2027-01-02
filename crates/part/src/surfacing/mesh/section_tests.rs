// SPDX-License-Identifier: GPL-2.0-only
//! The sections of a cube and of a flat sheet of triangles.
use super::*;

/// A cube from 0 to 2 cm. Each triangle has its own vertices, as in an STL file.
fn cube() -> TriangleMesh {
    let corner = |index: usize| [index & 1, (index >> 1) & 1, index >> 2].map(|it| it as f64 * 2.0);
    let faces = [
        [0, 2, 3, 1],
        [4, 5, 7, 6],
        [0, 1, 5, 4],
        [2, 6, 7, 3],
        [0, 4, 6, 2],
        [1, 3, 7, 5],
    ];
    let halves = faces
        .iter()
        .flat_map(|[a, b, c, d]| [[*a, *b, *c], [*a, *c, *d]]);
    let vertices: Vec<Vec3> = halves.flatten().map(corner).collect();
    let triangles = (0..12).map(|index| [0, 1, 2].map(|corner| index * 3 + corner));
    TriangleMesh::new(vertices, triangles.collect()).unwrap()
}

fn sheet() -> TriangleMesh {
    let vertices = vec![[0.0; 3], [4.0, 0.0, 0.0], [4.0, 3.0, 0.0], [0.0, 3.0, 0.0]];
    TriangleMesh::new(vertices, vec![[0, 1, 2], [0, 2, 3]]).unwrap()
}

fn length(curve: &NurbsCurve3D) -> f64 {
    let ends = curve.control_points.windows(2);
    ends.map(|ends| vec3::dist(ends[0], ends[1])).sum()
}

fn cut(mesh: &TriangleMesh, origin: Vec3, normal: Vec3) -> Vec<NurbsCurve3D> {
    mesh.section_curves([origin, normal]).unwrap()
}

#[test]
fn a_closed_mesh_gives_one_closed_line() {
    let found = cut(&cube(), [0.5, 0.0, 0.0], [1.0, 0.0, 0.0]);
    assert_eq!(found.len(), 1);
    let poles = &found[0].control_points;
    assert_eq!(poles.first(), poles.last());
    assert!(poles.iter().all(|at| at[0] == 0.5), "{poles:?}");
    assert!((length(&found[0]) - 8.0).abs() < 1e-12);
}

/// The two halves of a plane at the side of the cube: only one of them has the cube behind it.
#[test]
fn a_plane_through_vertices_gives_the_line_one_time() {
    let diagonal = 0.5_f64.sqrt();
    let found = cut(&cube(), [0.0; 3], [diagonal, -diagonal, 0.0]);
    assert_eq!(found.len(), 1);
    assert!((length(&found[0]) - (4.0 + 32.0_f64.sqrt())).abs() < 1e-9);
    let at_side = [1.0, -1.0].map(|way| cut(&cube(), [2.0, 0.0, 0.0], [way, 0.0, 0.0]).len());
    assert_eq!(at_side, [1, 0]);
}

#[test]
fn an_open_mesh_gives_an_open_line_from_border_to_border() {
    let found = cut(&sheet(), [1.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let poles = &found[0].control_points;
    assert_eq!((found.len(), length(&found[0])), (1, 3.0));
    assert_ne!(poles.first(), poles.last());
    assert!(cut(&sheet(), [9.0, 0.0, 0.0], [1.0, 0.0, 0.0]).is_empty());
}
