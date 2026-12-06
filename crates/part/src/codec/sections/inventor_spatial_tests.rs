// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn missing_sketch_reference_is_refused() {
    let node = DecodedNode {
        type_id: corliss::TypeId(POINT_3D),
        status: DecodeStatus::Full,
        fields: Vec::new(),
        error: None,
    };
    let error = spatial_owner(&node, 24).unwrap_err();
    assert!(error.contains("node 24"), "{error}");
    assert!(error.contains("expected a node reference"), "{error}");
}

#[test]
fn partial_spatial_geometry_is_refused() {
    let node = DecodedNode {
        type_id: corliss::TypeId(POINT_3D),
        status: DecodeStatus::Partial,
        fields: Vec::new(),
        error: Some("truncated".into()),
    };
    let error = require_complete_node(&node, 24).unwrap_err();
    assert!(error.contains("node 24"), "{error}");
    assert!(error.contains("Partial"), "{error}");
}

#[test]
fn malformed_point_does_not_produce_geometry() {
    let node = DecodedNode {
        type_id: corliss::TypeId(POINT_3D),
        status: DecodeStatus::Full,
        fields: Vec::new(),
        error: None,
    };
    let mut sketch = InventorSpatialSketch {
        node: 12,
        name: None,
        points: Vec::new(),
        lines: Vec::new(),
    };
    let error = append_geometry(&mut sketch, &node, 24).unwrap_err();
    assert!(error.contains("point 24"), "{error}");
    assert!(sketch.points.is_empty());
}

#[test]
fn missing_line_endpoint_is_refused() {
    let error = endpoint_reference(&[], 21).unwrap_err();
    assert!(error.contains("line 21"), "{error}");
    assert!(
        error.contains("expected one non-null point reference"),
        "{error}"
    );
}

#[test]
fn line_endpoints_must_exist_in_the_same_sketch() {
    let sketch = InventorSpatialSketch {
        node: 12,
        name: Some("Sketch".into()),
        points: vec![InventorSpatialPoint {
            node: 20,
            position_cm: [0.; 3],
        }],
        lines: vec![InventorSpatialLine {
            node: 21,
            endpoints: [20, 99],
        }],
    };
    let error = validate_endpoints(&sketch).unwrap_err();
    assert!(error.contains("endpoint 99"), "{error}");
    assert!(error.contains("sketch 12"), "{error}");
}
