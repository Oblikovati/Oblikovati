// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for assembly component patterns (`assembly.pattern*`) (#4302).

use crate::{
    document::AssemblyDocument,
    document_ops::StoredWirePattern,
    slices::{
        wire::{decode_json, encode_json, to_occurrence_info, wire_err},
        wire_occurrences::{mul_mat4, normalize_vec3},
    },
};
use oblikovati_api::wire::*;
use oblikovati_foundation::DomainError;

/// Dispatch read-only pattern listing queries.
pub(super) fn try_dispatch_query(
    doc: &AssemblyDocument,
    method: &str,
) -> Option<Result<String, DomainError>> {
    (method == METHOD_ASSEMBLY_PATTERN_LIST).then(|| {
        encode_json(&PatternListResult {
            patterns: Some(
                doc.wire_state()
                    .patterns
                    .iter()
                    .map(|p| p.info.clone())
                    .collect(),
            ),
        })
    })
}

/// Dispatch mutating pattern commands (`create`, `delete`, `setSuppressed`, `elementSuppress`).
pub(super) fn try_dispatch_command(
    doc: &mut AssemblyDocument,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_ASSEMBLY_PATTERN_CREATE => handle_pattern_create(doc, json),
        METHOD_ASSEMBLY_PATTERN_DELETE => handle_pattern_delete(doc, json),
        METHOD_ASSEMBLY_PATTERN_SET_SUPPRESSED => handle_pattern_suppress(doc, json),
        METHOD_ASSEMBLY_PATTERN_ELEMENT_SUPPRESS => handle_pattern_element_suppress(doc, json),
        METHOD_ASSEMBLY_PATTERN_ELEMENT_REPOSITION => handle_pattern_element_reposition(doc, json),
        _ => return None,
    })
}

struct ClonedPatternOccurrences {
    elements: Vec<PatternElementInfo>,
    elem_occs: Vec<u64>,
    created: Vec<oblikovati_api::wire::OccurrenceInfo>,
}

fn handle_pattern_create(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: CreatePatternArgs = decode_json(METHOD_ASSEMBLY_PATTERN_CREATE, json)?;
    let seed = doc.find_occurrence(args.seed)?.clone();
    let base = seed.placement().map_err(|e| wire_err("pattern", e))?.cells;
    let transforms = compute_pattern_transforms(&args, &base)?;
    let cloned = clone_pattern_occurrences(doc, args.seed, &seed, transforms)?;
    let pattern = store_wire_pattern(doc, args.kind, cloned.elements, cloned.elem_occs);
    encode_json(&CreatePatternResult {
        pattern,
        created: Some(cloned.created),
    })
}

fn clone_pattern_occurrences(
    doc: &mut AssemblyDocument,
    seed_id: u64,
    seed: &crate::assembly::AssemblyOccurrenceRecipe,
    transforms: Vec<[f64; 16]>,
) -> Result<ClonedPatternOccurrences, DomainError> {
    let mut out = ClonedPatternOccurrences {
        elements: vec![pattern_element(0, seed.suppressed)],
        elem_occs: vec![seed.session_id],
        created: Vec::with_capacity(transforms.len()),
    };
    for (idx, cells) in transforms.into_iter().enumerate() {
        let (occ_id, info) = clone_single_pattern_element(doc, seed_id, &seed.name, idx, cells)?;
        out.elements.push(pattern_element((idx + 1) as i64, false));
        out.elem_occs.push(occ_id);
        out.created.push(info);
    }
    Ok(out)
}

fn pattern_element(index: i64, suppressed: bool) -> PatternElementInfo {
    PatternElementInfo {
        index,
        suppressed,
        repositioned: false,
    }
}

fn clone_single_pattern_element(
    doc: &mut AssemblyDocument,
    seed_id: u64,
    seed_name: &str,
    idx: usize,
    cells: [f64; 16],
) -> Result<(u64, OccurrenceInfo), DomainError> {
    let name = format!("{seed_name}:{}", idx + 2);
    let occ_id = doc.clone_occurrence_with_transform(seed_id, cells.to_vec(), Some(name))?;
    let info = to_occurrence_info(doc.find_occurrence(occ_id)?)?;
    Ok((occ_id, info))
}

