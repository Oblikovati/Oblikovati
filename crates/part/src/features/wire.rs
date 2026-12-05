// SPDX-License-Identifier: GPL-2.0-only
//! Exhaustive Part wire dispatch (`features.*`, `workPlanes.*`, `workAxes.*`, `workPoints.*`, `body.*`).

use crate::{
    document::{PartDocument, PartEvaluationService},
    features::specs::parse_work_plane_kind,
    graph::{
        BooleanOp, ChamferRecipe, DeleteBodyRecipe, ExtrudeRecipe, FilletRecipe, HoleRecipe,
        LoftRecipe, MoveBodyRecipe, PartFeaturePayload, PatternRecipe, RevolveRecipe, ShellRecipe,
        SweepRecipe, WorkAxisRecipe, WorkPlaneRecipe, WorkPointRecipe,
    },
};
use oblikovati_foundation::{BodyKey, DomainError, FeatureId, SketchId, Vec3};
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// Wire methods handled directly by the `oblikovati-part` Bounded Context.
pub fn part_wire_methods() -> &'static [&'static str] {
    &[
        "features.add",
        "features.get",
        "features.edit",
        "features.delete",
        "features.setSuppressed",
        "features.list",
        "workPlanes.create",
        "workPlanes.redefine",
        "workAxes.create",
        "workPoints.create",
        "body.list",
        "body.delete",
        "part.evaluate",
    ]
}

/// Dispatch a Part wire method against `PartDocument` and `PartEvaluationService`.
pub fn dispatch_part_wire(
    doc: &mut PartDocument,
    evaluator: &mut PartEvaluationService,
    method: &str,
    params: &Value,
) -> Result<Value, DomainError> {
    match method {
        "features.add" => {
            let kind = str_or(params, "kind", "extrude");
            let name = params.get("name").and_then(Value::as_str).map(String::from);
            let id = doc.add_feature(name, payload_from_json(&kind, params)?, BTreeSet::new())?;
            Ok(json!({ "id": id.raw(), "kind": kind }))
        }
        "features.get" => {
            let id = parse_feature_id(params)?;
            let r = doc
                .features()
                .get(id)
                .ok_or_else(|| DomainError::NotFound {
                    kind: "Feature",
                    key: id.to_string(),
                })?;
            let payload = serde_json::to_value(&r.payload)
                .map_err(|e| DomainError::invariant("features.get", e.to_string()))?;
            Ok(json!({
                "id": r.id.raw(),
                "name": r.name,
                "suppressed": r.suppressed,
                "kind": format!("{:?}", r.kind()),
                "payload": payload,
            }))
        }
        "features.edit" => {
            let id = parse_feature_id(params)?;
            let cur = doc
                .features()
                .get(id)
                .ok_or_else(|| DomainError::NotFound {
                    kind: "Feature",
                    key: id.to_string(),
                })?
                .payload
                .clone();
            doc.features_mut()
                .edit_feature(id, apply_patch_to_payload(cur, params)?)?;
            Ok(json!({ "id": id.raw(), "updated": true }))
        }
        "features.delete" => {
            let id = parse_feature_id(params)?;
            doc.features_mut().delete_feature(id)?;
            Ok(json!({ "id": id.raw(), "deleted": true }))
        }
        "features.setSuppressed" => {
            let id = parse_feature_id(params)?;
            let suppressed = bool_or(params, "suppressed", true);
            doc.features_mut().set_suppressed(id, suppressed)?;
            Ok(json!({ "id": id.raw(), "suppressed": suppressed }))
        }
        "features.list" => {
            let items: Vec<Value> = doc
                .features()
                .ordered()
                .into_iter()
                .map(|r| {
                    json!({
                        "id": r.id.raw(),
                        "name": r.name,
                        "kind": format!("{:?}", r.kind()),
                        "suppressed": r.suppressed,
                    })
                })
                .collect();
            Ok(json!({ "features": items }))
        }
        "workPlanes.create" => {
            let kind = parse_work_plane_kind(&str_or(params, "kind", "offset"));
            let name = params.get("name").and_then(Value::as_str).map(String::from);
            let id = doc.add_feature(
                name,
                PartFeaturePayload::WorkPlane(WorkPlaneRecipe {
                    kind,
                    base_ref: str_or(params, "base_ref", "origin/plane/xy"),
                    offset_cm: f64_or(params, "offset_cm", 1.0),
                    angle_deg: f64_or(params, "angle_deg", 0.0),
                }),
                BTreeSet::new(),
            )?;
            Ok(json!({ "id": id.raw(), "kind": format!("{kind:?}") }))
        }
        "workPlanes.redefine" => {
            let id = parse_feature_id(params)?;
            let kind = parse_work_plane_kind(&str_or(params, "kind", "offset"));
            doc.features_mut().edit_feature(
                id,
                PartFeaturePayload::WorkPlane(WorkPlaneRecipe {
                    kind,
                    base_ref: str_or(params, "base_ref", "origin/plane/xy"),
                    offset_cm: f64_or(params, "offset_cm", 1.0),
                    angle_deg: f64_or(params, "angle_deg", 0.0),
                }),
            )?;
            Ok(json!({ "id": id.raw(), "redefined": true }))
        }
        "workAxes.create" => {
            let name = params.get("name").and_then(Value::as_str).map(String::from);
            let id = doc.add_feature(
                name,
                PartFeaturePayload::WorkAxis(WorkAxisRecipe {
                    start: vec3_or(params, "start", Vec3::ZERO),
                    end: vec3_or(params, "end", Vec3::new(0.0, 0.0, 5.0)),
                }),
                BTreeSet::new(),
            )?;
            Ok(json!({ "id": id.raw() }))
        }
        "workPoints.create" => {
            let name = params.get("name").and_then(Value::as_str).map(String::from);
            let id = doc.add_feature(
                name,
                PartFeaturePayload::WorkPoint(WorkPointRecipe {
                    position: vec3_or(params, "position", Vec3::ZERO),
                    reference: params
                        .get("reference")
                        .and_then(Value::as_str)
                        .map(String::from),
                }),
                BTreeSet::new(),
            )?;
            Ok(json!({ "id": id.raw() }))
        }
        "body.list" => {
            let eval = evaluator.evaluate(doc);
            let bodies: Vec<Value> = eval
                .bodies
                .values()
                .map(|b| {
                    json!({
                        "key": b.key.as_str(),
                        "name": b.name,
                        "volume_cm3": b.mass_properties.volume_cm3,
                        "face_count": b.mass_properties.face_count,
                        "edge_count": b.mass_properties.edge_count,
                    })
                })
                .collect();
            Ok(json!({ "bodies": bodies }))
        }
        "body.delete" => {
            let key = BodyKey::parse(str_or(params, "target_body", "body/f1"))?;
            let id = doc.add_feature(
                None,
                PartFeaturePayload::DeleteBody(DeleteBodyRecipe { target_body: key }),
                BTreeSet::new(),
            )?;
            Ok(json!({ "id": id.raw() }))
        }
        "part.evaluate" => {
            let eval = evaluator.evaluate(doc);
            Ok(json!({
                "generation": eval.generation,
                "healthy": eval.is_healthy(),
                "body_count": eval.bodies.len(),
                "total_volume_cm3": eval.total_volume_cm3(),
                "replayed": eval.features_replayed_this_pass,
            }))
        }
        _ => Err(DomainError::NotFound {
            kind: "WireMethod",
            key: method.to_owned(),
        }),
    }
}

