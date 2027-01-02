// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    feature::surfacing_feature::{MeshFeatureOptions, SurfacingMeshKind, SurfacingOperation},
    kernel::transient_brep::{build_model_definition_shape, certify_shape},
    surfacing::mesh::TriangleMesh,
};
use martensite_tkbrep::{brep::BRepTool, topexp, topods};
use martensite_tkg3d::top_abs::Orientation;

/// The body that the mesh tool makes from these triangles.
fn body_of(points: Vec<Point>, corners: Vec<[usize; 3]>) -> BrepBodyModel {
    let made = SurfacingOperation::MeshSurface {
        kind: SurfacingMeshKind::NurbsToMesh,
        mesh: TriangleMesh::new(points, corners).unwrap(),
        iterations: 0,
        factor: 0.0,
        inputs: Default::default(),
    };
    made.build_body_model_with_mesh_options(Some(MeshFeatureOptions::default()))
        .unwrap()
}

/// Waves on a grid of `cells` x `cells` squares that starts at `x`.
fn grid(cells: usize, x: f64) -> (Vec<Point>, Vec<[usize; 3]>) {
    let ticks = 0..=cells;
    let at = |i: usize, j: usize| {
        let x = x + i as f64;
        [x, j as f64, 0.3 * (x * 0.7).sin()]
    };
    let points = ticks
        .clone()
        .flat_map(|i| ticks.clone().map(move |j| at(i, j)));
    let index = |i: usize, j: usize| i * (cells + 1) + j;
    let squares = (0..cells * cells).map(|square| (square / cells, square % cells));
    let corners = squares.flat_map(|(i, j)| {
        let [a, b] = [index(i, j), index(i + 1, j)];
        let [c, d] = [index(i + 1, j + 1), index(i, j + 1)];
        [[a, b, c], [a, c, d]]
    });
    (points.collect(), corners.collect())
}

fn joined(parts: [(Vec<Point>, Vec<[usize; 3]>); 2]) -> BrepBodyModel {
    let [(mut points, mut corners), (more, others)] = parts;
    let start = points.len();
    points.extend(more);
    corners.extend(
        others
            .iter()
            .map(|facet| facet.map(|corner| corner + start)),
    );
    body_of(points, corners)
}

type Outline = (Orientation, Vec<[i64; 3]>);

/// The start of each side of each face, in the order of the explorer; the names come from it.
fn outlines(shape: &Shape) -> Vec<Outline> {
    let faces = Explorer::new(shape, ShapeEnum::Face, ShapeEnum::Shape).unwrap();
    let start = |side: Shape| {
        let vertex = topexp::first_vertex(&topods::edge(&side).unwrap(), true);
        let at = BRepTool::pnt(&vertex).unwrap();
        [at.x(), at.y(), at.z()].map(|part| (part * 1e7).round() as i64)
    };
    let outline = |face: Shape| {
        let sides = Explorer::new(&face, ShapeEnum::Edge, ShapeEnum::Shape).unwrap();
        (face.orientation(), sides.map(start).collect())
    };
    faces.map(outline).collect()
}

fn count(shape: &Shape, kind: ShapeEnum) -> usize {
    let mut found = martensite_tkbrep::toptools::IndexedMapOfShape::default();
    topexp::map_shapes_of_type(shape, kind, &mut found).unwrap();
    found.extent()
}

/// The sheet is valid, and it has the same topology and the same order as in the general way.
fn assert_same_as_sewn(body: &BrepBodyModel) {
    let (direct, order) = try_build_facet_sheet(body).unwrap().expect("a sheet");
    let sewn = build_model_definition_shape(body).unwrap();
    assert_eq!(order, sewn.face_order);
    let sewn = sewn.shape;
    certify_shape(&direct, "facet sheet").unwrap();
    for kind in [
        ShapeEnum::Shell,
        ShapeEnum::Face,
        ShapeEnum::Edge,
        ShapeEnum::Vertex,
    ] {
        assert_eq!(count(&direct, kind), count(&sewn, kind), "{kind:?}");
    }
    assert!(
        outlines(&direct) == outlines(&sewn),
        "the faces have a different order"
    );
    let shells = |shape| Explorer::new(shape, ShapeEnum::Shell, ShapeEnum::Shape).unwrap();
    let closed = |shape| {
        shells(shape)
            .map(|shell| shell.closed().unwrap())
            .collect::<Vec<_>>()
    };
    assert_eq!(closed(&direct), closed(&sewn));
}

fn facets_of(shape: &Shape) -> oblikovati_api::wire::FacetSetResult {
    crate::kernel::body_queries::tessellate_shape(shape, 0.01, false, true, "copy", "mesh").unwrap()
}