fn store_wire_pattern(
    doc: &mut AssemblyDocument,
    kind: String,
    elements: Vec<PatternElementInfo>,
    elem_occs: Vec<u64>,
) -> PatternInfo {
    doc.mutate_wire_state(|st| push_wire_pattern(st, kind, elements, elem_occs))
}

fn push_wire_pattern(
    st: &mut crate::document_ops::AssemblyWireState,
    kind: String,
    elements: Vec<PatternElementInfo>,
    elem_occs: Vec<u64>,
) -> PatternInfo {
    let id = st.next_pattern_id;
    st.next_pattern_id = id.saturating_add(1);
    let name = format!("Pattern{}", st.patterns.len() + 1);
    let info = make_pattern_info(id, name, kind, elements);
    st.patterns.push(StoredWirePattern {
        info: info.clone(),
        element_occurrences: elem_occs,
    });
    info
}

fn make_pattern_info(
    id: u64,
    name: String,
    kind: String,
    elements: Vec<PatternElementInfo>,
) -> PatternInfo {
    PatternInfo {
        id,
        name,
        kind,
        suppression: "none".into(),
        elements: Some(elements),
    }
}

fn handle_pattern_delete(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: DeletePatternArgs = decode_json(METHOD_ASSEMBLY_PATTERN_DELETE, json)?;
    let occs = doc.mutate_wire_state(|st| {
        let pos = st.patterns.iter().position(|p| p.info.id == args.pattern)?;
        Some(st.patterns.remove(pos).element_occurrences)
    });
    let elem_occs = occs.ok_or_else(|| {
        wire_err(
            METHOD_ASSEMBLY_PATTERN_DELETE,
            format!("existing pattern id, got {}", args.pattern),
        )
    })?;
    for occ_id in elem_occs.into_iter().skip(1) {
        let _ = doc.remove_occurrence(occ_id);
    }
    encode_json(&DeletePatternResult {
        deleted: args.pattern,
    })
}

fn handle_pattern_suppress(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: SetPatternSuppressedArgs = decode_json(METHOD_ASSEMBLY_PATTERN_SET_SUPPRESSED, json)?;
    let occ_ids = pattern_occurrences(doc, args.pattern, METHOD_ASSEMBLY_PATTERN_SET_SUPPRESSED)?;
    for id in occ_ids {
        let _ = doc.set_occurrence_suppressed(id, args.suppressed);
    }
    let updated = doc
        .mutate_wire_state(|st| mark_pattern_suppressed(st, args.pattern, args.suppressed))
        .ok_or_else(|| {
            wire_err(
                METHOD_ASSEMBLY_PATTERN_SET_SUPPRESSED,
                format!("existing pattern id, got {}", args.pattern),
            )
        })?;
    encode_json(&updated)
}

fn pattern_occurrences(
    doc: &AssemblyDocument,
    pattern_id: u64,
    method: &str,
) -> Result<Vec<u64>, DomainError> {
    doc.wire_state()
        .patterns
        .iter()
        .find(|p| p.info.id == pattern_id)
        .map(|p| p.element_occurrences.clone())
        .ok_or_else(|| wire_err(method, format!("existing pattern id, got {pattern_id}")))
}

fn mark_pattern_suppressed(
    st: &mut crate::document_ops::AssemblyWireState,
    pattern_id: u64,
    suppressed: bool,
) -> Option<PatternInfo> {
    let pat = st.patterns.iter_mut().find(|p| p.info.id == pattern_id)?;
    for elem in pat.info.elements.iter_mut().flatten() {
        elem.suppressed = suppressed;
    }
    pat.info.suppression = if suppressed { "all" } else { "none" }.into();
    Some(pat.info.clone())
}

