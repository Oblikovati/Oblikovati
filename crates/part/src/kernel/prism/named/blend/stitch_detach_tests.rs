// SPDX-License-Identifier: GPL-2.0-only
use super::{super::thicken_offset_chain::collect_shapes, *};
use martensite_tkbrep::topods::Shape;
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkprim::brep_prim_api::{
    BRepPrimAPIMakeCylinder, BRepPrimAPIMakeOneAxis, BRepPrimAPIMakeTorus,
};

const PERIODIC: StitchOptions = StitchOptions {
    use_document_tolerance: false,
    detach_periodic: true,
    detach_single_curve_edges: false,
    keep_originals: false,
};
const EDGES: StitchOptions = StitchOptions {
    detach_periodic: false,
    detach_single_curve_edges: true,
    ..PERIODIC
};

fn tube() -> Shape {
    let mut maker = BRepPrimAPIMakeCylinder::new(2.0, 5.0);
    maker.face().unwrap().into_shape()
}

fn torus() -> Shape {
    let mut maker = BRepPrimAPIMakeTorus::new(5.0, 1.0).unwrap();
    maker.face().unwrap().into_shape()
}

/// The number of faces and of edges.
fn counts(shape: Shape, options: StitchOptions) -> [usize; 2] {
    let shape = detached(vec![shape], options).unwrap().remove(0);
    [ShapeEnum::Face, ShapeEnum::Edge].map(|kind| collect_shapes(&shape, kind).unwrap().len())
}

#[test]
fn a_closed_surface_is_divided_one_time_for_each_closed_direction() {
    assert_eq!(counts(tube(), StitchOptions::default()), [1, 3]);
    assert_eq!(counts(tube(), PERIODIC), [2, 6]);
    assert_eq!(counts(torus(), PERIODIC), [4, 8]);
}

#[test]
fn a_closed_edge_is_divided_and_the_surface_stays() {
    assert_eq!(counts(tube(), EDGES), [1, 5]);
}

#[test]
fn a_surface_without_a_closed_direction_does_not_change() {
    let half = detached(vec![tube()], PERIODIC).unwrap().remove(0);
    let half = collect_shapes(&half, ShapeEnum::Face).unwrap().remove(0);
    let both = StitchOptions {
        detach_single_curve_edges: true,
        ..PERIODIC
    };
    assert_eq!(counts(half, both), [1, 4]);
}
