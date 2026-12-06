// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use martensite_tkprim::brep_prim_api::BRepPrimAPIMakeBox;
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;

#[test]
fn tolerance_gate_rejects_a_cap_below_the_measured_geometry() {
    let shape = BRepPrimAPIMakeBox::from_sizes(1., 1., 1.)
        .unwrap()
        .shape()
        .unwrap()
        .clone();
    let bounds = PrismResolution {
        version: 1,
        weld: 1e-12,
        sew: 1e-11,
        angular: 1e-9,
        display_chordal: 1e-3,
        display_angular: 0.1,
        maximum_tolerance: 1e-10,
    };
    let error = check(&shape, &shape, Some(bounds), "hole").unwrap_err();
    assert!(
        error.contains("tolerance"),
        "expected a measured tolerance failure: {error}"
    );
    assert!(check(&shape, &shape, None, "hole").is_err());
}

#[test]
fn tolerance_gate_refuses_widening_a_single_result_vertex() {
    let source = BRepPrimAPIMakeBox::from_sizes(1., 1., 1.)
        .unwrap()
        .shape()
        .unwrap()
        .clone();
    let mut copy = crate::kernel::checked_shape::copy_shape(&source, "tolerance test").unwrap();
    let result = copy.shape().unwrap().clone();
    let vertex = topods::vertex(&entities(&result, ShapeEnum::Vertex).unwrap()[0]).unwrap();
    martensite_tkbrep::brep::BRepBuilder::default()
        .update_vertex_tolerance(&vertex, 5e-7)
        .unwrap();
    let bounds = PrismResolution {
        version: 1,
        weld: 1e-6,
        sew: 1e-7,
        angular: 1e-9,
        display_chordal: 1e-3,
        display_angular: 0.1,
        maximum_tolerance: 1e-5,
    };
    let error = check(&source, &result, Some(bounds), "hole").unwrap_err();
    assert!(
        error.contains("vertex tolerance"),
        "expected a vertex widening failure: {error}"
    );
}