fn handle_pattern_element_suppress(
    doc: &mut AssemblyDocument,
    json: &str,
) -> Result<String, DomainError> {
    let args: SetPatternElementSuppressedArgs =
        decode_json(METHOD_ASSEMBLY_PATTERN_ELEMENT_SUPPRESS, json)?;
    let el_idx = parse_element_index(args.element)?;
    let occ_id = pattern_element_occurrence(doc, args.pattern, el_idx)?;
    doc.set_occurrence_suppressed(occ_id, args.suppressed)?;
    let updated = update_element_suppressed_state(doc, &args)?;
    encode_json(&updated)
}

fn handle_pattern_element_reposition(
    doc: &mut AssemblyDocument,
    json: &str,
) -> Result<String, DomainError> {
    let args: RepositionPatternElementArgs =
        decode_json(METHOD_ASSEMBLY_PATTERN_ELEMENT_REPOSITION, json)?;
    let el_idx = parse_element_index(args.element)?;
    let occ_id = pattern_element_occurrence(doc, args.pattern, el_idx)?;
    doc.set_occurrence_transform(occ_id, args.transform.cells.to_vec())?;
    let updated = doc
        .mutate_wire_state(|st| mark_element_repositioned(st, args.pattern, args.element))
        .ok_or_else(|| {
            wire_err(
                METHOD_ASSEMBLY_PATTERN_ELEMENT_REPOSITION,
                format!("pattern {}", args.pattern),
            )
        })?;
    encode_json(&updated)
}

fn mark_element_repositioned(
    st: &mut crate::document_ops::AssemblyWireState,
    pattern_id: u64,
    element: i64,
) -> Option<PatternInfo> {
    let pat = st.patterns.iter_mut().find(|p| p.info.id == pattern_id)?;
    if let Some(el) = pat
        .info
        .elements
        .iter_mut()
        .flatten()
        .find(|e| e.index == element)
    {
        el.repositioned = true;
    }
    Some(pat.info.clone())
}

fn update_element_suppressed_state(
    doc: &mut AssemblyDocument,
    args: &SetPatternElementSuppressedArgs,
) -> Result<PatternInfo, DomainError> {
    doc.mutate_wire_state(|st| {
        mark_element_suppressed(st, args.pattern, args.element, args.suppressed)
    })
    .ok_or_else(|| {
        wire_err(
            METHOD_ASSEMBLY_PATTERN_ELEMENT_SUPPRESS,
            format!("pattern {}", args.pattern),
        )
    })
}

fn parse_element_index(element: i64) -> Result<usize, DomainError> {
    usize::try_from(element).map_err(|_| {
        wire_err(
            METHOD_ASSEMBLY_PATTERN_ELEMENT_SUPPRESS,
            format!("non-negative element, got {element}"),
        )
    })
}

fn pattern_element_occurrence(
    doc: &AssemblyDocument,
    pattern_id: u64,
    el_idx: usize,
) -> Result<u64, DomainError> {
    doc.wire_state()
        .patterns
        .iter()
        .find(|p| p.info.id == pattern_id)
        .and_then(|p| p.element_occurrences.get(el_idx).copied())
        .ok_or_else(|| {
            wire_err(
                METHOD_ASSEMBLY_PATTERN_ELEMENT_SUPPRESS,
                format!("valid pattern element ({pattern_id}, {el_idx})"),
            )
        })
}

fn mark_element_suppressed(
    st: &mut crate::document_ops::AssemblyWireState,
    pattern_id: u64,
    element: i64,
    suppressed: bool,
) -> Option<PatternInfo> {
    let pat = st.patterns.iter_mut().find(|p| p.info.id == pattern_id)?;
    if let Some(elems) = pat.info.elements.as_mut() {
        if let Some(el) = elems.iter_mut().find(|e| e.index == element) {
            el.suppressed = suppressed;
        }
        pat.info.suppression = pattern_suppression_label(elems).into();
    }
    Some(pat.info.clone())
}

