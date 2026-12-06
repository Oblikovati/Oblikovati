// SPDX-License-Identifier: GPL-2.0-only
use super::*;
#[test]
fn a_face_outline_is_the_facet_sides_only_one_facet_uses() {
    let [a, b, c, d] = [[0., 0., 0.], [1., 0., 0.], [1., 1., 0.], [0., 1., 0.]];
    let face = PrismFaceMesh {
        role: PrismFaceRole::Start,
        triangles: vec![[a, b, c], [a, c, d]],
        normals: Vec::new(),
    };
    let outline = face.boundary_segments();
    assert_eq!(outline.len(), 4, "{outline:?}");
    let is_diagonal =
        |[from, to]: &[[f64; 3]; 2]| (*from, *to) == (a, c) || (*from, *to) == (c, a);
    assert!(!outline.iter().any(is_diagonal), "{outline:?}");
}

#[test]
fn display_options_preserve_small_parts_and_scale_large_models() {
    use martensite_tkprim::brep_prim_api::BRepPrimAPIMakeBox;
    use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;
    let opts = PrismMeshOptions {
        chord_error: 0.002,
        angular_error: 0.1,
    };
    let small = BRepPrimAPIMakeBox::from_sizes(1.0, 1.0, 1.0)
        .unwrap()
        .shape()
        .unwrap()
        .clone();
    let small_eff = effective_mesh_options(&small, opts);
    assert_eq!(small_eff.chord_error, 0.002);
    assert_eq!(small_eff.angular_error, 0.1);
    assert!(!has_compatible_triangulation(&small, small_eff.chord_error));
    mesh_shape(&small, opts).unwrap();
    assert!(has_compatible_triangulation(&small, small_eff.chord_error));

    let large = BRepPrimAPIMakeBox::from_sizes(4400.0, 1900.0, 1200.0)
        .unwrap()
        .shape()
        .unwrap()
        .clone();
    let large_eff = effective_mesh_options(&large, opts);
    assert!(large_eff.chord_error > 2.0, "{large_eff:?}");
    assert_eq!(large_eff.angular_error, DISPLAY_LARGE_MODEL_ANGULAR_ERROR);
}
