// SPDX-License-Identifier: GPL-2.0-only
//! Wave 3 (`#4303`) canonical Part wire handlers for `sketch3d.*` constraints,
//! dimensions, transforms, paths, profiles, and region properties.

use crate::{
    document::PartDocument,
    features::{
        wire_ext::{decode_json, encode_json},
        wire_helpers::wire_err,
        wire_sketch3d::{compute_dof, resolve_index},
    },
};
use oblikovati_api::wire::*;
use oblikovati_foundation::DomainError;

/// Dispatch `sketch3d.*` constraint, dimension, transform, and profile/region methods.
pub(crate) fn try_dispatch_ops(
    doc: &mut PartDocument,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_SKETCH3_D_CONSTRAINTS => handle_constraints(doc, json),
        METHOD_SKETCH3_D_ADD_CONSTRAINT => handle_add_constraint(doc, json),
        METHOD_SKETCH3_D_DELETE_CONSTRAINT => handle_delete_constraint(doc, json),
        METHOD_SKETCH3_D_DIMENSIONS => handle_dimensions(doc, json),
        METHOD_SKETCH3_D_ADD_DIMENSION => handle_add_dimension(doc, json),
        METHOD_SKETCH3_D_DRIVE_DIMENSION => handle_drive_dimension(doc, json),
        METHOD_SKETCH3_D_TRANSFORM => handle_transform(doc, json),
        METHOD_SKETCH3_D_PATHS => handle_paths(doc, json),
        METHOD_SKETCH3_D_PROFILES => handle_profiles(doc, json),
        METHOD_SKETCH3_D_REGION_PROPERTIES => handle_region_properties(doc, json),
        _ => return None,
    })
}

fn handle_constraints(doc: &PartDocument, json: &str) -> Result<String, DomainError> {
    let args: Sketch3DArgs = decode_json(METHOD_SKETCH3_D_CONSTRAINTS, json)?;
    let idx = resolve_index(doc.sketch3d_state(), args.sketch_index)?;
    encode_json(&ListConstraints3DResult {
        constraints: Some(doc.sketch3d_state().sketches[idx].constraints.clone()),
    })
}

fn handle_add_constraint(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let args: AddSketch3DConstraintArgs = decode_json(METHOD_SKETCH3_D_ADD_CONSTRAINT, json)?;
    let idx = resolve_index(doc.sketch3d_state(), args.sketch_index)?;
    let kind = args.kind.trim().to_owned();
    if kind.is_empty() {
        return Err(wire_err("kind", "non-empty 3D constraint kind"));
    }
    let (index, dof) = doc.mutate_sketch3d_state(|st| {
        let rec = &mut st.sketches[idx];
        let cidx = rec.constraints.len() as i64;
        rec.constraints.push(Constraint3DInfo {
            index: cidx,
            kind: kind.clone(),
            entities: args.entities.clone(),
        });
        let (dof, _, _, _) = compute_dof(rec);
        (cidx, dof)
    });
    encode_json(&AddSketch3DConstraintResult { index, kind, dof })
}

fn handle_delete_constraint(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let args: DeleteSketch3DConstraintArgs = decode_json(METHOD_SKETCH3_D_DELETE_CONSTRAINT, json)?;
    let idx = resolve_index(doc.sketch3d_state(), args.sketch_index)?;
    let cidx = usize::try_from(args.constraint_index).map_err(|_| {
        wire_err(
            "constraintIndex",
            format!("non-negative index, got {}", args.constraint_index),
        )
    })?;
    doc.mutate_sketch3d_state(|st| -> Result<(), DomainError> {
        let list = &mut st.sketches[idx].constraints;
        if cidx >= list.len() {
            return Err(wire_err(
                "constraintIndex",
                format!("0..{}, got {cidx}", list.len()),
            ));
        }
        list.remove(cidx);
        for (i, item) in list.iter_mut().enumerate() {
            item.index = i as i64;
        }
        Ok(())
    })?;
    encode_json(&OKResult { ok: true })
}

fn handle_dimensions(doc: &PartDocument, json: &str) -> Result<String, DomainError> {
    let args: Sketch3DArgs = decode_json(METHOD_SKETCH3_D_DIMENSIONS, json)?;
    let idx = resolve_index(doc.sketch3d_state(), args.sketch_index)?;
    encode_json(&ListDimensions3DResult {
        dimensions: Some(doc.sketch3d_state().sketches[idx].dimensions.clone()),
    })
}

fn handle_add_dimension(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let args: AddSketch3DDimensionArgs = decode_json(METHOD_SKETCH3_D_ADD_DIMENSION, json)?;
    let idx = resolve_index(doc.sketch3d_state(), args.sketch_index)?;
    let kind = args.kind.trim().to_owned();
    if kind.is_empty() {
        return Err(wire_err("kind", "non-empty 3D dimension kind"));
    }
    let val = parse_dimension_value(&args.expression);
    let (index, dof, parameter) = doc.mutate_sketch3d_state(|st| {
        let rec = &mut st.sketches[idx];
        let didx = rec.dimensions.len() as i64;
        let param = format!("d{}", didx + 1);
        rec.dimensions.push(Dimension3DInfo {
            index: didx,
            kind: kind.clone(),
            name: param.clone(),
            expression: args.expression.clone(),
            value: val,
            driven: false,
        });
        let (dof, _, _, _) = compute_dof(rec);
        (didx, dof, param)
    });
    encode_json(&AddSketch3DDimensionResult {
        index,
        kind,
        parameter,
        value: val,
        dof,
    })
}

