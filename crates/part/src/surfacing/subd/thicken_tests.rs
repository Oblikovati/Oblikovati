// SPDX-License-Identifier: GPL-2.0-only
//! The two layers of a thick cage and its border (#4405).
use super::{super::cage_checks_tests::*, *};
use ThickenBorder::{NoEdge, Sharp, Soft};

fn sheet() -> SubdCage {
    SubdCage::plane_grid(2, 2, 4.0, 4.0).unwrap()
}

#[test]
fn a_sheet_becomes_a_closed_plate_on_the_side_of_the_sign() {
    for (thickness, low, high) in [(0.3, 0.0, 0.3), (-0.2, -0.2, 0.0)] {
        let plate = sheet().thickened(thickness, None, Soft).unwrap();
        assert_closed(&plate);
        assert!((volume(&plate) - 16.0 * thickness.abs()).abs() < 1e-9);
        let is_on = |z: f64| (z - low).abs() < 1e-12 || (z - high).abs() < 1e-12;
        assert!(plate.vertices.iter().all(|at| is_on(at[2])));
        assert!(plate.edge_creases.is_empty());
    }
}

#[test]
fn a_sharp_border_has_creases_and_no_edge_has_no_sides() {
    let plate = sheet().thickened(0.3, None, Sharp).unwrap();
    assert_eq!(plate.edge_creases.len(), 2 * 8 + 4);
    assert_eq!(plate.faces.len(), 2 * 4 + 8);
    let layers = sheet().thickened(0.3, None, NoEdge).unwrap();
    assert_eq!(layers.faces.len(), 2 * 4);
    assert!(layers.edge_creases.is_empty());
}

#[test]
fn both_layers_keep_the_creases_of_the_source() {
    let mut source = sheet();
    source.edge_creases.insert((1, 4), 0.5);
    let plate = source.thickened(0.3, None, Soft).unwrap();
    assert_eq!(
        plate.edge_creases.keys().collect::<Vec<_>>(),
        [&(1, 4), &(10, 13)]
    );
}

#[test]
fn an_axis_moves_all_vertices_together() {
    let tilted = sheet()
        .thickened(1.0, Some([0.0, 3.0, 4.0]), Sharp)
        .unwrap();
    assert_closed(&tilted);
    assert!((volume(&tilted) - 16.0 * 0.8).abs() < 1e-9);
    let down = sheet()
        .thickened(1.0, Some([0.0, 0.0, -1.0]), Sharp)
        .unwrap();
    assert!(volume(&down) > 0.0, "the faces look out");
    let in_plane = sheet()
        .thickened(0.5, Some([1.0, 0.0, 0.0]), Sharp)
        .unwrap();
    assert!(
        (volume(&in_plane) - 8.0).abs() < 1e-9,
        "a flat sheet has no zero thickness"
    );
}

#[test]
fn a_thickness_or_an_axis_without_length_is_refused() {
    assert!(sheet().thickened(0.0, None, Sharp).is_err());
    assert!(sheet().thickened(f64::NAN, None, Sharp).is_err());
    assert!(sheet().thickened(1.0, Some([0.0; 3]), Sharp).is_err());
}
