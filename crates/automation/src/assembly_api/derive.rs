// SPDX-License-Identifier: GPL-2.0-only
//! Handlers for `assembly.deriveCreate`, `assembly.shrinkwrapCreate`, `assembly.deriveStatus`,
//! `assembly.deriveUpdate`, and `assembly.deriveBreakLink`.

use super::state::{DeriveEntryMeta, read_derive_meta, write_derive_meta};
use crate::{decode, encode};
use oblikovati_api::{
    Error,
    types::{
        ENVELOPE_NONE, ENVELOPE_PER_PART, ENVELOPE_WHOLE, REMOVE_INTERNAL_PARTS, REMOVE_NONE,
        REMOVE_SMALL_PARTS,
    },
    wire::*,
};
use oblikovati_model::{
    feature::{
        FeatureId,
        derived_part::{DeriveMirrorPlane, DeriveStyle, DerivedPartDefinition},
        work_geometry::WorkGeometryDefinition,
    },
    history::DocumentSnapshot,
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

pub(super) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_ASSEMBLY_DERIVE_CREATE => derive_create(files, decode(method, request)?),
        METHOD_ASSEMBLY_SHRINKWRAP_CREATE => shrinkwrap_create(files, decode(method, request)?),
        METHOD_ASSEMBLY_DERIVE_STATUS => derive_status(files, decode(method, request)?),
        METHOD_ASSEMBLY_DERIVE_UPDATE => derive_update(files, decode(method, request)?),
        METHOD_ASSEMBLY_DERIVE_BREAK_LINK => derive_break_link(files, decode(method, request)?),
        _ => Err(Error(format!(
            "unsupported assembly derive method {method:?}"
        ))),
    }
}

fn derive_create<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: DeriveCreateArgs,
) -> Result<Vec<u8>, Error> {
    let part_id = active_part(files, METHOD_ASSEMBLY_DERIVE_CREATE)?;
    let (source_name, source_rev) =
        resolve_assembly_source(files, args.source, METHOD_ASSEMBLY_DERIVE_CREATE)?;
    create_derive_feature(
        files,
        part_id,
        "Derive Component",
        DeriveEntryMeta {
            source_document: source_name,
            saved_revision: source_rev,
            shrinkwrap: false,
            remove_style: 0,
            min_part_volume: 0.0,
            envelope_style: 0,
            patch_holes: false,
            max_hole_diameter: 0.0,
        },
    )
}

fn shrinkwrap_create<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: ShrinkwrapCreateArgs,
) -> Result<Vec<u8>, Error> {
    let part_id = active_part(files, METHOD_ASSEMBLY_SHRINKWRAP_CREATE)?;
    let (source_name, source_rev) =
        resolve_assembly_source(files, args.source, METHOD_ASSEMBLY_SHRINKWRAP_CREATE)?;
    if args.remove_style != REMOVE_NONE
        && args.remove_style != REMOVE_SMALL_PARTS
        && args.remove_style != REMOVE_INTERNAL_PARTS
    {
        return Err(Error(format!(
            "{METHOD_ASSEMBLY_SHRINKWRAP_CREATE}: unknown shrinkwrap remove style {}",
            args.remove_style.0
        )));
    }
    if args.envelope_style != ENVELOPE_NONE
        && args.envelope_style != ENVELOPE_PER_PART
        && args.envelope_style != ENVELOPE_WHOLE
    {
        return Err(Error(format!(
            "{METHOD_ASSEMBLY_SHRINKWRAP_CREATE}: unknown shrinkwrap envelope style {}",
            args.envelope_style.0
        )));
    }
    create_derive_feature(
        files,
        part_id,
        "Shrinkwrap",
        DeriveEntryMeta {
            source_document: source_name,
            saved_revision: source_rev,
            shrinkwrap: true,
            remove_style: args.remove_style.0,
            min_part_volume: args.min_part_volume,
            envelope_style: args.envelope_style.0,
            patch_holes: args.patch_holes,
            max_hole_diameter: args.max_hole_diameter,
        },
    )
}