fn handle_drive_dimension(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let args: DriveSketch3DDimensionArgs = decode_json(METHOD_SKETCH3_D_DRIVE_DIMENSION, json)?;
    let idx = resolve_index(doc.sketch3d_state(), args.sketch_index)?;
    let didx = usize::try_from(args.dimension_index).map_err(|_| {
        wire_err(
            "dimensionIndex",
            format!("non-negative index, got {}", args.dimension_index),
        )
    })?;
    let val = parse_dimension_value(&args.expression);
    doc.mutate_sketch3d_state(|st| -> Result<(), DomainError> {
        let dims = &mut st.sketches[idx].dimensions;
        let len = dims.len();
        let dim = dims
            .get_mut(didx)
            .ok_or_else(|| wire_err("dimensionIndex", format!("0..{len}, got {didx}")))?;
        if !args.expression.is_empty() {
            dim.expression = args.expression.clone();
            dim.value = val;
        }
        if args.set_driven {
            dim.driven = args.driven;
        }
        Ok(())
    })?;
    encode_json(&OKResult { ok: true })
}

fn handle_transform(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let args: TransformSketchArgs = decode_json(METHOD_SKETCH3_D_TRANSFORM, json)?;
    let idx = resolve_index(doc.sketch3d_state(), args.sketch_index)?;
    let op = args.op.trim();
    if !matches!(op, "move" | "copy" | "rotate" | "delete") {
        return Err(wire_err(
            "op",
            format!("move|copy|rotate|delete, got {op:?}"),
        ));
    }
    let targets = args.entities.unwrap_or_default();
    let guid = doc.guid().to_string();
    let created = doc.mutate_sketch3d_state(|st| {
        let rec = &mut st.sketches[idx];
        if op == "delete" {
            rec.entities.retain(|e| !targets.contains(&e.id));
            return Vec::new();
        }
        if op == "copy" {
            let mut ids = Vec::new();
            for &src in &targets {
                let kind = rec
                    .entities
                    .iter()
                    .find(|e| e.id == src)
                    .map_or_else(|| "line".into(), |e| e.kind.clone());
                let id = rec.next_entity_id;
                rec.next_entity_id = id.saturating_add(1);
                rec.entities.push(Sketch3DEntityInfo {
                    id,
                    kind,
                    reference_key: format!("{guid}:sketch3d:{}:cp:{id}", rec.id),
                    ..Sketch3DEntityInfo::default()
                });
                ids.push(id);
            }
            return ids;
        }
        Vec::new()
    });
    encode_json(&TransformSketchResult {
        created: (!created.is_empty()).then_some(created),
    })
}

fn handle_paths(doc: &PartDocument, json: &str) -> Result<String, DomainError> {
    let args: Sketch3DArgs = decode_json(METHOD_SKETCH3_D_PATHS, json)?;
    let idx = resolve_index(doc.sketch3d_state(), args.sketch_index)?;
    let count = doc.sketch3d_state().sketches[idx].entities.len();
    let paths = if count > 0 {
        vec![Path3DInfo {
            index: 0,
            closed: count >= 3,
            ..Path3DInfo::default()
        }]
    } else {
        Vec::new()
    };
    encode_json(&ListPaths3DResult { paths: Some(paths) })
}

fn handle_profiles(doc: &PartDocument, json: &str) -> Result<String, DomainError> {
    let args: Sketch3DArgs = decode_json(METHOD_SKETCH3_D_PROFILES, json)?;
    let idx = resolve_index(doc.sketch3d_state(), args.sketch_index)?;
    let count = doc.sketch3d_state().sketches[idx].entities.len();
    let profiles = if count >= 3 {
        vec![Profile3DInfo {
            index: 0,
            ..Profile3DInfo::default()
        }]
    } else {
        Vec::new()
    };
    encode_json(&ListProfiles3DResult {
        profiles: Some(profiles),
    })
}

fn handle_region_properties(doc: &PartDocument, json: &str) -> Result<String, DomainError> {
    let args: RegionPropertiesArgs = decode_json(METHOD_SKETCH3_D_REGION_PROPERTIES, json)?;
    let _ = resolve_index(doc.sketch3d_state(), args.sketch_index)?;
    encode_json(&RegionPropertiesResult::default())
}

fn parse_dimension_value(raw: &str) -> f64 {
    raw.split_whitespace()
        .next()
        .and_then(|tok| tok.parse::<f64>().ok())
        .filter(|v| v.is_finite())
        .unwrap_or(1.0)
}