fn payload_from_json(kind: &str, p: &Value) -> Result<PartFeaturePayload, DomainError> {
    let op = parse_bool_op(p);
    let target_body = p
        .get("target_body")
        .and_then(Value::as_str)
        .map(BodyKey::parse)
        .transpose()?;
    Ok(match kind.to_ascii_lowercase().as_str() {
        "extrude" | "kind_extrude" => PartFeaturePayload::Extrude(ExtrudeRecipe {
            sketch_id: p
                .get("sketch_id")
                .and_then(Value::as_u64)
                .and_then(|v| SketchId::try_new(v).ok()),
            profile_index: p.get("profile_index").and_then(Value::as_u64).unwrap_or(0) as usize,
            distance_cm: f64_or(p, "distance_cm", 2.0),
            taper_deg: f64_or(p, "taper_deg", 0.0),
            symmetric: bool_or(p, "symmetric", false),
            operation: op,
        }),
        "revolve" | "kind_revolve" => PartFeaturePayload::Revolve(RevolveRecipe {
            sketch_id: None,
            profile_index: 0,
            axis_ref: str_or(p, "axis_ref", "origin/axis/z"),
            angle_deg: f64_or(p, "angle_deg", 360.0),
            radius_cm: f64_or(p, "radius_cm", 1.5),
            height_cm: f64_or(p, "height_cm", 2.0),
            operation: op,
        }),
        "sweep" | "kind_sweep" => PartFeaturePayload::Sweep(SweepRecipe {
            profile_sketch_id: None,
            path_sketch_id: None,
            length_cm: f64_or(p, "length_cm", 3.0),
            section_radius_cm: f64_or(p, "section_radius_cm", 0.5),
            twist_deg: f64_or(p, "twist_deg", 0.0),
            taper_deg: f64_or(p, "taper_deg", 0.0),
            operation: op,
        }),
        "loft" | "kind_loft" => PartFeaturePayload::Loft(LoftRecipe {
            section_sketch_ids: vec![],
            centerline_sketch_id: None,
            width_cm: f64_or(p, "width_cm", 2.0),
            depth_cm: f64_or(p, "depth_cm", 2.0),
            height_cm: f64_or(p, "height_cm", 2.0),
            closed_solid: bool_or(p, "closed_solid", true),
            operation: op,
        }),
        "fillet" | "kind_fillet" => PartFeaturePayload::Fillet(FilletRecipe {
            target_body,
            edges: vec![],
            radius_cm: f64_or(p, "radius_cm", 0.2),
        }),
        "chamfer" | "kind_chamfer" => PartFeaturePayload::Chamfer(ChamferRecipe {
            target_body,
            edges: vec![],
            distance_cm: f64_or(p, "distance_cm", 0.15),
        }),
        "hole" | "kind_hole" => PartFeaturePayload::Hole(HoleRecipe {
            target_body,
            center: vec3_or(p, "center", Vec3::new(1.5, 1.5, 0.0)),
            diameter_cm: f64_or(p, "diameter_cm", 0.6),
            depth_cm: f64_or(p, "depth_cm", 2.0),
            through_all: bool_or(p, "through_all", true),
        }),
        "shell" | "kind_shell" => PartFeaturePayload::Shell(ShellRecipe {
            target_body,
            removed_faces: vec![],
            thickness_cm: f64_or(p, "thickness_cm", 0.2),
        }),
        "movebody" | "move_body" => PartFeaturePayload::MoveBody(MoveBodyRecipe {
            target_body,
            translation: vec3_or(p, "translation", Vec3::new(1.0, 0.0, 0.0)),
            rotation_deg: vec3_or(p, "rotation_deg", Vec3::ZERO),
        }),
        "deletebody" | "delete_body" => PartFeaturePayload::DeleteBody(DeleteBodyRecipe {
            target_body: target_body.unwrap_or(BodyKey::parse("body/f1")?),
        }),
        "rectangularpattern" | "rectangular_pattern" => {
            PartFeaturePayload::RectangularPattern(pattern_from_json(p))
        }
        "circularpattern" | "circular_pattern" => {
            PartFeaturePayload::CircularPattern(pattern_from_json(p))
        }
        "mirror" => PartFeaturePayload::Mirror(pattern_from_json(p)),
        "workplane" | "work_plane" => PartFeaturePayload::WorkPlane(WorkPlaneRecipe {
            kind: parse_work_plane_kind(&str_or(p, "plane_kind", "offset")),
            base_ref: str_or(p, "base_ref", "origin/plane/xy"),
            offset_cm: f64_or(p, "offset_cm", 1.0),
            angle_deg: f64_or(p, "angle_deg", 0.0),
        }),
        "workaxis" | "work_axis" => PartFeaturePayload::WorkAxis(WorkAxisRecipe {
            start: vec3_or(p, "start", Vec3::ZERO),
            end: vec3_or(p, "end", Vec3::new(0.0, 0.0, 5.0)),
        }),
        "workpoint" | "work_point" => PartFeaturePayload::WorkPoint(WorkPointRecipe {
            position: vec3_or(p, "position", Vec3::ZERO),
            reference: p.get("reference").and_then(Value::as_str).map(String::from),
        }),
        other => {
            return Err(DomainError::invariant(
                "features.add",
                format!("unknown feature kind `{other}`"),
            ));
        }
    })
}