fn pattern_suppression_label(elems: &[PatternElementInfo]) -> &'static str {
    if elems.iter().all(|e| e.suppressed) {
        "all"
    } else if elems.iter().any(|e| e.suppressed) {
        "some"
    } else {
        "none"
    }
}

fn compute_pattern_transforms(
    args: &CreatePatternArgs,
    seed: &[f64; 16],
) -> Result<Vec<[f64; 16]>, DomainError> {
    match args.kind.as_str() {
        "rectangular" => rectangular_transforms(args, seed),
        "circular" => circular_transforms(args, seed),
        other => Err(wire_err(
            METHOD_ASSEMBLY_PATTERN_CREATE,
            format!("rectangular|circular, got {other:?}"),
        )),
    }
}

fn rectangular_transforms(
    args: &CreatePatternArgs,
    seed: &[f64; 16],
) -> Result<Vec<[f64; 16]>, DomainError> {
    if args.count1 < 1 || args.count2 < 1 {
        return Err(wire_err(
            "pattern count",
            format!(
                "count1 >= 1 and count2 >= 1, got ({}, {})",
                args.count1, args.count2
            ),
        ));
    }
    let dir1 = normalize_vec3(args.direction1, "direction1")?;
    let dir2 = if args.count2 > 1 {
        normalize_vec3(args.direction2, "direction2")?
    } else {
        [0.0, 1.0, 0.0]
    };
    let mut out = Vec::new();
    for j in 0..args.count2 {
        append_rectangular_row(args, seed, dir1, dir2, j, &mut out);
    }
    Ok(out)
}

fn append_rectangular_row(
    args: &CreatePatternArgs,
    seed: &[f64; 16],
    dir1: [f64; 3],
    dir2: [f64; 3],
    j: i64,
    out: &mut Vec<[f64; 16]>,
) {
    for i in 0..args.count1 {
        if i == 0 && j == 0 {
            continue;
        }
        let tx = dir1[0] * args.spacing1 * i as f64 + dir2[0] * args.spacing2 * j as f64;
        let ty = dir1[1] * args.spacing1 * i as f64 + dir2[1] * args.spacing2 * j as f64;
        let tz = dir1[2] * args.spacing1 * i as f64 + dir2[2] * args.spacing2 * j as f64;
        let tr = [
            1.0, 0.0, 0.0, tx, 0.0, 1.0, 0.0, ty, 0.0, 0.0, 1.0, tz, 0.0, 0.0, 0.0, 1.0,
        ];
        out.push(mul_mat4(&tr, seed));
    }
}

fn circular_transforms(
    args: &CreatePatternArgs,
    seed: &[f64; 16],
) -> Result<Vec<[f64; 16]>, DomainError> {
    if args.count < 1 {
        return Err(wire_err(
            "pattern count",
            format!("count >= 1, got {}", args.count),
        ));
    }
    let axis = normalize_vec3(args.axis, "axis")?;
    let mut out = Vec::new();
    for i in 1..args.count {
        let theta = (args.angle * i as f64).to_radians();
        let rot = rotation_about_axis(axis, theta);
        out.push(mul_mat4(&rot, seed));
    }
    Ok(out)
}

fn rotation_about_axis(u: [f64; 3], theta: f64) -> [f64; 16] {
    let (c, s, omc) = (theta.cos(), theta.sin(), 1.0 - theta.cos());
    let [x, y, z] = u;
    let r0 = [c + x * x * omc, x * y * omc - z * s, x * z * omc + y * s];
    let r1 = [y * x * omc + z * s, c + y * y * omc, y * z * omc - x * s];
    let r2 = [z * x * omc - y * s, z * y * omc + x * s, c + z * z * omc];
    [
        r0[0], r0[1], r0[2], 0.0, r1[0], r1[1], r1[2], 0.0, r2[0], r2[1], r2[2], 0.0, 0.0, 0.0,
        0.0, 1.0,
    ]
}

#[cfg(test)]
#[path = "wire_patterns_tests.rs"]
mod tests;
