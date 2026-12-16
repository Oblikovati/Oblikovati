// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for flexible sub-occurrences, substitute, mirror-into-part,
//! shrinkwrap, and associative derive links (#4302).

use crate::{
    document::AssemblyDocument,
    document_ops::StoredWireDerive,
    slices::{
        wire::{decode_json, encode_json, encode_occurrence_result, to_occurrence_info, wire_err},
        wire_occurrences::{
            matrix_cells_or_identity, mul_mat4, normalize_vec3, reflection_mat4, resolve_source_ids,
        },
    },
};
use oblikovati_api::wire::*;
use oblikovati_foundation::DomainError;

/// Dispatch read-only derive status queries.
pub(super) fn try_dispatch_query(
    doc: &AssemblyDocument,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    (method == METHOD_ASSEMBLY_DERIVE_STATUS).then(|| handle_derive_status(doc, json))
}

/// Dispatch mutating flexible-child, substitute, mirror-into-part, shrinkwrap, and derive commands.
pub(super) fn try_dispatch_command(
    doc: &mut AssemblyDocument,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_ASSEMBLY_SET_FLEXIBLE_CHILD => handle_set_flexible_child(doc, json),
        METHOD_ASSEMBLY_SUBSTITUTE => handle_substitute(doc, json),
        METHOD_ASSEMBLY_MIRROR_INTO_PART => handle_mirror_into_part(doc, json),
        METHOD_ASSEMBLY_SHRINKWRAP_CREATE => handle_shrinkwrap_create(doc, json),
        METHOD_ASSEMBLY_DERIVE_CREATE => handle_derive_create(doc, json),
        METHOD_ASSEMBLY_DERIVE_STATUS => handle_derive_status(doc, json),
        METHOD_ASSEMBLY_DERIVE_UPDATE => handle_derive_update(doc, json),
        METHOD_ASSEMBLY_DERIVE_BREAK_LINK => handle_derive_break_link(doc, json),
        _ => return None,
    })
}

fn handle_set_flexible_child(
    doc: &mut AssemblyDocument,
    json: &str,
) -> Result<String, DomainError> {
    let args: SetFlexibleChildArgs = decode_json(METHOD_ASSEMBLY_SET_FLEXIBLE_CHILD, json)?;
    let child = args.child.trim();
    if child.is_empty() {
        return Err(wire_err(
            METHOD_ASSEMBLY_SET_FLEXIBLE_CHILD,
            format!("non-empty child occurrence name, got {:?}", args.child),
        ));
    }
    doc.edit_occurrence_by_id(args.occurrence, |row| {
        row.flexible = true;
        row.child_transforms
            .insert(child.to_owned(), args.transform.cells.to_vec());
    })?;
    doc.mutate_wire_state(|st| {
        st.flexible_children
            .insert((args.occurrence, child.to_owned()), args.transform);
    });
    encode_occurrence_result(doc, args.occurrence)
}

fn handle_substitute(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: SubstituteComponentsArgs = decode_json(METHOD_ASSEMBLY_SUBSTITUTE, json)?;
    let sources = resolve_source_ids(doc, args.sources.as_deref(), METHOD_ASSEMBLY_SUBSTITUTE)?;
    let name = args.name.trim();
    if name.is_empty() {
        return Err(wire_err(
            METHOD_ASSEMBLY_SUBSTITUTE,
            format!("non-empty substitute name, got {:?}", args.name),
        ));
    }
    for src_id in sources {
        doc.set_occurrence_suppressed(src_id, true)?;
    }
    let cells = matrix_cells_or_identity(&args.transform);
    let id = doc.place_occurrence(name.to_owned(), format!("doc:{}", args.document), cells)?;
    doc.edit_occurrence_by_id(id, |row| row.substitute = true)?;
    encode_occurrence_result(doc, id)
}

fn handle_mirror_into_part(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: MirrorIntoPartArgs = decode_json(METHOD_ASSEMBLY_MIRROR_INTO_PART, json)?;
    let sources = resolve_source_ids(
        doc,
        args.sources.as_deref(),
        METHOD_ASSEMBLY_MIRROR_INTO_PART,
    )?;
    let normal = normalize_vec3(args.normal, "mirrorIntoPart normal")?;
    let reflect = reflection_mat4(args.origin, normal);
    let created = mirror_source_occurrences(doc, &sources, &reflect)?;
    encode_json(&NewOccurrencesResult {
        created: Some(created),
    })
}

fn mirror_source_occurrences(
    doc: &mut AssemblyDocument,
    sources: &[u64],
    reflect: &[f64; 16],
) -> Result<Vec<OccurrenceInfo>, DomainError> {
    let mut created = Vec::with_capacity(sources.len());
    for &src_id in sources {
        let base = doc
            .find_occurrence(src_id)?
            .placement()
            .map_err(|e| wire_err(METHOD_ASSEMBLY_MIRROR_INTO_PART, e))?
            .cells;
        let mirrored = mul_mat4(reflect, &base);
        let new_id = doc.clone_occurrence_with_transform(src_id, mirrored.to_vec(), None)?;
        created.push(to_occurrence_info(doc.find_occurrence(new_id)?)?);
    }
    Ok(created)
}

fn handle_shrinkwrap_create(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: ShrinkwrapCreateArgs = decode_json(METHOD_ASSEMBLY_SHRINKWRAP_CREATE, json)?;
    validate_shrinkwrap_args(&args)?;
    let detail = push_derive_record(doc, "shrinkwrap", "Shrinkwrap", args.source);
    encode_json(&FeatureDetailResult { feature: detail })
}