/// The three corners of each facet with their normals and places on the plane, in steps of 1e-7 cm.
fn facet_values(shape: &Shape) -> Vec<Vec<Vec<i64>>> {
    let facets = facets_of(shape);
    let values = [
        (3, facets.vertex_coordinates),
        (3, facets.normal_vectors),
        (2, facets.texture_coordinates),
    ];
    let part = |value: &f64| (value * 1e7).round() as i64;
    let at = |index: &i64| {
        let index = usize::try_from(*index).unwrap();
        let read = |(size, list): &(usize, Option<Vec<f64>>)| {
            let list = list.as_deref().unwrap();
            let own = &list[index * size..(index + 1) * size];
            own.iter().map(part).collect::<Vec<i64>>()
        };
        values.iter().flat_map(read).collect::<Vec<i64>>()
    };
    let corners: Vec<Vec<i64>> = facets
        .vertex_indices
        .unwrap_or_default()
        .iter()
        .map(at)
        .collect();
    let sorted = |facet: &[Vec<i64>]| {
        let mut facet = facet.to_vec();
        facet.sort();
        facet
    };
    corners.chunks(3).map(sorted).collect()
}

/// The facets come from the triangles of the sheet, and they are the ones of a new mesh.
#[test]
fn the_facets_of_a_sheet_are_the_same_as_the_ones_of_a_new_mesh() {
    let (points, corners) = grid(4, 0.0);
    let body = body_of(points, corners);
    let (direct, _) = try_build_facet_sheet(&body).unwrap().expect("a sheet");
    let sewn = build_model_definition_shape(&body).unwrap().shape;
    assert_eq!(facets_of(&direct).facet_count, 32);
    assert!(
        facet_values(&direct) == facet_values(&sewn),
        "different facets"
    );
}

#[test]
fn an_open_sheet_is_the_same_as_the_sewn_one() {
    let (points, corners) = grid(6, 0.0);
    assert_same_as_sewn(&body_of(points, corners));
}

#[test]
fn a_closed_sheet_is_the_same_as_the_sewn_one() {
    let points = vec![[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let corners = vec![[0, 2, 1], [0, 1, 3], [1, 2, 3], [2, 0, 3]];
    assert_same_as_sewn(&body_of(points, corners));
}

/// Triangles in a mixed order start many groups that join later.
#[test]
fn a_mixed_order_of_triangles_gives_the_same_order_as_the_sewing() {
    let (points, corners) = grid(8, 0.0);
    let count = corners.len();
    let mixed = (0..count).map(|index| corners[index * 37 % count]);
    assert_same_as_sewn(&body_of(points, mixed.collect()));
}

#[test]
fn one_triangle_beside_a_sheet_stays_a_face_without_a_shell() {
    let alone = vec![[0.0, 0.0, 9.0], [1.0, 0.0, 9.0], [0.0, 1.0, 9.0]];
    assert_same_as_sewn(&joined([grid(2, 0.0), (alone, vec![[0, 1, 2]])]));
}

#[test]
fn two_separate_sheets_are_the_same_as_the_sewn_ones() {
    assert_same_as_sewn(&joined([grid(3, 0.0), grid(2, 10.0)]));
}

#[test]
fn borders_that_the_sewing_joins_go_the_general_way() {
    // The second grid starts 5e-6 cm after the first one: the mesh keeps both, the sewing does not.
    let near = joined([grid(2, 0.0), grid(2, 2.000_005)]);
    assert!(try_build_facet_sheet(&near).unwrap().is_none());
}

#[test]
fn triangles_that_turn_to_different_sides_go_the_general_way() {
    let points = vec![[0.0; 3], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]];
    let turned = body_of(points, vec![[0, 1, 2], [0, 3, 2]]);
    assert!(try_build_facet_sheet(&turned).unwrap().is_none());
}

#[test]
fn three_triangles_at_one_side_go_the_general_way() {
    let points = vec![
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, -1.0, 0.0],
        [0.0, 0.0, 1.0],
    ];
    let fan = body_of(points, vec![[0, 1, 2], [1, 0, 3], [0, 1, 4]]);
    assert!(try_build_facet_sheet(&fan).unwrap().is_none());
}

#[test]
fn a_flat_triangle_and_a_solid_go_the_general_way() {
    let points = vec![
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.5, 5e-6, 0.0],
        [0.5, -1.0, 0.0],
    ];
    let mut thin = body_of(points, vec![[0, 1, 2], [1, 0, 3]]);
    assert!(try_build_facet_sheet(&thin).unwrap().is_none());
    let (points, corners) = grid(1, 0.0);
    thin = body_of(points, corners);
    thin.solid = true;
    assert!(try_build_facet_sheet(&thin).unwrap().is_none());
}
