// SPDX-License-Identifier: GPL-2.0-only
//! Wire dispatch for `sketch.*` and `sketch3d.*` methods over `DocumentSketches`.

use crate::{
    model2d::{SketchConstraintKind, SketchEntity2D, SketchPlane, SketchPoint2},
    model3d::{DocumentSketches, SketchEntity3D},
};
use oblikovati_foundation::{DomainError, SketchEntityId, SketchId, Vec3};
use serde_json::{Value, json};

/// Dispatch `sketch.*` and `sketch3d.*` wire calls against `DocumentSketches`.
pub fn handle_sketch_wire(
    sketches: &mut DocumentSketches,
    method: &str,
    params: &Value,
) -> Result<Value, DomainError> {
    match method {
        "sketch.create" => {
            let plane = match params.get("plane").and_then(Value::as_str).unwrap_or("XY") {
                "XZ" => SketchPlane::xz(),
                "YZ" => SketchPlane::yz(),
                _ => SketchPlane::xy(),
            };
            let name = params
                .get("name")
                .and_then(Value::as_str)
                .map(str::to_owned);
            let id = sketches.create_2d(name, plane)?;
            Ok(json!({ "sketchId": id.raw() }))
        }
        "sketch.list" => Ok(json!({
            "sketches": sketches.list_2d().map(|s| json!({
                "id": s.id().raw(),
                "name": s.name(),
                "plane": s.plane().name,
                "entities": s.entities().len(),
            })).collect::<Vec<_>>()
        })),
        "sketch.addEntity" => add_2d_entity(sketches, params),
        "sketch.split" => {
            let sk_id = SketchId::try_new(req_u64(params, "sketchId")?)?;
            let ent_id = SketchEntityId::try_new(req_u64(params, "entityId")?)?;
            let t = params.get("t").and_then(Value::as_f64).unwrap_or(0.5);
            let sk = sketches
                .get_2d_mut(sk_id)
                .ok_or_else(|| DomainError::NotFound {
                    kind: "Sketch2D",
                    key: sk_id.to_string(),
                })?;
            let (a, b) = sk.split_entity(ent_id, t)?;
            Ok(json!({ "entities": [a.raw(), b.raw()] }))
        }
        "sketch.solve" => {
            let sk_id = SketchId::try_new(req_u64(params, "sketchId")?)?;
            let sk = sketches
                .get_2d_mut(sk_id)
                .ok_or_else(|| DomainError::NotFound {
                    kind: "Sketch2D",
                    key: sk_id.to_string(),
                })?;
            let report = sk.solve();
            Ok(json!({
                "dof": report.degrees_of_freedom,
                "converged": report.converged,
                "profiles": report.profiles.len(),
            }))
        }
        "sketch.addConstraint" => {
            let sk_id = SketchId::try_new(req_u64(params, "sketchId")?)?;
            let ent_id = SketchEntityId::try_new(req_u64(params, "entityId")?)?;
            let sk = sketches
                .get_2d_mut(sk_id)
                .ok_or_else(|| DomainError::NotFound {
                    kind: "Sketch2D",
                    key: sk_id.to_string(),
                })?;
            let cid = sk.add_constraint(SketchConstraintKind::Fix, vec![ent_id], None, None)?;
            Ok(json!({ "constraintId": cid.raw() }))
        }
        "sketch3d.create" => {
            let name = params
                .get("name")
                .and_then(Value::as_str)
                .map(str::to_owned);
            let id = sketches.create_3d(name)?;
            Ok(json!({ "sketchId": id.raw() }))
        }
        "sketch3d.list" => Ok(json!({
            "sketches": sketches.list_3d().map(|s| json!({
                "id": s.id().raw(),
                "name": s.name(),
                "entities": s.entities().len(),
            })).collect::<Vec<_>>()
        })),
        "sketch3d.addEntity" => {
            let sk_id = SketchId::try_new(req_u64(params, "sketchId")?)?;
            let sk = sketches
                .get_3d_mut(sk_id)
                .ok_or_else(|| DomainError::NotFound {
                    kind: "Sketch3D",
                    key: sk_id.to_string(),
                })?;
            let id = sk.add_entity(SketchEntity3D::Line3D {
                start: Vec3::ZERO,
                end: Vec3::new(1.0, 0.0, 0.0),
            })?;
            Ok(json!({ "entityId": id.raw() }))
        }
        _ => Err(DomainError::NotFound {
            kind: "SketchWireMethod",
            key: method.to_owned(),
        }),
    }
}

fn add_2d_entity(sketches: &mut DocumentSketches, params: &Value) -> Result<Value, DomainError> {
    let sk_id = SketchId::try_new(req_u64(params, "sketchId")?)?;
    let sk = sketches
        .get_2d_mut(sk_id)
        .ok_or_else(|| DomainError::NotFound {
            kind: "Sketch2D",
            key: sk_id.to_string(),
        })?;
    let kind = params.get("kind").and_then(Value::as_str).unwrap_or("line");
    match kind {
        "circle" => {
            let r = params.get("radius").and_then(Value::as_f64).unwrap_or(1.0);
            let id = sk.add_entity(SketchEntity2D::Circle {
                center: SketchPoint2::new(0.0, 0.0),
                radius: r,
                construction: false,
            })?;
            Ok(json!({ "entityId": id.raw() }))
        }
        "rectangle" => {
            let w = params.get("width").and_then(Value::as_f64).unwrap_or(4.0);
            let h = params.get("height").and_then(Value::as_f64).unwrap_or(3.0);
            let ids = sk.add_rectangle(SketchPoint2::new(0.0, 0.0), SketchPoint2::new(w, h))?;
            Ok(json!({ "entities": ids.iter().map(|i| i.raw()).collect::<Vec<_>>() }))
        }
        _ => {
            let id = sk.add_entity(SketchEntity2D::Line {
                start: SketchPoint2::new(0.0, 0.0),
                end: SketchPoint2::new(2.0, 0.0),
                construction: false,
            })?;
            Ok(json!({ "entityId": id.raw() }))
        }
    }
}

fn req_u64(params: &Value, field: &'static str) -> Result<u64, DomainError> {
    params.get(field).and_then(Value::as_u64).ok_or_else(|| {
        DomainError::invalid_id(field, params.to_string(), "a positive u64 JSON field")
    })
}
