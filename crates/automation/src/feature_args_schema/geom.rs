// SPDX-License-Identifier: GPL-2.0-only
//! Structured JSON schema helpers for geometric feature selectors (#4219).
use serde_json::{Value, json};

pub(super) fn face_selector_schema() -> Value {
    let vec3 = json!({
        "type": "array",
        "items": { "type": "number" },
        "minItems": 3,
        "maxItems": 3
    });
    json!({
        "type": "object",
        "description": "Face selector (planar, cylindrical, conical, or other analytic face) in document length units: point (or centroid) [x, y, z] and normal [nx, ny, nz].",
        "additionalProperties": false,
        "properties": {
            "point": vec3,
            "centroid": vec3,
            "normal": vec3,
        },
        "required": ["normal"],
    })
}
