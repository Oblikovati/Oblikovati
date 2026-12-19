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
use oblikovati_api::{
    types::{
        ENVELOPE_NONE, ENVELOPE_PER_PART, ENVELOPE_WHOLE, REMOVE_INTERNAL_PARTS, REMOVE_NONE,
        REMOVE_SMALL_PARTS, ShrinkwrapEnvelopeStyle, ShrinkwrapRemoveStyle,
    },
    wire::*,
};
use oblikovati_foundation::DomainError;
use std::collections::BTreeMap;

struct DeriveSpec<'a> {
    kind: &'a str,
    prefix: &'a str,
    source: u64,
    rev: String,
    remove_style: i64,
    min_part_volume: f64,
    envelope_style: i64,
    patch_holes: bool,
    max_hole_diameter: f64,
}

/// Dispatch read-only derive status queries with optional external source document revisions.
pub(super) fn try_dispatch_query_with_sources(
    doc: &AssemblyDocument,
    active_doc_id: Option<u64>,
    sources: Option<&BTreeMap<u64, String>>,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    (method == METHOD_ASSEMBLY_DERIVE_STATUS)
        .then(|| handle_derive_status(doc, active_doc_id, sources, json))
}

/// Dispatch mutating flexible-child, substitute, mirror-into-part, shrinkwrap, and derive commands.
pub(super) fn try_dispatch_command_with_sources(
    doc: &mut AssemblyDocument,
    active_doc_id: Option<u64>,
    sources: Option<&BTreeMap<u64, String>>,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_ASSEMBLY_SET_FLEXIBLE_CHILD => handle_set_flexible_child(doc, json),
        METHOD_ASSEMBLY_SUBSTITUTE => handle_substitute(doc, json),
        METHOD_ASSEMBLY_MIRROR_INTO_PART => handle_mirror_into_part(doc, json),
        METHOD_ASSEMBLY_SHRINKWRAP_CREATE => {
            handle_shrinkwrap_create(doc, active_doc_id, sources, json)
        }
        METHOD_ASSEMBLY_DERIVE_CREATE => handle_derive_create(doc, active_doc_id, sources, json),
        METHOD_ASSEMBLY_DERIVE_STATUS => handle_derive_status(doc, active_doc_id, sources, json),
        METHOD_ASSEMBLY_DERIVE_UPDATE => handle_derive_update(doc, active_doc_id, sources, json),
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

fn handle_shrinkwrap_create(
    doc: &mut AssemblyDocument,
    active_doc_id: Option<u64>,
    sources: Option<&BTreeMap<u64, String>>,
    json: &str,
) -> Result<String, DomainError> {
    let args: ShrinkwrapCreateArgs = decode_json(METHOD_ASSEMBLY_SHRINKWRAP_CREATE, json)?;
    validate_shrinkwrap_args(&args)?;
    let rev = resolve_source_rev(doc, sources, args.source, METHOD_ASSEMBLY_SHRINKWRAP_CREATE)?;
    let detail = push_derive_record(
        doc,
        active_doc_id,
        DeriveSpec {
            kind: "shrinkwrap",
            prefix: "Shrinkwrap",
            source: args.source,
            rev,
            remove_style: i64::from(args.remove_style.0),
            min_part_volume: args.min_part_volume,
            envelope_style: i64::from(args.envelope_style.0),
            patch_holes: args.patch_holes,
            max_hole_diameter: args.max_hole_diameter,
        },
    );
    encode_json(&FeatureDetailResult { feature: detail })
}

fn validate_shrinkwrap_args(args: &ShrinkwrapCreateArgs) -> Result<(), DomainError> {
    require_source_document(METHOD_ASSEMBLY_SHRINKWRAP_CREATE, args.source)?;
    validate_remove_style(args.remove_style)?;
    validate_envelope_style(args.envelope_style)?;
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

fn validate_remove_style(style: ShrinkwrapRemoveStyle) -> Result<(), DomainError> {
    if matches!(
        style,
        REMOVE_NONE | REMOVE_SMALL_PARTS | REMOVE_INTERNAL_PARTS
    ) {
        return Ok(());
    }
    Err(wire_err(
        METHOD_ASSEMBLY_SHRINKWRAP_CREATE,
        format!("valid shrinkwrap removeStyle, got {}", style.0),
    ))
}

fn validate_envelope_style(style: ShrinkwrapEnvelopeStyle) -> Result<(), DomainError> {
    if matches!(style, ENVELOPE_NONE | ENVELOPE_PER_PART | ENVELOPE_WHOLE) {
        return Ok(());
    }
    Err(wire_err(
        METHOD_ASSEMBLY_SHRINKWRAP_CREATE,
        format!("valid shrinkwrap envelopeStyle, got {}", style.0),
    ))
}

fn handle_derive_create(
    doc: &mut AssemblyDocument,
    active_doc_id: Option<u64>,
    sources: Option<&BTreeMap<u64, String>>,
    json: &str,
) -> Result<String, DomainError> {
    let args: DeriveCreateArgs = decode_json(METHOD_ASSEMBLY_DERIVE_CREATE, json)?;
    require_source_document(METHOD_ASSEMBLY_DERIVE_CREATE, args.source)?;
    let rev = resolve_source_rev(doc, sources, args.source, METHOD_ASSEMBLY_DERIVE_CREATE)?;
    let detail = push_derive_record(doc, active_doc_id, derived_assembly_spec(args.source, rev));
    encode_json(&FeatureDetailResult { feature: detail })
}

/// A plain derived-assembly record: no shrinkwrap removal, envelope or hole patching.
fn derived_assembly_spec(source: u64, rev: String) -> DeriveSpec<'static> {
    DeriveSpec {
        kind: "derive",
        prefix: "DerivedAssembly",
        source,
        rev,
        remove_style: 0,
        min_part_volume: 0.0,
        envelope_style: 0,
        patch_holes: false,
        max_hole_diameter: 0.0,
    }
}

fn require_source_document(method: &str, source: u64) -> Result<(), DomainError> {
    if source == 0 {
        return Err(wire_err(
            method,
            format!("non-zero source document id, got {source}"),
        ));
    }
    Ok(())
}

fn resolve_source_rev(
    doc: &AssemblyDocument,
    sources: Option<&BTreeMap<u64, String>>,
    source_id: u64,
    method: &str,
) -> Result<String, DomainError> {
    let Some(map) = sources else {
        return Ok(format!("rev-{}", doc.generation()));
    };
    map.get(&source_id).cloned().ok_or_else(|| {
        wire_err(
            method,
            format!("existing source assembly document id, got {source_id}"),
        )
    })
}

fn push_derive_record(
    doc: &mut AssemblyDocument,
    active_doc_id: Option<u64>,
    spec: DeriveSpec<'_>,
) -> FeatureDetail {
    let is_self = active_doc_id == Some(spec.source);
    let self_rev = format!("rev-{}", doc.generation().saturating_add(1));
    let rev = if is_self { self_rev } else { spec.rev.clone() };
    doc.mutate_wire_state(|st| {
        let id = st.next_derive_id;
        st.next_derive_id = id.saturating_add(1);
        let rec = build_stored_derive(id, format!("{}{id}", spec.prefix), &spec, rev);
        let index = st.derives.len() as i64;
        st.derives.push(rec.clone());
        derive_to_feature_detail(&rec, index)
    })
}

fn build_stored_derive(
    id: u64,
    name: String,
    spec: &DeriveSpec<'_>,
    rev: String,
) -> StoredWireDerive {
    StoredWireDerive {
        id,
        name,
        kind: spec.kind.into(),
        source_id: spec.source,
        source_document: format!("doc:{}", spec.source),
        linked: true,
        saved_revision: rev.clone(),
        current_revision: rev,
        remove_style: spec.remove_style,
        min_part_volume: spec.min_part_volume,
        envelope_style: spec.envelope_style,
        patch_holes: spec.patch_holes,
        max_hole_diameter: spec.max_hole_diameter,
    }
}

fn handle_derive_status(
    doc: &AssemblyDocument,
    active_doc_id: Option<u64>,
    sources: Option<&BTreeMap<u64, String>>,
    json: &str,
) -> Result<String, DomainError> {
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
    let current = live_source_rev(doc, active_doc_id, sources, rec);
    encode_json(&derive_status_dto(rec, &current))
}

fn live_source_rev(
    doc: &AssemblyDocument,
    active_doc_id: Option<u64>,
    sources: Option<&BTreeMap<u64, String>>,
    rec: &StoredWireDerive,
) -> String {
    if !rec.linked {
        return rec.current_revision.clone();
    }
    if let Some(rev) = sources.and_then(|m| m.get(&rec.source_id)) {
        return rev.clone();
    }
    if active_doc_id == Some(rec.source_id) {
        return format!("rev-{}", doc.generation());
    }
    rec.current_revision.clone()
}

fn handle_derive_update(
    doc: &mut AssemblyDocument,
    active_doc_id: Option<u64>,
    sources: Option<&BTreeMap<u64, String>>,
    json: &str,
) -> Result<String, DomainError> {
    let args: DeriveStatusArgs = decode_json(METHOD_ASSEMBLY_DERIVE_UPDATE, json)?;
    let next_self = format!("rev-{}", doc.generation().saturating_add(1));
    let self_id = active_doc_id.unwrap_or(0);
    let updated = doc.mutate_wire_state(|st| {
        update_derive_revision(&mut st.derives, args.id, self_id, &next_self, sources)
    });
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
    self_id: u64,
    next_self: &str,
    sources: Option<&BTreeMap<u64, String>>,
) -> Option<Result<DeriveStatusResult, DomainError>> {
    let rec = derives.iter_mut().find(|d| d.id == id)?;
    if !rec.linked {
        return Some(Err(wire_err(
            METHOD_ASSEMBLY_DERIVE_UPDATE,
            format!("linked derive feature, got id {id} with broken link"),
        )));
    }
    let rev = if rec.source_id == self_id {
        next_self.to_owned()
    } else {
        sources
            .and_then(|m| m.get(&rec.source_id).cloned())
            .unwrap_or_else(|| next_self.to_owned())
    };
    rec.current_revision = rev.clone();
    rec.saved_revision = rev.clone();
    Some(Ok(derive_status_dto(rec, &rev)))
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

fn derive_status_dto(rec: &StoredWireDerive, current_rev: &str) -> DeriveStatusResult {
    DeriveStatusResult {
        out_of_date: rec.linked && rec.saved_revision != current_rev,
        linked: rec.linked,
        source_document: rec.source_document.clone(),
        saved_revision: rec.saved_revision.clone(),
        current_revision: current_rev.to_owned(),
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
        scalars: (rec.kind == "shrinkwrap").then(|| shrinkwrap_scalars(rec)),
        ..FeatureDetail::default()
    }
}

fn shrinkwrap_scalars(rec: &StoredWireDerive) -> Vec<FeatureScalar> {
    let hole_d = if rec.patch_holes {
        rec.max_hole_diameter
    } else {
        0.0
    };
    vec![
        scalar_view(0, "minPartVolume", "mm^3", rec.min_part_volume),
        scalar_view(1, "maxHoleDiameter", "mm", hole_d),
        scalar_view(2, "removeStyle", "", rec.remove_style as f64),
        scalar_view(3, "envelopeStyle", "", rec.envelope_style as f64),
    ]
}

fn scalar_view(index: i64, label: &str, unit: &str, value: f64) -> FeatureScalar {
    FeatureScalar {
        index,
        label: label.into(),
        unit: unit.into(),
        value,
        integer: unit.is_empty(),
        expression: value.to_string(),
        parameter_id: 0,
    }
}
