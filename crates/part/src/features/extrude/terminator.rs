// SPDX-License-Identifier: GPL-2.0-only
//! A body that ends an extrusion must be in the direction of the extrusion (#4432).
//!
//! The kernel refuses such an extrusion also, but the panel must tell it before OK.
use crate::{
    features::{panel_input::PanelInput, wire_helpers::dto::decode_wire_ref},
    kernel::NamedSolid,
    tolerances::PLANARITY_SEW_TOL,
    vec3::dot,
};
use oblikovati_foundation::DomainError;
use oblikovati_sketch::SketchPlane;
use serde_json::{Map, Value};

const FIELD: &str = "to_body";

/// Refuse the body in `args` when all of it is behind the sketch of the profile.
pub(super) fn require_ahead(
    input: &PanelInput<'_>,
    args: &Map<String, Value>,
) -> Result<(), DomainError> {
    let (Some(side), Some(body)) = (side(args), args.get("toBody").and_then(Value::as_str)) else {
        return Ok(());
    };
    let key = decode_wire_ref(body, FIELD)?;
    // A profile that is not in the part gets its own reason.
    let Some(plane) = plane(input, args) else {
        return Ok(());
    };
    match farthest(input, &key, plane, side) {
        Some(end) if end < -PLANARITY_SEW_TOL => {
            Err(input.refuse(FIELD, "a body in the direction of the extrusion"))
        }
        _ => Ok(()),
    }
}

/// 1 for the side of the sketch normal and -1 for the other side; nothing when the extrusion can
/// find its side, or when it uses both sides.
fn side(args: &Map<String, Value>) -> Option<f64> {
    let is_cut = args.get("operation").is_some_and(|it| it == "cut");
    match args.get("direction").and_then(Value::as_str) {
        Some("negative") => Some(-1.0),
        None if !is_cut => Some(1.0),
        _ => None,
    }
}

fn plane(input: &PanelInput<'_>, args: &Map<String, Value>) -> Option<SketchPlane> {
    let index = args.get("sketchIndex")?.as_i64()?;
    let sketch = input.doc.sketches().at_wire_index(index).ok()?;
    input.part.sketch_plane(input.doc, sketch.id()).ok()
}

/// The highest place of the body along the extrusion, measured from the sketch.
fn farthest(input: &PanelInput<'_>, key: &[u8], plane: SketchPlane, side: f64) -> Option<f64> {
    let (scope, guid) = (input.part.scope(), input.part.document_guid());
    let is_it = |body: &&NamedSolid| {
        let own = body.body_reference_key(scope, guid);
        own.is_ok_and(|own| own == key)
    };
    let body = input.part.evaluation().ordered_bodies().find(is_it)?;
    let bounds = body.bounding_box(scope, guid).ok()?;
    let axis = plane.normal().map(|part| part * side);
    let corner = std::array::from_fn(|i| bounds[if axis[i] < 0.0 { i } else { i + 3 }]);
    Some(dot(corner, axis) - dot(plane.recipe().origin, axis))
}
