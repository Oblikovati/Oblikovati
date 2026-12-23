// SPDX-License-Identifier: GPL-2.0-only
//! Evaluated parts for the relationship tests, and the keys of their faces and edges.
use crate::integration_policy;
use oblikovati_foundation::DocumentId;
use oblikovati_part::{
    EvaluatedPart, PartDocument, PartEvaluationService, PartFeatureDefinition, ReferenceShape,
};
use oblikovati_sketch::{Sketch2D, SketchPlane};
use serde_json::{Value, json};
use std::sync::Arc;

#[allow(clippy::arc_with_non_send_sync)]
fn extruded(sketch: Value, height: f64) -> Arc<EvaluatedPart> {
    let mut part = PartDocument::new(DocumentId::new(900).unwrap(), "Extruded");
    let recipe = serde_json::from_value(sketch).unwrap();
    let sketch = Sketch2D::from_recipe(&recipe).unwrap();
    let sketch = part.add_sketch("Base", SketchPlane::xy(), sketch).unwrap();
    let profiles = part.discover_sketch_profiles(sketch, integration_policy());
    let profile = profiles.unwrap()[0].selection();
    let feature = PartFeatureDefinition::extrude_new_body(sketch, profile, height, 0.0);
    part.append_feature("Body", feature.unwrap()).unwrap();
    Arc::new(PartEvaluationService::new().evaluate(&mut part).unwrap())
}

/// A block from the origin to the corner `size`.
pub fn block([x, y, z]: [f64; 3]) -> Arc<EvaluatedPart> {
    let sketch = json!({
        "version": 5,
        "points": [
            {"id": 1, "position": [0.0, 0.0]}, {"id": 2, "position": [x, 0.0]},
            {"id": 3, "position": [x, y]}, {"id": 4, "position": [0.0, y]},
        ],
        "lines": [
            {"id": 5, "endpoints": [1, 2]}, {"id": 6, "endpoints": [2, 3]},
            {"id": 7, "endpoints": [3, 4]}, {"id": 8, "endpoints": [4, 1]},
        ],
        "circles": [], "arcs": [], "constraints": [],
        "entity_order": [1, 2, 3, 4, 5, 6, 7, 8],
        "construction_curves": [], "centerlines": [], "dimension_placements": [],
    });
    extruded(sketch, z)
}

/// A cylinder on the Z axis from the origin plane up.
pub fn cylinder(radius: f64, height: f64) -> Arc<EvaluatedPart> {
    let sketch = json!({
        "version": 5,
        "points": [{"id": 1, "position": [0.0, 0.0]}],
        "lines": [], "circles": [{"id": 2, "center": 1, "radius": radius}],
        "arcs": [], "constraints": [], "entity_order": [1, 2],
        "construction_curves": [], "centerlines": [], "dimension_placements": [],
    });
    extruded(sketch, height)
}

/// The key of the one face, edge, or vertex whose geometry agrees with `wanted`.
pub fn key(part: &EvaluatedPart, wanted: impl Fn(&ReferenceShape) -> bool) -> String {
    let feature = part.health()[0].feature;
    let mut keys = part.face_reference_keys(feature).unwrap();
    keys.extend(part.subentity_reference_keys(feature).unwrap());
    let hex = |key: &Vec<u8>| key.iter().map(|byte| format!("{byte:02x}")).collect();
    let mut found = keys.iter().map(hex).filter(|key: &String| {
        let shape = part.reference_shape(key);
        shape.is_ok_and(|shape| wanted(&shape))
    });
    let first = found.next().expect("one entity with this geometry");
    assert_eq!(found.next(), None, "the geometry names one entity");
    first
}

/// The key of the flat face that looks along `direction`.
pub fn face(part: &EvaluatedPart, direction: [f64; 3]) -> String {
    key(part, |shape| match shape {
        ReferenceShape::Plane { normal, .. } => near(*normal, direction),
        _ => false,
    })
}

/// The key of the circular edge that looks along `direction`.
pub fn rim(part: &EvaluatedPart, direction: [f64; 3]) -> String {
    key(part, |shape| match shape {
        ReferenceShape::Circle { normal, .. } => near(*normal, direction),
        _ => false,
    })
}

/// The key of the cylindrical face.
pub fn side(part: &EvaluatedPart) -> String {
    key(part, |shape| {
        matches!(shape, ReferenceShape::Cylinder { .. })
    })
}

fn near(a: [f64; 3], b: [f64; 3]) -> bool {
    (0..3).all(|i| (a[i] - b[i]).abs() < 1e-9)
}
