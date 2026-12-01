// SPDX-License-Identifier: GPL-2.0-only
//! Handlers for `assembly.copy`, `assembly.mirror`, `assembly.mirrorIntoPart`, and `assembly.substitute`.

use super::math::{matrix_or_identity, mul_mat4, normalize_vec3, reflection_mat4};
use super::state::{active_assembly, next_occurrence_id};
use crate::{DocumentObserverFactory, decode, encode, file_queries::assembly as query_assembly};
use oblikovati_api::{
    Error,
    types::{DOCUMENT_PART, Matrix},
    wire::*,
};
use oblikovati_model::{
    assembly::AssemblyOccurrenceRecipe,
    feature::derived_part::{DeriveMirrorPlane, DeriveStyle},
    identity::GuidSource,
};
use oblikovati_persistence::{file_access::DocumentFiles, package::DocumentPackage};
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use std::path::Path;

pub(super) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    source: &mut dyn GuidSource,
    version: &str,
    observers: &mut Option<&mut dyn DocumentObserverFactory<Observer = O>>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_ASSEMBLY_COPY => copy_components(files, decode(method, request)?),
        METHOD_ASSEMBLY_MIRROR => mirror_components(files, decode(method, request)?),
        METHOD_ASSEMBLY_MIRROR_INTO_PART => {
            mirror_into_part(files, source, version, observers, decode(method, request)?)
        }
        METHOD_ASSEMBLY_SUBSTITUTE => substitute_components(files, decode(method, request)?),
        _ => Err(Error(format!(
            "unsupported assembly replication method {method:?}"
        ))),
    }
}

fn copy_components<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: CopyComponentsArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_ASSEMBLY_COPY)?;
    let sources = resolve_sources(files, owner, args.sources.as_deref(), METHOD_ASSEMBLY_COPY)?;
    let created = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Copy Component", |snapshot, ids| {
            let rows = snapshot
                .assembly
                .as_mut()
                .ok_or_else(|| Error(format!("document {owner}: expected an assembly")))?;
            let mut out = Vec::with_capacity(sources.len());
            for src in &sources {
                let id = next_occurrence_id(rows, ids)?;
                let mut copy = src.clone();
                copy.session_id = id;
                copy.name = next_instance_name(rows, &src.name);
                copy.relationships.clear();
                rows.push(copy.clone());
                out.push(copy);
            }
            Ok::<Vec<AssemblyOccurrenceRecipe>, Error>(out)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode_new_occurrences(files, owner, &created)
}

fn mirror_components<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: MirrorComponentsArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_ASSEMBLY_MIRROR)?;
    let sources = resolve_sources(
        files,
        owner,
        args.sources.as_deref(),
        METHOD_ASSEMBLY_MIRROR,
    )?;
    let normal = normalize_vec3(args.normal, METHOD_ASSEMBLY_MIRROR, "normal")?;
    let reflect = reflection_mat4(args.origin, normal);
    let created = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Mirror Components", |snapshot, ids| {
            let rows = snapshot
                .assembly
                .as_mut()
                .ok_or_else(|| Error(format!("document {owner}: expected an assembly")))?;
            let mut out = Vec::with_capacity(sources.len());
            for src in &sources {
                let id = next_occurrence_id(rows, ids)?;
                let src_cells = src.placement().map_err(Error)?.cells;
                let reflected = mul_mat4(&reflect, &src_cells);
                let mut mirrored = src.clone();
                mirrored.session_id = id;
                mirrored.name = next_instance_name(rows, &format!("{}-mirror", src.name));
                mirrored.transform = reflected.to_vec();
                mirrored.relationships.clear();
                rows.push(mirrored.clone());
                out.push(mirrored);
            }
            Ok::<Vec<AssemblyOccurrenceRecipe>, Error>(out)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode_new_occurrences(files, owner, &created)
}

