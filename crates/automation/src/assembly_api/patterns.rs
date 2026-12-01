// SPDX-License-Identifier: GPL-2.0-only
//! Handlers for `assembly.pattern*` persistent occurrence-pattern APIs.

use super::math::{
    matrix_or_identity, mul_mat4, normalize_vec3, rotation_about_axis_mat4, translation_mat4,
};
use super::state::{
    StoredPattern, StoredPatternElement, active_assembly, locate_occurrence, next_occurrence_id,
    read_state, write_state,
};
use crate::{decode, encode, file_queries::assembly as query_assembly};
use oblikovati_api::{Error, wire::*};
use oblikovati_model::assembly::AssemblyOccurrenceRecipe;
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

pub(super) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_ASSEMBLY_PATTERN_CREATE => pattern_create(files, decode(method, request)?),
        METHOD_ASSEMBLY_PATTERN_LIST => pattern_list(files),
        METHOD_ASSEMBLY_PATTERN_DELETE => pattern_delete(files, decode(method, request)?),
        METHOD_ASSEMBLY_PATTERN_SET_SUPPRESSED => {
            pattern_set_suppressed(files, decode(method, request)?)
        }
        METHOD_ASSEMBLY_PATTERN_ELEMENT_SUPPRESS => {
            pattern_element_set_suppressed(files, decode(method, request)?)
        }
        METHOD_ASSEMBLY_PATTERN_ELEMENT_REPOSITION => {
            pattern_element_reposition(files, decode(method, request)?)
        }
        _ => Err(Error(format!(
            "unsupported assembly pattern method {method:?}"
        ))),
    }
}

fn pattern_create<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: CreatePatternArgs,
) -> Result<Vec<u8>, Error> {
    let (owner, _, seed) = locate_occurrence(files, args.seed, METHOD_ASSEMBLY_PATTERN_CREATE)?;
    let seed_placement = seed.placement().map_err(Error)?.cells;
    let transforms = compute_pattern_transforms(&args, &seed_placement)?;
    let (pattern, created_recipes) = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Pattern Components", |snapshot, ids| {
            let mut state = read_state(snapshot)?;
            let rows = snapshot
                .assembly
                .as_mut()
                .ok_or_else(|| Error(format!("document {owner}: expected an assembly")))?;
            let pattern_id = state.next_pattern_id;
            state.next_pattern_id = pattern_id.saturating_add(1);
            let name = format!("Pattern{}", state.patterns.len() + 1);
            let mut elements = vec![StoredPatternElement {
                index: 0,
                occurrence_id: seed.session_id,
                suppressed: seed.suppressed,
                repositioned: false,
            }];
            let mut created = Vec::with_capacity(transforms.len());
            for (idx, cells) in transforms.into_iter().enumerate() {
                let occ_id = next_occurrence_id(rows, ids)?;
                let occ_name = format!("{}:{}", seed.name, idx + 2);
                let recipe = AssemblyOccurrenceRecipe {
                    session_id: occ_id,
                    name: occ_name,
                    component: seed.component.clone(),
                    transform: cells.to_vec(),
                    virtual_: seed.virtual_,
                    virtual_part_number: seed.virtual_part_number.clone(),
                    virtual_description: seed.virtual_description.clone(),
                    virtual_structure: seed.virtual_structure.clone(),
                    bom_structure: seed.bom_structure.clone(),
                    ..Default::default()
                };
                rows.push(recipe.clone());
                created.push(recipe);
                elements.push(StoredPatternElement {
                    index: i64::try_from(idx + 1).unwrap_or(i64::MAX),
                    occurrence_id: occ_id,
                    suppressed: false,
                    repositioned: false,
                });
            }
            let stored = StoredPattern {
                id: pattern_id,
                name,
                kind: args.kind.clone(),
                seed_id: seed.session_id,
                elements,
            };
            state.patterns.push(stored.clone());
            write_state(snapshot, &state)?;
            Ok::<(StoredPattern, Vec<AssemblyOccurrenceRecipe>), Error>((stored, created))
        })
        .map_err(|cause| Error(cause.to_string()))?;
    let mut created_info = Vec::with_capacity(created_recipes.len());
    for recipe in &created_recipes {
        created_info.push(query_assembly::occurrence(files, owner, recipe, 0)?);
    }
    encode(&CreatePatternResult {
        pattern: pattern_info(&pattern),
        created: Some(created_info),
    })
}