fn apply_patch_to_payload(
    mut payload: PartFeaturePayload,
    p: &Value,
) -> Result<PartFeaturePayload, DomainError> {
    match &mut payload {
        PartFeaturePayload::Extrude(e) => {
            patch_f64(p, "distance_cm", &mut e.distance_cm);
            patch_f64(p, "taper_deg", &mut e.taper_deg);
        }
        PartFeaturePayload::Revolve(r) => {
            patch_f64(p, "angle_deg", &mut r.angle_deg);
            patch_f64(p, "radius_cm", &mut r.radius_cm);
        }
        PartFeaturePayload::Sweep(s) => {
            patch_f64(p, "length_cm", &mut s.length_cm);
            patch_f64(p, "section_radius_cm", &mut s.section_radius_cm);
        }
        PartFeaturePayload::Loft(l) => {
            patch_f64(p, "height_cm", &mut l.height_cm);
            patch_f64(p, "width_cm", &mut l.width_cm);
        }
        PartFeaturePayload::Fillet(f) => patch_f64(p, "radius_cm", &mut f.radius_cm),
        PartFeaturePayload::Chamfer(c) => patch_f64(p, "distance_cm", &mut c.distance_cm),
        PartFeaturePayload::Hole(h) => {
            patch_f64(p, "diameter_cm", &mut h.diameter_cm);
            patch_f64(p, "depth_cm", &mut h.depth_cm);
        }
        PartFeaturePayload::Shell(s) => patch_f64(p, "thickness_cm", &mut s.thickness_cm),
        PartFeaturePayload::MoveBody(m) => m.translation = vec3_or(p, "translation", m.translation),
        PartFeaturePayload::DeleteBody(d) => {
            if let Some(s) = p.get("target_body").and_then(Value::as_str) {
                d.target_body = BodyKey::parse(s)?;
            }
        }
        PartFeaturePayload::RectangularPattern(pat)
        | PartFeaturePayload::CircularPattern(pat)
        | PartFeaturePayload::Mirror(pat) => {
            if let Some(v) = p.get("count_primary").and_then(Value::as_u64) {
                pat.count_primary = v as u32;
            }
            patch_f64(p, "spacing_primary_cm", &mut pat.spacing_primary_cm);
            patch_f64(p, "angle_deg", &mut pat.angle_deg);
        }
        PartFeaturePayload::WorkPlane(w) => {
            patch_f64(p, "offset_cm", &mut w.offset_cm);
            patch_f64(p, "angle_deg", &mut w.angle_deg);
        }
        PartFeaturePayload::WorkAxis(a) => a.end = vec3_or(p, "end", a.end),
        PartFeaturePayload::WorkPoint(pt) => pt.position = vec3_or(p, "position", pt.position),
    }
    Ok(payload)
}