fn mirror_into_part<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    source: &mut dyn GuidSource,
    version: &str,
    observers: &mut Option<&mut dyn DocumentObserverFactory<Observer = O>>,
    args: MirrorIntoPartArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_ASSEMBLY_MIRROR_INTO_PART)?;
    let sources = resolve_sources(
        files,
        owner,
        args.sources.as_deref(),
        METHOD_ASSEMBLY_MIRROR_INTO_PART,
    )?;
    let normal = normalize_vec3(args.normal, METHOD_ASSEMBLY_MIRROR_INTO_PART, "normal")?;
    let reflect = reflection_mat4(args.origin, normal);
    let local_mirror = reflection_mat4([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]);

    let mut created_info = Vec::with_capacity(sources.len());
    for src in &sources {
        let Some(comp_name) = src.component_reference() else {
            return Err(Error(format!(
                "{METHOD_ASSEMBLY_MIRROR_INTO_PART}: occurrence {:?} is not file-backed; mirror-into-part needs a source document",
                src.name
            )));
        };
        let target_doc = files.document_reference(owner, comp_name).ok_or_else(|| {
            Error(format!(
                "{METHOD_ASSEMBLY_MIRROR_INTO_PART}: source document {comp_name:?} is not open"
            ))
        })?;
        let is_part = files
            .workspace()
            .session(target_doc)
            .map_err(|cause| Error(cause.to_string()))?
            .snapshot()
            .assembly
            .is_none();
        if !is_part {
            return Err(Error(format!(
                "{METHOD_ASSEMBLY_MIRROR_INTO_PART}: source {comp_name:?} is not a part"
            )));
        }
        let mirror_doc_name = mirror_part_name(comp_name);
        let mirror_path = files
            .path(target_doc)
            .ok()
            .map(|p| {
                let stem = p
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or(&mirror_doc_name);
                let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("obk");
                p.with_file_name(format!("{stem}-mirror.{ext}"))
            })
            .unwrap_or_else(|| Path::new(&mirror_doc_name).to_path_buf());
        let observer = observers
            .as_deref_mut()
            .ok_or_else(|| {
                Error(format!(
                    "{METHOD_ASSEMBLY_MIRROR_INTO_PART}: document creation requires an observer factory"
                ))
            })?
            .create()
            .map_err(Error)?;
        let package = DocumentPackage::empty(DOCUMENT_PART, &mirror_doc_name);
        let registered = files
            .create(&mirror_path, package, observer, version, source)
            .map_err(|cause| Error(cause.to_string()))?;
        let mirror_doc_id = registered.session_id;

        let prepared = {
            let session = files
                .workspace()
                .session(mirror_doc_id)
                .map_err(|cause| Error(cause.to_string()))?;
            crate::derive::prepare_derived_part_definition(
                session.snapshot(),
                crate::derive::DeriveInputs {
                    source_path: comp_name,
                    source_name: comp_name,
                    style: DeriveStyle::SingleSolid,
                    include_bodies: true,
                    include_sketches: false,
                    include_work_geometry: false,
                    include_parameters: false,
                    scale: "1",
                    mirror: true,
                    mirror_plane: DeriveMirrorPlane::YZ,
                    link_face_color: true,
                    link_sketch_format: false,
                    show_all_objects: false,
                    linked: true,
                    model_state: "Primary",
                    design_view: "Primary",
                },
            )?
        };
        files
            .commands(mirror_doc_id)
            .map_err(|cause| Error(cause.to_string()))?
            .run("Derive Mirror Part", |snapshot, ids| {
                prepared.create(snapshot, ids)
            })
            .map_err(|cause| Error(cause.to_string()))?;

        files
            .activate(owner)
            .map_err(|cause| Error(cause.to_string()))?;

        let src_cells = src.placement().map_err(Error)?.cells;
        let placement_cells = mul_mat4(&mul_mat4(&reflect, &src_cells), &local_mirror);
        let placement = Matrix {
            cells: placement_cells,
        };
        let occ_name = format!("{}-mirror", src.name);
        let placed = files
            .place_occurrence_with_grounded(
                owner,
                mirror_doc_id,
                &occ_name,
                placement,
                Some(false),
                |_| Ok(()),
                |snapshot, id| {
                    let record = snapshot
                        .assembly
                        .as_ref()
                        .and_then(|rows| rows.iter().find(|r| r.session_id == id))
                        .ok_or_else(|| format!("occurrence {id}: expected newly placed mirror"))?;
                    query_assembly::occurrence_info(record, None).map_err(|e| e.0)
                },
            )
            .map_err(Error)?;
        created_info.push(placed);
    }
    encode(&NewOccurrencesResult {
        created: Some(created_info),
    })
}