fn create_derive_feature<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    part_id: u64,
    label: &str,
    entry: DeriveEntryMeta,
) -> Result<Vec<u8>, Error> {
    let prepared = {
        let session = files
            .workspace()
            .session(part_id)
            .map_err(|cause| Error(cause.to_string()))?;
        crate::derive::prepare_derived_part_definition(
            session.snapshot(),
            crate::derive::DeriveInputs {
                source_path: &entry.source_document,
                source_name: &entry.source_document,
                style: DeriveStyle::SingleSolid,
                include_bodies: true,
                include_sketches: false,
                include_work_geometry: false,
                include_parameters: false,
                scale: "1",
                mirror: false,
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
    let feature_id = files
        .commands(part_id)
        .map_err(|cause| Error(cause.to_string()))?
        .run(label, |snapshot, ids| {
            let id = prepared.create(snapshot, ids)?;
            let mut meta = read_derive_meta(snapshot)?;
            meta.entries.insert(id.0, entry.clone());
            write_derive_meta(snapshot, &meta)?;
            Ok::<FeatureId, Error>(id)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    let session = files
        .workspace()
        .session(part_id)
        .map_err(|cause| Error(cause.to_string()))?;
    encode_feature_detail(session.snapshot(), feature_id)
}

fn derive_status<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    args: DeriveStatusArgs,
) -> Result<Vec<u8>, Error> {
    let part_id = active_part(files, METHOD_ASSEMBLY_DERIVE_STATUS)?;
    let session = files
        .workspace()
        .session(part_id)
        .map_err(|cause| Error(cause.to_string()))?;
    let result = build_derive_status(
        files,
        session.snapshot(),
        args.id,
        METHOD_ASSEMBLY_DERIVE_STATUS,
    )?;
    encode(&result)
}

fn derive_update<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: DeriveStatusArgs,
) -> Result<Vec<u8>, Error> {
    let part_id = active_part(files, METHOD_ASSEMBLY_DERIVE_UPDATE)?;
    let source_doc = {
        let session = files
            .workspace()
            .session(part_id)
            .map_err(|cause| Error(cause.to_string()))?;
        let def = derived_definition(session.snapshot(), args.id, METHOD_ASSEMBLY_DERIVE_UPDATE)?;
        let meta = read_derive_meta(session.snapshot())?;
        meta.entries
            .get(&args.id)
            .map(|e| e.source_document.clone())
            .unwrap_or_else(|| def.source_path().to_string())
    };
    let current_rev = current_source_revision(files, &source_doc);
    files
        .commands(part_id)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Update Derived Component", |snapshot, _| {
            let mut meta = read_derive_meta(snapshot)?;
            let entry = meta
                .entries
                .entry(args.id)
                .or_insert_with(|| DeriveEntryMeta {
                    source_document: source_doc.clone(),
                    ..Default::default()
                });
            entry.saved_revision = current_rev.clone();
            write_derive_meta(snapshot, &meta)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    let session = files
        .workspace()
        .session(part_id)
        .map_err(|cause| Error(cause.to_string()))?;
    let result = build_derive_status(
        files,
        session.snapshot(),
        args.id,
        METHOD_ASSEMBLY_DERIVE_UPDATE,
    )?;
    encode(&result)
}

fn derive_break_link<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: DeriveBreakLinkArgs,
) -> Result<Vec<u8>, Error> {
    let part_id = active_part(files, METHOD_ASSEMBLY_DERIVE_BREAK_LINK)?;
    let updated_def = {
        let session = files
            .workspace()
            .session(part_id)
            .map_err(|cause| Error(cause.to_string()))?;
        let def = derived_definition(
            session.snapshot(),
            args.id,
            METHOD_ASSEMBLY_DERIVE_BREAK_LINK,
        )?;
        let mut recipe = def.recipe();
        recipe.linked = false;
        DerivedPartDefinition::from_recipe(&recipe).map_err(Error)?
    };
    files
        .commands(part_id)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Break Link", |snapshot, _| {
            crate::derive::replace_derived_part(snapshot, FeatureId(args.id), updated_def.clone())
        })
        .map_err(|cause| Error(cause.to_string()))?;
    let session = files
        .workspace()
        .session(part_id)
        .map_err(|cause| Error(cause.to_string()))?;
    encode_feature_detail(session.snapshot(), FeatureId(args.id))
}