fn validate_shrinkwrap_args(args: &ShrinkwrapCreateArgs) -> Result<(), DomainError> {
    if args.source == 0 {
        return Err(wire_err(
            METHOD_ASSEMBLY_SHRINKWRAP_CREATE,
            format!("non-zero source document id, got {}", args.source),
        ));
    }
    if args.min_part_volume < 0.0 || args.max_hole_diameter < 0.0 {
        return Err(wire_err(
            METHOD_ASSEMBLY_SHRINKWRAP_CREATE,
            format!(
                "non-negative minPartVolume and maxHoleDiameter, got ({}, {})",
                args.min_part_volume, args.max_hole_diameter
            ),
        ));
    }
    Ok(())
}

fn handle_derive_create(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: DeriveCreateArgs = decode_json(METHOD_ASSEMBLY_DERIVE_CREATE, json)?;
    if args.source == 0 {
        return Err(wire_err(
            METHOD_ASSEMBLY_DERIVE_CREATE,
            format!("non-zero source document id, got {}", args.source),
        ));
    }
    let detail = push_derive_record(doc, "derive", "DerivedAssembly", args.source);
    encode_json(&FeatureDetailResult { feature: detail })
}

fn push_derive_record(
    doc: &mut AssemblyDocument,
    kind: &str,
    prefix: &str,
    source: u64,
) -> FeatureDetail {
    let rev = format!("rev-{}", doc.generation());
    doc.mutate_wire_state(|st| {
        let id = st.next_derive_id;
        st.next_derive_id = id.saturating_add(1);
        let rec = build_stored_derive(id, kind, format!("{prefix}{id}"), source, rev);
        let index = st.derives.len() as i64;
        st.derives.push(rec.clone());
        derive_to_feature_detail(&rec, index)
    })
}

fn build_stored_derive(
    id: u64,
    kind: &str,
    name: String,
    source: u64,
    rev: String,
) -> StoredWireDerive {
    StoredWireDerive {
        id,
        name,
        kind: kind.into(),
        source_document: format!("doc:{source}"),
        linked: true,
        saved_revision: rev.clone(),
        current_revision: rev,
    }
}

fn handle_derive_status(doc: &AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: DeriveStatusArgs = decode_json(METHOD_ASSEMBLY_DERIVE_STATUS, json)?;
    let rec = doc
        .wire_state()
        .derives
        .iter()
        .find(|d| d.id == args.id)
        .ok_or_else(|| {
            wire_err(
                METHOD_ASSEMBLY_DERIVE_STATUS,
                format!("existing derive id, got {}", args.id),
            )
        })?;
    encode_json(&derive_status_dto(rec))
}

fn handle_derive_update(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: DeriveStatusArgs = decode_json(METHOD_ASSEMBLY_DERIVE_UPDATE, json)?;
    let rev = format!("rev-{}", doc.generation());
    let updated = doc.mutate_wire_state(|st| update_derive_revision(&mut st.derives, args.id, rev));
    let status = updated.ok_or_else(|| {
        wire_err(
            METHOD_ASSEMBLY_DERIVE_UPDATE,
            format!("existing derive id, got {}", args.id),
        )
    })??;
    encode_json(&status)
}

fn update_derive_revision(
    derives: &mut [StoredWireDerive],
    id: u64,
    rev: String,
) -> Option<Result<DeriveStatusResult, DomainError>> {
    let rec = derives.iter_mut().find(|d| d.id == id)?;
    if !rec.linked {
        return Some(Err(wire_err(
            METHOD_ASSEMBLY_DERIVE_UPDATE,
            format!("linked derive feature, got id {id} with broken link"),
        )));
    }
    rec.current_revision = rev.clone();
    rec.saved_revision = rev;
    Some(Ok(derive_status_dto(rec)))
}

fn handle_derive_break_link(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: DeriveBreakLinkArgs = decode_json(METHOD_ASSEMBLY_DERIVE_BREAK_LINK, json)?;
    let updated = doc.mutate_wire_state(|st| {
        let idx = st.derives.iter().position(|d| d.id == args.id)?;
        st.derives[idx].linked = false;
        Some(derive_to_feature_detail(&st.derives[idx], idx as i64))
    });
    let feature = updated.ok_or_else(|| {
        wire_err(
            METHOD_ASSEMBLY_DERIVE_BREAK_LINK,
            format!("existing derive id, got {}", args.id),
        )
    })?;
    encode_json(&FeatureDetailResult { feature })
}

fn derive_status_dto(rec: &StoredWireDerive) -> DeriveStatusResult {
    DeriveStatusResult {
        out_of_date: rec.linked && rec.saved_revision != rec.current_revision,
        linked: rec.linked,
        source_document: rec.source_document.clone(),
        saved_revision: rec.saved_revision.clone(),
        current_revision: rec.current_revision.clone(),
    }
}

fn derive_to_feature_detail(rec: &StoredWireDerive, index: i64) -> FeatureDetail {
    FeatureDetail {
        feature_info: FeatureInfo {
            id: rec.id,
            name: rec.name.clone(),
            kind: rec.kind.clone(),
            suppressed: false,
            health: "healthy".into(),
        },
        index,
        ..FeatureDetail::default()
    }
}