fn substitute_components<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: SubstituteComponentsArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_ASSEMBLY_SUBSTITUTE)?;
    let sources = resolve_sources(
        files,
        owner,
        args.sources.as_deref(),
        METHOD_ASSEMBLY_SUBSTITUTE,
    )?;
    let source_ids: Vec<u64> = sources.iter().map(|s| s.session_id).collect();
    let transform = matrix_or_identity(&args.transform);
    let placed_id = files
        .place_occurrence_with_grounded(
            owner,
            args.document,
            &args.name,
            transform,
            Some(false),
            |_| Ok(()),
            |_, id| Ok(id),
        )
        .map_err(Error)?;
    let substitute_recipe = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Substitute Component", |snapshot, _| {
            let rows = snapshot
                .assembly
                .as_mut()
                .ok_or_else(|| Error(format!("document {owner}: expected an assembly")))?;
            for row in rows.iter_mut() {
                if source_ids.contains(&row.session_id) {
                    row.suppressed = true;
                }
                if row.session_id == placed_id {
                    row.substitute = true;
                }
            }
            rows.iter()
                .find(|r| r.session_id == placed_id)
                .cloned()
                .ok_or_else(|| Error(format!("occurrence {placed_id}: expected substitute")))
        })
        .map_err(|cause| Error(cause.to_string()))?;
    let occurrence = query_assembly::occurrence(files, owner, &substitute_recipe, 0)?;
    encode(&OccurrenceResult { occurrence })
}

fn resolve_sources<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    owner: u64,
    ids: Option<&[u64]>,
    method: &str,
) -> Result<Vec<AssemblyOccurrenceRecipe>, Error> {
    let Some(ids) = ids else {
        return Err(Error(format!(
            "{method}: expected at least one source occurrence"
        )));
    };
    if ids.is_empty() {
        return Err(Error(format!(
            "{method}: expected at least one source occurrence"
        )));
    }
    let session = files
        .workspace()
        .session(owner)
        .map_err(|cause| Error(cause.to_string()))?;
    let rows = session
        .snapshot()
        .assembly
        .as_deref()
        .ok_or_else(|| Error(format!("{method}: document {owner} is not an assembly")))?;
    let mut out = Vec::with_capacity(ids.len());
    for &id in ids {
        let row = rows.iter().find(|r| r.session_id == id).ok_or_else(|| {
            Error(format!(
                "{method}: no occurrence with id {id} in the assembly"
            ))
        })?;
        out.push(row.clone());
    }
    Ok(out)
}

fn next_instance_name(rows: &[AssemblyOccurrenceRecipe], base: &str) -> String {
    let stem = base
        .rsplit_once(':')
        .filter(|(_, suffix)| !suffix.is_empty() && suffix.chars().all(|c| c.is_ascii_digit()))
        .map(|(prefix, _)| prefix)
        .unwrap_or(base);
    let mut index = 1usize;
    loop {
        let candidate = format!("{stem}:{index}");
        if !rows.iter().any(|row| row.name == candidate) {
            return candidate;
        }
        index += 1;
    }
}

fn mirror_part_name(source_name: &str) -> String {
    let path = Path::new(source_name);
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(source_name);
    match path.extension().and_then(|e| e.to_str()) {
        Some(ext) if !ext.is_empty() => format!("{stem}-mirror.{ext}"),
        _ => format!("{stem}-mirror"),
    }
}

fn encode_new_occurrences<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    owner: u64,
    created: &[AssemblyOccurrenceRecipe],
) -> Result<Vec<u8>, Error> {
    let mut out = Vec::with_capacity(created.len());
    for recipe in created {
        out.push(query_assembly::occurrence(files, owner, recipe, 0)?);
    }
    encode(&NewOccurrencesResult { created: Some(out) })
}