fn build_derive_status<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    snapshot: &DocumentSnapshot,
    feature_id: u64,
    method: &str,
) -> Result<DeriveStatusResult, Error> {
    let def = derived_definition(snapshot, feature_id, method)?;
    let meta = read_derive_meta(snapshot)?;
    let entry = meta.entries.get(&feature_id);
    let source_document = entry
        .map(|e| e.source_document.clone())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| def.source_path().to_string());
    let saved_revision = entry.map(|e| e.saved_revision.clone()).unwrap_or_default();
    let current_revision = current_source_revision(files, &source_document);
    let linked = def.linked();
    let out_of_date = linked && !current_revision.is_empty() && current_revision != saved_revision;
    Ok(DeriveStatusResult {
        out_of_date,
        linked,
        source_document,
        saved_revision,
        current_revision,
    })
}

fn derived_definition<'a>(
    snapshot: &'a DocumentSnapshot,
    id: u64,
    method: &str,
) -> Result<&'a DerivedPartDefinition, Error> {
    let feature = snapshot
        .work_geometry
        .get(FeatureId(id))
        .map_err(|cause| Error(format!("{method}: {cause}")))?;
    match feature.definition() {
        WorkGeometryDefinition::DerivedPart(def) => Ok(def.as_ref()),
        other => Err(Error(format!(
            "{method}: feature {id} is a {}, not a derived/shrinkwrap component",
            other.kind()
        ))),
    }
}

fn active_part<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    method: &str,
) -> Result<u64, Error> {
    let id = files
        .workspace()
        .active_document()
        .ok_or_else(|| Error(format!("{method}: expected an active part document")))?;
    let session = files
        .workspace()
        .session(id)
        .map_err(|cause| Error(cause.to_string()))?;
    if session.snapshot().assembly.is_some() || session.snapshot().drawing.is_some() {
        return Err(Error(format!(
            "{method}: active document {id} is not a part"
        )));
    }
    Ok(id)
}

fn resolve_assembly_source<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    source_id: u64,
    method: &str,
) -> Result<(String, String), Error> {
    let session = files
        .workspace()
        .session(source_id)
        .map_err(|cause| Error(format!("{method}: {cause}")))?;
    if session.snapshot().assembly.is_none() {
        return Err(Error(format!(
            "{method}: document {source_id} is not an assembly"
        )));
    }
    let info = files
        .document_info(source_id)
        .map_err(|cause| Error(cause.to_string()))?;
    let name = info.name;
    let rev = format!("gen:{}", session.generation());
    Ok((name, rev))
}

fn current_source_revision<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    source_name: &str,
) -> String {
    if source_name.is_empty() {
        return String::new();
    }
    for &doc_id in files.workspace().documents() {
        if let Ok(info) = files.document_info(doc_id)
            && info.name == source_name
            && let Ok(session) = files.workspace().session(doc_id)
        {
            return format!("gen:{}", session.generation());
        }
    }
    String::new()
}

fn encode_feature_detail(snapshot: &DocumentSnapshot, id: FeatureId) -> Result<Vec<u8>, Error> {
    let feature = snapshot
        .work_geometry
        .get(id)
        .map_err(|cause| Error(cause.to_string()))?;
    let index = snapshot
        .work_geometry
        .features()
        .iter()
        .position(|item| item.id() == id)
        .ok_or_else(|| Error(format!("feature {id:?}: expected a history position")))?;
    let suppressed = snapshot
        .feature_suppressed(id)
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&FeatureDetailResult {
        feature: FeatureDetail {
            feature_info: FeatureInfo {
                id: id.0,
                name: feature.name().into(),
                kind: feature.definition().kind().into(),
                suppressed,
                health: String::new(),
            },
            index: i64::try_from(index).unwrap_or(i64::MAX),
            scalars: crate::feature_lifecycle::feature_scalars(feature, snapshot)?,
            slots: None,
            args: Default::default(),
            inputs: None,
            outputs: None,
        },
    })
}
