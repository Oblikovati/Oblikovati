// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use martensite_tkprim::brep_prim_api::BRepPrimAPIMakeBox;
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;

#[test]
fn box_connected_face_chain_reaches_all_six_faces() {
    let mut maker = BRepPrimAPIMakeBox::from_sizes(2.0, 2.0, 2.0).unwrap();
    let shape = maker.shape().unwrap().clone();
    let mut map = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(&shape, ShapeEnum::Face, &mut map).unwrap();
    let all_faces: Vec<(Vec<u8>, Shape)> = (1..=map.extent())
        .map(|i| (vec![i as u8], map.find_key(i).unwrap().clone()))
        .collect();
    assert_eq!(all_faces.len(), 6);
    let chain = connected_face_chain_shapes(&all_faces, &all_faces[0].0).unwrap();
    assert_eq!(chain.len(), 6);
    assert_eq!(chain[0], all_faces[0].0);
}
