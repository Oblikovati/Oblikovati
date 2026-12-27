// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for assembly occurrences (virtual, visibility, state, flexibility),
//! assembly options, copy/mirror replication, and the BOM structure (#4302).

use crate::{
    assembly::AssemblyOccurrenceRecipe,
    document::AssemblyDocument,
    document_ops::normalize_transform,
    slices::wire::{
        decode_json, encode_json, encode_occurrence_result, to_occurrence_info, wire_err,
    },
};
use oblikovati_api::{
    types::{
        BOM_DEFAULT, BOM_INSEPARABLE, BOM_NORMAL, BOM_PHANTOM, BOM_PURCHASED, BOM_REFERENCE,
        BOMStructure, Matrix,
    },
    wire::*,
};
use oblikovati_foundation::DomainError;

/// Dispatch the read-only query for the assembly options.
pub(super) fn try_dispatch_query(
    doc: &AssemblyDocument,
    method: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_ASSEMBLY_OPTIONS_GET => encode_json(&AssemblyOptionsResult {
            options: doc.wire_state().options.clone(),
        }),
        _ => return None,
    })
}

/// Dispatch mutating occurrence, options, copy/mirror, and BOM structure commands.
pub(super) fn try_dispatch_command(
    doc: &mut AssemblyDocument,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_ASSEMBLY_ADD_VIRTUAL => handle_add_virtual(doc, json),
        METHOD_ASSEMBLY_SET_VISIBLE => handle_set_visible(doc, json),
        METHOD_ASSEMBLY_SET_OCCURRENCE_STATE => handle_set_state(doc, json),
        METHOD_ASSEMBLY_SET_FLEXIBLE => handle_set_flexible(doc, json),
        METHOD_ASSEMBLY_OPTIONS_SET => handle_options_set(doc, json),
        METHOD_ASSEMBLY_COPY => handle_copy(doc, json),
        METHOD_ASSEMBLY_MIRROR => handle_mirror(doc, json),
        METHOD_ASSEMBLY_SET_BOM_STRUCTURE => handle_set_bom_structure(doc, json),
        _ => return None,
    })
}

fn handle_add_virtual(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: AddVirtualArgs = decode_json(METHOD_ASSEMBLY_ADD_VIRTUAL, json)?;
    let structure = normalize_structure(&args.structure, false)?;
    let cells = matrix_cells_or_identity(&args.transform);
    let id = doc.add_virtual_occurrence(args.name, args.part_number, structure.into(), cells)?;
    encode_occurrence_result(doc, id)
}

fn handle_set_visible(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: SetVisibleOccurrenceArgs = decode_json(METHOD_ASSEMBLY_SET_VISIBLE, json)?;
    doc.edit_occurrence_by_id(args.id, |row| row.hidden = !args.visible)?;
    encode_occurrence_result(doc, args.id)
}

fn handle_set_state(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: SetOccurrenceStateArgs = decode_json(METHOD_ASSEMBLY_SET_OCCURRENCE_STATE, json)?;
    if let Some(op) = args.opacity.as_deref()
        && (!op.is_finite() || !(0.0..=1.0).contains(op))
    {
        return Err(wire_err(
            "opacity",
            format!("finite value in [0.0, 1.0], got {op}"),
        ));
    }
    doc.edit_occurrence_by_id(args.id, |row| apply_occurrence_state(row, &args))?;
    encode_occurrence_result(doc, args.id)
}

fn apply_occurrence_state(row: &mut AssemblyOccurrenceRecipe, args: &SetOccurrenceStateArgs) {
    if let Some(v) = args.transparent.as_deref() {
        row.transparent = *v;
    }
    if let Some(v) = args.opacity.as_deref() {
        row.opacity = *v;
    }
    if let Some(v) = args.enabled.as_deref() {
        row.disabled = !*v;
    }
    if let Some(v) = args.excluded.as_deref() {
        row.excluded = *v;
    }
    if let Some(v) = args.reference.as_deref() {
        row.reference = *v;
    }
    if let Some(v) = args.contact_set.as_deref() {
        row.contact_set = *v;
    }
}

fn handle_set_flexible(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: SetFlexibleOccurrenceArgs = decode_json(METHOD_ASSEMBLY_SET_FLEXIBLE, json)?;
    doc.edit_occurrence_by_id(args.id, |row| row.flexible = args.flexible)?;
    encode_occurrence_result(doc, args.id)
}

fn handle_options_set(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: SetAssemblyOptionsArgs = decode_json(METHOD_ASSEMBLY_OPTIONS_SET, json)?;
    doc.set_ground_first_component(args.options.place_and_ground_first_component_at_origin);
    let updated = doc.mutate_wire_state(|st| {
        st.options = args.options.clone();
        st.options.clone()
    });
    encode_json(&AssemblyOptionsResult { options: updated })
}

fn handle_copy(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: CopyComponentsArgs = decode_json(METHOD_ASSEMBLY_COPY, json)?;
    let sources = resolve_source_ids(doc, args.sources.as_deref(), METHOD_ASSEMBLY_COPY)?;
    let copies = super::wire_copy::copy_components(doc, &sources, args.copy_relationships)?;
    super::wire_copy::add_suffix(doc, &sources, &copies, &args.name_suffix)?;
    let created = created_rows(doc, &copies)?;
    encode_json(&NewOccurrencesResult {
        created: Some(created),
    })
}

