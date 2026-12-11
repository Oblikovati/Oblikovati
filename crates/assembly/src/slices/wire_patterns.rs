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
        _ => return None,
    })
}

fn handle_pattern_create(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: CreatePatternArgs = decode_json(METHOD_ASSEMBLY_PATTERN_CREATE, json)?;
    let seed = doc.find_occurrence(args.seed)?.clone();
    let base = seed.placement().map_err(|e| wire_err("pattern", e))?.cells;
    let transforms = compute_pattern_transforms(&args, &base)?;
    let mut elements = vec![PatternElementInfo {
        index: 0,
        suppressed: seed.suppressed,
        repositioned: false,
    }];
    let mut elem_occs = vec![seed.session_id];
    let mut created = Vec::with_capacity(transforms.len());
    for (idx, cells) in transforms.into_iter().enumerate() {
        let occ_id = doc.clone_occurrence_with_transform(
            args.seed,
            cells.to_vec(),
            Some(format!("{}:{}", seed.name, idx + 2)),
        )?;
        elements.push(PatternElementInfo {
            index: (idx + 1) as i64,
            suppressed: false,
            repositioned: false,
        });
        elem_occs.push(occ_id);
        created.push(to_occurrence_info(doc.find_occurrence(occ_id)?)?);
    }
    let pattern = doc.mutate_wire_state(|st| {
        let id = st.next_pattern_id;
        st.next_pattern_id = id.saturating_add(1);
        let info = PatternInfo {
            id,
            name: format!("Pattern{}", st.patterns.len() + 1),
            kind: args.kind.clone(),
            suppression: "none".into(),
            elements: Some(elements),
        };
        st.patterns.push(StoredWirePattern {
            info: info.clone(),
            element_occurrences: elem_occs,
        });
        info
    });
    encode_json(&CreatePatternResult {
        pattern,
        created: Some(created),
    })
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
    let occ_ids: Vec<u64> = doc
        .wire_state()
        .patterns
        .iter()
        .find(|p| p.info.id == args.pattern)
        .map(|p| p.element_occurrences.clone())
        .ok_or_else(|| {
            wire_err(
                METHOD_ASSEMBLY_PATTERN_SET_SUPPRESSED,
                "existing pattern id",
            )
        })?;
    for id in occ_ids {
        let _ = doc.set_occurrence_suppressed(id, args.suppressed);
    }
    let updated = doc.mutate_wire_state(|st| {
        let pat = st.patterns.iter_mut().find(|p| p.info.id == args.pattern)?;
        if let Some(elems) = pat.info.elements.as_mut() {
            for e in elems {
                e.suppressed = args.suppressed;
            }
        }
        pat.info.suppression = if args.suppressed { "all" } else { "none" }.into();
        Some(pat.info.clone())
    });
    encode_json(&updated.expect("checked pattern"))
}

fn handle_pattern_element_suppress(
    doc: &mut AssemblyDocument,
    json: &str,
) -> Result<String, DomainError> {
    let args: SetPatternElementSuppressedArgs =
        decode_json(METHOD_ASSEMBLY_PATTERN_ELEMENT_SUPPRESS, json)?;
    let el_idx = usize::try_from(args.element).map_err(|_| {
        wire_err(
            METHOD_ASSEMBLY_PATTERN_ELEMENT_SUPPRESS,
            "non-negative element",
        )
    })?;
    let occ_id = doc
        .wire_state()
        .patterns
        .iter()
        .find(|p| p.info.id == args.pattern)
        .and_then(|p| p.element_occurrences.get(el_idx).copied())
        .ok_or_else(|| {
            wire_err(
                METHOD_ASSEMBLY_PATTERN_ELEMENT_SUPPRESS,
                "valid pattern element",
            )
        })?;
    doc.set_occurrence_suppressed(occ_id, args.suppressed)?;
    let updated = doc.mutate_wire_state(|st| {
        let pat = st.patterns.iter_mut().find(|p| p.info.id == args.pattern)?;
        if let Some(elems) = pat.info.elements.as_mut() {
            if let Some(el) = elems.iter_mut().find(|e| e.index == args.element) {
                el.suppressed = args.suppressed;
            }
            pat.info.suppression = if elems.iter().all(|e| e.suppressed) {
                "all"
            } else if elems.iter().any(|e| e.suppressed) {
                "some"
            } else {
                "none"
            }
            .into();
        }
        Some(pat.info.clone())
    });
    encode_json(&updated.expect("checked pattern"))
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
        return Err(wire_err("pattern count", "count1 >= 1 and count2 >= 1"));
    }
    let dir1 = normalize_vec3(args.direction1, "direction1")?;
    let dir2 = if args.count2 > 1 {
        normalize_vec3(args.direction2, "direction2")?
    } else {
        [0.0, 1.0, 0.0]
    };
    let mut out = Vec::new();
    for j in 0..args.count2 {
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
    Ok(out)
}

fn circular_transforms(
    args: &CreatePatternArgs,
    seed: &[f64; 16],
) -> Result<Vec<[f64; 16]>, DomainError> {
    if args.count < 1 {
        return Err(wire_err("pattern count", "count >= 1"));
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
    let (c, s) = (theta.cos(), theta.sin());
    let omc = 1.0 - c;
    let [x, y, z] = u;
    [
        c + x * x * omc,
        x * y * omc - z * s,
        x * z * omc + y * s,
        0.0,
        y * x * omc + z * s,
        c + y * y * omc,
        y * z * omc - x * s,
        0.0,
        z * x * omc - y * s,
        z * y * omc + x * s,
        c + z * z * omc,
        0.0,
        0.0,
        0.0,
        0.0,
        1.0,
    ]
}
