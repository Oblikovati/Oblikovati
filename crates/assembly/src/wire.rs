// SPDX-License-Identifier: GPL-2.0-only
//! Wire handler dispatch for `oblikovati-assembly` (`assembly.*`).

use crate::{
    document::{AssemblyDocument, LoadMode, OccurrenceTransform, PatternArrangement},
    eval::{AssemblyEvaluationService, ComponentSnapshot},
};
use oblikovati_foundation::{DocumentId, DomainError, OccurrenceId, Vec3};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// Wire methods handled directly by the `oblikovati-assembly` Bounded Context.
pub fn assembly_wire_methods() -> &'static [&'static str] {
    &[
        "assembly.place",
        "assembly.list",
        "assembly.move",
        "assembly.setGrounded",
        "assembly.setSuppressed",
        "assembly.delete",
        "assembly.loadFull",
        "assembly.addPattern",
        "assembly.overrideAppearance",
        "assembly.evaluate",
    ]
}

/// Dispatch an Assembly wire method against `AssemblyDocument` and immutable component snapshots.
pub fn dispatch_assembly_wire(
    doc: &mut AssemblyDocument,
    evaluator: &mut AssemblyEvaluationService,
    snapshots: &BTreeMap<DocumentId, ComponentSnapshot>,
    method: &str,
    params: &Value,
) -> Result<Value, DomainError> {
    match method {
        "assembly.place" => {
            let comp_id = DocumentId::try_new(
                params
                    .get("component_doc_id")
                    .and_then(Value::as_u64)
                    .unwrap_or(1),
            )?;
            let path = params
                .get("component_path")
                .and_then(Value::as_str)
                .unwrap_or("Part1.opd");
            let name = params.get("name").and_then(Value::as_str).map(String::from);
            let mode = params.get("load_mode").and_then(Value::as_str).map(|m| {
                match m.to_ascii_lowercase().as_str() {
                    "express" => LoadMode::Express,
                    _ => LoadMode::Full,
                }
            });
            let id = doc.place_occurrence(name, comp_id, path, parse_transform(params), mode)?;
            Ok(json!({ "id": id.raw() }))
        }
        "assembly.list" => {
            let items: Vec<Value> = doc
                .occurrences()
                .into_iter()
                .map(|o| {
                    json!({
                        "id": o.id.raw(),
                        "name": o.name,
                        "component_doc_id": o.component_doc_id.raw(),
                        "component_path": o.component_path,
                        "grounded": o.grounded,
                        "suppressed": o.suppressed,
                        "load_mode": format!("{:?}", o.load_mode),
                    })
                })
                .collect();
            Ok(json!({ "occurrences": items }))
        }
        "assembly.move" => {
            let id = parse_occ_id(params)?;
            doc.move_occurrence(id, parse_transform(params))?;
            Ok(json!({ "id": id.raw(), "moved": true }))
        }
        "assembly.setGrounded" => {
            let id = parse_occ_id(params)?;
            let grounded = params
                .get("grounded")
                .and_then(Value::as_bool)
                .unwrap_or(true);
            doc.set_grounded(id, grounded)?;
            Ok(json!({ "id": id.raw(), "grounded": grounded }))
        }
        "assembly.setSuppressed" => {
            let id = parse_occ_id(params)?;
            let suppressed = params
                .get("suppressed")
                .and_then(Value::as_bool)
                .unwrap_or(true);
            doc.set_suppressed(id, suppressed)?;
            Ok(json!({ "id": id.raw(), "suppressed": suppressed }))
        }
        "assembly.delete" => {
            let id = parse_occ_id(params)?;
            doc.delete_occurrence(id)?;
            Ok(json!({ "id": id.raw(), "deleted": true }))
        }
        "assembly.loadFull" => {
            let promoted = doc.load_full();
            Ok(json!({ "promoted": promoted }))
        }
        "assembly.addPattern" => {
            let name = params
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("Pattern1");
            let arrangement = match params
                .get("arrangement")
                .and_then(Value::as_str)
                .unwrap_or("rectangular")
                .to_ascii_lowercase()
                .as_str()
            {
                "circular" => PatternArrangement::Circular,
                _ => PatternArrangement::Rectangular,
            };
            let sources: Vec<OccurrenceId> = params
                .get("source_occurrences")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_u64)
                .filter_map(|v| OccurrenceId::try_new(v).ok())
                .collect();
            let count = params.get("count").and_then(Value::as_u64).unwrap_or(2) as u32;
            let spacing = params
                .get("spacing_cm")
                .and_then(Value::as_f64)
                .unwrap_or(5.0);
            let angle = params
                .get("angle_deg")
                .and_then(Value::as_f64)
                .unwrap_or(360.0);
            let id = doc.add_pattern(name, arrangement, sources, count, spacing, angle)?;
            Ok(json!({ "id": id }))
        }
        "assembly.overrideAppearance" => {
            let id = parse_occ_id(params)?;
            let name = params
                .get("appearance")
                .and_then(Value::as_str)
                .map(String::from);
            doc.set_appearance_override(id, name)?;
            Ok(json!({ "id": id.raw(), "updated": true }))
        }
        "assembly.evaluate" => {
            let eval = evaluator.evaluate(doc, snapshots);
            Ok(json!({
                "generation": eval.generation,
                "healthy": eval.is_healthy(),
                "occurrence_count": eval.occurrences.len(),
                "total_volume_cm3": eval.total_volume_cm3,
                "total_body_count": eval.total_body_count,
                "express_occurrence_count": eval.express_occurrence_count,
            }))
        }
        _ => Err(DomainError::NotFound {
            kind: "WireMethod",
            key: method.to_owned(),
        }),
    }
}

fn parse_occ_id(p: &Value) -> Result<OccurrenceId, DomainError> {
    let raw = p
        .get("id")
        .and_then(Value::as_u64)
        .ok_or_else(|| DomainError::invariant("occurrence id", "missing positive integer `id`"))?;
    OccurrenceId::try_new(raw)
}

fn parse_transform(p: &Value) -> OccurrenceTransform {
    let vec = |key: &str| {
        p.get(key)
            .and_then(Value::as_array)
            .filter(|a| a.len() == 3)
            .and_then(|a| Some(Vec3::new(a[0].as_f64()?, a[1].as_f64()?, a[2].as_f64()?)))
            .unwrap_or(Vec3::ZERO)
    };
    OccurrenceTransform {
        translation_cm: vec("translation_cm"),
        rotation_deg: vec("rotation_deg"),
    }
}