pub(super) fn created_rows(
    doc: &AssemblyDocument,
    ids: &[u64],
) -> Result<Vec<OccurrenceInfo>, DomainError> {
    ids.iter()
        .map(|id| to_occurrence_info(doc.find_occurrence(*id)?))
        .collect()
}

fn handle_mirror(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: MirrorComponentsArgs = decode_json(METHOD_ASSEMBLY_MIRROR, json)?;
    let sources = resolve_source_ids(doc, args.sources.as_deref(), METHOD_ASSEMBLY_MIRROR)?;
    let normal = normalize_vec3(args.normal, "mirror normal")?;
    let reflect = reflection_mat4(args.origin, normal);
    let mut created = Vec::with_capacity(sources.len());
    for src_id in sources {
        let base = doc
            .find_occurrence(src_id)?
            .placement()
            .map_err(|e| wire_err("mirror", e))?
            .cells;
        let mirrored = mul_mat4(&reflect, &base);
        let new_id = doc.clone_occurrence_with_transform(src_id, mirrored.to_vec())?;
        created.push(to_occurrence_info(doc.find_occurrence(new_id)?)?);
    }
    encode_json(&NewOccurrencesResult {
        created: Some(created),
    })
}

fn handle_set_bom_structure(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: SetBOMStructureArgs = decode_json(METHOD_ASSEMBLY_SET_BOM_STRUCTURE, json)?;
    let spelling = normalize_structure(&args.structure.0, true)?;
    doc.edit_occurrence_by_id(args.occurrence, |row| {
        row.bom_structure = if spelling == "default" {
            String::new()
        } else {
            spelling.into()
        };
    })?;
    encode_json(&SetBOMStructureResult {
        occurrence: args.occurrence,
        structure: structure_from_spelling(spelling),
    })
}

pub(super) fn resolve_source_ids(
    doc: &AssemblyDocument,
    raw: Option<&[u64]>,
    method: &str,
) -> Result<Vec<u64>, DomainError> {
    let ids = raw.unwrap_or_default();
    if ids.is_empty() {
        return Err(wire_err(
            method,
            format!("at least one source occurrence id, got {} ids", ids.len()),
        ));
    }
    for &id in ids {
        let _ = doc.find_occurrence(id)?;
    }
    Ok(ids.to_vec())
}

fn normalize_structure(raw: &str, allow_default: bool) -> Result<&'static str, DomainError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(if allow_default { "default" } else { "normal" });
    }
    match trimmed.to_ascii_lowercase().as_str() {
        "default" if allow_default => Ok("default"),
        "normal" => Ok("normal"),
        "phantom" => Ok("phantom"),
        "reference" => Ok("reference"),
        "purchased" => Ok("purchased"),
        "inseparable" => Ok("inseparable"),
        _ => Err(wire_err(
            "bomStructure",
            format!("valid BOM structure, got {raw:?}"),
        )),
    }
}

pub(super) fn structure_from_spelling(spelling: &str) -> BOMStructure {
    match spelling.to_ascii_lowercase().as_str() {
        "default" => BOM_DEFAULT,
        "phantom" => BOM_PHANTOM,
        "reference" => BOM_REFERENCE,
        "purchased" => BOM_PURCHASED,
        "inseparable" => BOM_INSEPARABLE,
        _ => BOM_NORMAL,
    }
}

pub(super) fn matrix_cells_or_identity(m: &Matrix) -> Vec<f64> {
    normalize_transform(m.cells.to_vec())
}

pub(super) fn normalize_vec3(arr: [f64; 3], label: &str) -> Result<[f64; 3], DomainError> {
    if arr.iter().any(|c| !c.is_finite()) {
        return Err(wire_err(label, format!("finite 3D vector, got {arr:?}")));
    }
    let len = (arr[0] * arr[0] + arr[1] * arr[1] + arr[2] * arr[2]).sqrt();
    if len <= crate::tolerances::ZERO_NORM_TOL {
        return Err(wire_err(
            label,
            format!("non-zero direction vector, got {arr:?} (norm {len})"),
        ));
    }
    Ok([arr[0] / len, arr[1] / len, arr[2] / len])
}

pub(super) fn mul_mat4(a: &[f64; 16], b: &[f64; 16]) -> [f64; 16] {
    let mut out = [0.0; 16];
    for r in 0..4 {
        for c in 0..4 {
            out[r * 4 + c] = (0..4).map(|k| a[r * 4 + k] * b[k * 4 + c]).sum();
        }
    }
    out
}

pub(super) fn reflection_mat4(origin: [f64; 3], n: [f64; 3]) -> [f64; 16] {
    let d = origin[0] * n[0] + origin[1] * n[1] + origin[2] * n[2];
    let mut m = [0.0; 16];
    for r in 0..3 {
        for c in 0..3 {
            m[r * 4 + c] = if r == c { 1.0 } else { 0.0 } - 2.0 * n[r] * n[c];
        }
        m[r * 4 + 3] = 2.0 * d * n[r];
    }
    m[15] = 1.0;
    m
}