fn compute_pattern_transforms(
    args: &CreatePatternArgs,
    seed: &[f64; 16],
) -> Result<Vec<[f64; 16]>, Error> {
    match args.kind.as_str() {
        "circular" => {
            let axis = normalize_vec3(args.axis, METHOD_ASSEMBLY_PATTERN_CREATE, "axis")?;
            if args.count < 1 {
                return Err(Error(format!(
                    "{METHOD_ASSEMBLY_PATTERN_CREATE}: count {} must be >= 1",
                    args.count
                )));
            }
            let count = usize::try_from(args.count).map_err(|_| {
                Error(format!(
                    "{METHOD_ASSEMBLY_PATTERN_CREATE}: invalid count {}",
                    args.count
                ))
            })?;
            let mut out = Vec::with_capacity(count.saturating_sub(1));
            for i in 1..count {
                let rot = rotation_about_axis_mat4(args.origin, axis, args.angle * (i as f64));
                out.push(mul_mat4(&rot, seed));
            }
            Ok(out)
        }
        "rectangular" => {
            let d1 = normalize_vec3(
                args.direction1,
                METHOD_ASSEMBLY_PATTERN_CREATE,
                "direction1",
            )?;
            let d2 = normalize_vec3(
                args.direction2,
                METHOD_ASSEMBLY_PATTERN_CREATE,
                "direction2",
            )?;
            if args.count1 < 1 || args.count2 < 1 {
                return Err(Error(format!(
                    "{METHOD_ASSEMBLY_PATTERN_CREATE}: counts {}x{} must be >= 1",
                    args.count1, args.count2
                )));
            }
            let c1 = usize::try_from(args.count1).map_err(|_| {
                Error(format!(
                    "{METHOD_ASSEMBLY_PATTERN_CREATE}: invalid count1 {}",
                    args.count1
                ))
            })?;
            let c2 = usize::try_from(args.count2).map_err(|_| {
                Error(format!(
                    "{METHOD_ASSEMBLY_PATTERN_CREATE}: invalid count2 {}",
                    args.count2
                ))
            })?;
            let mut out = Vec::with_capacity((c1 * c2).saturating_sub(1));
            for j in 0..c2 {
                for i in 0..c1 {
                    if i == 0 && j == 0 {
                        continue;
                    }
                    let dx =
                        d1[0] * args.spacing1 * (i as f64) + d2[0] * args.spacing2 * (j as f64);
                    let dy =
                        d1[1] * args.spacing1 * (i as f64) + d2[1] * args.spacing2 * (j as f64);
                    let dz =
                        d1[2] * args.spacing1 * (i as f64) + d2[2] * args.spacing2 * (j as f64);
                    let tr = translation_mat4(dx, dy, dz);
                    out.push(mul_mat4(&tr, seed));
                }
            }
            Ok(out)
        }
        _ => Err(Error(format!(
            "{METHOD_ASSEMBLY_PATTERN_CREATE}: unknown pattern kind {:?} (want circular/rectangular)",
            args.kind
        ))),
    }
}

fn pattern_list<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_ASSEMBLY_PATTERN_LIST)?;
    let session = files
        .workspace()
        .session(owner)
        .map_err(|cause| Error(cause.to_string()))?;
    let state = read_state(session.snapshot())?;
    let patterns = state.patterns.iter().map(pattern_info).collect();
    encode(&PatternListResult {
        patterns: Some(patterns),
    })
}

fn pattern_delete<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: DeletePatternArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_ASSEMBLY_PATTERN_DELETE)?;
    files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Delete Pattern", |snapshot, _| {
            let mut state = read_state(snapshot)?;
            let pos = state
                .patterns
                .iter()
                .position(|p| p.id == args.pattern)
                .ok_or_else(|| {
                    Error(format!(
                        "{METHOD_ASSEMBLY_PATTERN_DELETE}: no pattern with id {}",
                        args.pattern
                    ))
                })?;
            let removed = state.patterns.remove(pos);
            let generated_ids: Vec<u64> = removed
                .elements
                .iter()
                .filter(|e| e.index > 0)
                .map(|e| e.occurrence_id)
                .collect();
            if let Some(rows) = snapshot.assembly.as_mut() {
                rows.retain(|row| !generated_ids.contains(&row.session_id));
            }
            write_state(snapshot, &state)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&DeletePatternResult {
        deleted: args.pattern,
    })
}

