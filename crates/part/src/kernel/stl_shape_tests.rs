// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use martensite_tkbrep::toptools::IndexedMapOfShape;
use martensite_tkmath::poly::mesh_purpose;

/// Two triangles that share the side from (side, 0, 0) to (0, side, 0).
fn square_mesh(side: f64) -> Handle<Triangulation> {
    let mesh = Triangulation::with_sizes(4, 2, false, false).unwrap();
    let corners = [[0., 0.], [side, 0.], [0., side], [side, side]];
    for (index, [x, y]) in (1..).zip(corners) {
        mesh.set_node(index, Point3::new(x, y, 3.0)).unwrap();
    }
    mesh.set_triangle(1, Triangle::new(1, 2, 3)).unwrap();
    mesh.set_triangle(2, Triangle::new(2, 4, 3)).unwrap();
    Handle::new(mesh)
}

fn count(shape: &Shape, kind: ShapeEnum) -> usize {
    let mut found = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(shape, kind, &mut found).unwrap();
    found.extent()
}

fn first_face(shape: &Shape) -> Shape {
    let faces = Explorer::new(shape, ShapeEnum::Face, ShapeEnum::Shape).unwrap();
    faces.current().clone()
}

fn coordinates(point: Point3) -> [f64; 3] {
    [point.x(), point.y(), point.z()]
}

#[test]
fn a_scaled_mesh_gives_the_same_facets_as_a_scaled_shape() {
    let mesh = square_mesh(20.0);
    let direct = scaled_mesh_shape(&mesh, 0.1).unwrap();
    let copied = scale_exchange_shape(&facet_shape(&mesh).unwrap(), 0.1).unwrap();
    for kind in [ShapeEnum::Face, ShapeEnum::Edge, ShapeEnum::Vertex] {
        assert_eq!(count(&direct, kind), count(&copied, kind), "{kind:?}");
    }
    let corners = |shape| facet_corners(&first_face(shape)).unwrap().map(coordinates);
    assert_eq!(corners(&direct), corners(&copied));
    // The source mesh keeps the file unit.
    assert_eq!(mesh.get().unwrap().node(2).unwrap().x(), 20.0);
}

#[test]
fn a_side_below_the_kernel_confusion_length_still_imports() {
    let short = CONFUSION_TOL * 5.0;
    let shape = scaled_mesh_shape(&square_mesh(short), 0.1).unwrap();
    assert_eq!(count(&shape, ShapeEnum::Face), 2);
}

#[test]
fn each_facet_carries_its_own_triangle_as_an_exact_mesh() {
    let shape = scaled_mesh_shape(&square_mesh(20.0), 0.1).unwrap();
    attach_facet_meshes(&shape).unwrap();
    let face = first_face(&shape);
    let typed = topods::face(&face).unwrap();
    let (mesh, _) = BRepTool::triangulation(&typed, mesh_purpose::NONE).unwrap();
    let mesh = mesh.get().unwrap();
    assert_eq!((mesh.nb_nodes(), mesh.nb_triangles()), (3, 1));
    assert_eq!(mesh.deflection(), 0.0);
    let nodes = [1, 2, 3].map(|index| coordinates(mesh.node(index).unwrap()));
    assert_eq!(
        nodes,
        [[0., 0., 3.], [2., 0., 3.], [0., 2., 3.]].map(|p| [p[0], p[1], p[2] * 0.1])
    );
}

#[test]
fn a_shape_without_three_sides_is_refused() {
    let error = facet_corners(&scaled_mesh_shape(&square_mesh(20.0), 0.1).unwrap()).unwrap_err();
    assert!(error.contains("6 sides: expected 3"), "{error}");
}