fn pattern_from_json(p: &Value) -> PatternRecipe {
    PatternRecipe {
        source_features: vec![],
        count_primary: p.get("count_primary").and_then(Value::as_u64).unwrap_or(2) as u32,
        spacing_primary_cm: f64_or(p, "spacing_primary_cm", 4.0),
        count_secondary: 1,
        spacing_secondary_cm: 0.0,
        angle_deg: f64_or(p, "angle_deg", 360.0),
        mirror_plane_ref: p
            .get("mirror_plane_ref")
            .and_then(Value::as_str)
            .map(String::from),
    }
}

fn parse_feature_id(p: &Value) -> Result<FeatureId, DomainError> {
    let raw = p
        .get("id")
        .and_then(Value::as_u64)
        .ok_or_else(|| DomainError::invariant("feature id", "missing positive integer `id`"))?;
    FeatureId::try_new(raw)
}

fn parse_bool_op(p: &Value) -> BooleanOp {
    match str_or(p, "operation", "new_solid")
        .to_ascii_lowercase()
        .as_str()
    {
        "join" => BooleanOp::Join,
        "cut" => BooleanOp::Cut,
        "intersect" => BooleanOp::Intersect,
        _ => BooleanOp::NewSolid,
    }
}

fn patch_f64(p: &Value, key: &str, out: &mut f64) {
    if let Some(v) = p.get(key).and_then(Value::as_f64) {
        *out = v;
    }
}

fn f64_or(p: &Value, key: &str, default: f64) -> f64 {
    p.get(key).and_then(Value::as_f64).unwrap_or(default)
}

fn bool_or(p: &Value, key: &str, default: bool) -> bool {
    p.get(key).and_then(Value::as_bool).unwrap_or(default)
}

fn str_or(p: &Value, key: &str, default: &str) -> String {
    p.get(key)
        .and_then(Value::as_str)
        .unwrap_or(default)
        .to_owned()
}

fn vec3_or(p: &Value, key: &str, default: Vec3) -> Vec3 {
    p.get(key)
        .and_then(Value::as_array)
        .filter(|a| a.len() == 3)
        .and_then(|a| Some(Vec3::new(a[0].as_f64()?, a[1].as_f64()?, a[2].as_f64()?)))
        .unwrap_or(default)
}