fn pattern_set_suppressed<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: SetPatternSuppressedArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_ASSEMBLY_PATTERN_SET_SUPPRESSED)?;
    let updated = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Suppress Pattern", |snapshot, _| {
            let mut state = read_state(snapshot)?;
            let pat = state
                .patterns
                .iter_mut()
                .find(|p| p.id == args.pattern)
                .ok_or_else(|| {
                    Error(format!(
                        "{METHOD_ASSEMBLY_PATTERN_SET_SUPPRESSED}: no pattern with id {}",
                        args.pattern
                    ))
                })?;
            let occ_ids: Vec<u64> = pat.elements.iter().map(|e| e.occurrence_id).collect();
            for elem in &mut pat.elements {
                elem.suppressed = args.suppressed;
            }
            let result = pat.clone();
            if let Some(rows) = snapshot.assembly.as_mut() {
                for row in rows.iter_mut() {
                    if occ_ids.contains(&row.session_id) {
                        row.suppressed = args.suppressed;
                    }
                }
            }
            write_state(snapshot, &state)?;
            Ok::<StoredPattern, Error>(result)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&pattern_info(&updated))
}

fn pattern_element_set_suppressed<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &mut FileWorkspace<O, W, F>,
    args: SetPatternElementSuppressedArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_ASSEMBLY_PATTERN_ELEMENT_SUPPRESS)?;
    let updated = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Suppress Pattern Element", |snapshot, _| {
            let mut state = read_state(snapshot)?;
            let pat = state
                .patterns
                .iter_mut()
                .find(|p| p.id == args.pattern)
                .ok_or_else(|| {
                    Error(format!(
                        "{METHOD_ASSEMBLY_PATTERN_ELEMENT_SUPPRESS}: no pattern with id {}",
                        args.pattern
                    ))
                })?;
            let elem = pat
                .elements
                .iter_mut()
                .find(|e| e.index == args.element)
                .ok_or_else(|| {
                    Error(format!(
                        "{METHOD_ASSEMBLY_PATTERN_ELEMENT_SUPPRESS}: element {} out of range",
                        args.element
                    ))
                })?;
            elem.suppressed = args.suppressed;
            let target_occ = elem.occurrence_id;
            let result = pat.clone();
            if let Some(rows) = snapshot.assembly.as_mut()
                && let Some(row) = rows.iter_mut().find(|r| r.session_id == target_occ)
            {
                row.suppressed = args.suppressed;
            }
            write_state(snapshot, &state)?;
            Ok::<StoredPattern, Error>(result)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&pattern_info(&updated))
}

fn pattern_element_reposition<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: RepositionPatternElementArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_ASSEMBLY_PATTERN_ELEMENT_REPOSITION)?;
    let transform = matrix_or_identity(&args.transform);
    let updated = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Reposition Pattern Element", |snapshot, _| {
            let mut state = read_state(snapshot)?;
            let pat = state
                .patterns
                .iter_mut()
                .find(|p| p.id == args.pattern)
                .ok_or_else(|| {
                    Error(format!(
                        "{METHOD_ASSEMBLY_PATTERN_ELEMENT_REPOSITION}: no pattern with id {}",
                        args.pattern
                    ))
                })?;
            let elem = pat
                .elements
                .iter_mut()
                .find(|e| e.index == args.element)
                .ok_or_else(|| {
                    Error(format!(
                        "{METHOD_ASSEMBLY_PATTERN_ELEMENT_REPOSITION}: element {} out of range",
                        args.element
                    ))
                })?;
            elem.repositioned = true;
            let target_occ = elem.occurrence_id;
            let result = pat.clone();
            if let Some(rows) = snapshot.assembly.as_mut()
                && let Some(row) = rows.iter_mut().find(|r| r.session_id == target_occ)
            {
                row.transform = transform.cells.to_vec();
            }
            write_state(snapshot, &state)?;
            Ok::<StoredPattern, Error>(result)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&pattern_info(&updated))
}

fn pattern_info(pat: &StoredPattern) -> PatternInfo {
    let all_suppressed =
        !pat.elements.is_empty() && pat.elements.iter().all(|elem| elem.suppressed);
    let any_suppressed = pat.elements.iter().any(|elem| elem.suppressed);
    let suppression = if all_suppressed {
        "all"
    } else if any_suppressed {
        "some"
    } else {
        "none"
    };
    PatternInfo {
        id: pat.id,
        name: pat.name.clone(),
        kind: pat.kind.clone(),
        suppression: suppression.into(),
        elements: Some(
            pat.elements
                .iter()
                .map(|elem| PatternElementInfo {
                    index: elem.index,
                    suppressed: elem.suppressed,
                    repositioned: elem.repositioned,
                })
                .collect(),
        ),
    }
}
