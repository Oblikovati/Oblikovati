// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for F13 Studio Layer / Model Browser Collections (`collections.*`) (#4260).

use crate::{
    document::PartDocument,
    features::{
        wire_ext::{decode_json, encode_json},
        wire_helpers::wire_err,
    },
};
use oblikovati_api::wire::{
    BodyCollectionInfo, CollectionResult, CollectionsAssignBodiesArgs, CollectionsCreateArgs,
    CollectionsDeleteArgs, CollectionsDeleteResult, CollectionsListResult, CollectionsRenameArgs,
    CollectionsSetPropertiesArgs, METHOD_COLLECTIONS_ASSIGN_BODIES, METHOD_COLLECTIONS_CREATE,
    METHOD_COLLECTIONS_DELETE, METHOD_COLLECTIONS_LIST, METHOD_COLLECTIONS_RENAME,
    METHOD_COLLECTIONS_SET_PROPERTIES,
};
use oblikovati_foundation::DomainError;

/// Dispatch `collections.{list,create,rename,delete,assignBodies,setProperties}` against [`PartDocument`].
pub(super) fn try_dispatch_studio(
    doc: &mut PartDocument,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_COLLECTIONS_LIST => handle_list(doc),
        METHOD_COLLECTIONS_CREATE => handle_create(doc, json),
        METHOD_COLLECTIONS_RENAME => handle_rename(doc, json),
        METHOD_COLLECTIONS_DELETE => handle_delete(doc, json),
        METHOD_COLLECTIONS_ASSIGN_BODIES => handle_assign_bodies(doc, json),
        METHOD_COLLECTIONS_SET_PROPERTIES => handle_set_properties(doc, json),
        _ => return None,
    })
}

fn handle_list(doc: &PartDocument) -> Result<String, DomainError> {
    let list = doc.collections().to_vec();
    encode_json(&CollectionsListResult {
        collections: (!list.is_empty()).then_some(list),
    })
}

fn handle_create(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let args: CollectionsCreateArgs = decode_json(METHOD_COLLECTIONS_CREATE, json)?;
    let name = validate_unique_name(
        doc.collections(),
        &args.name,
        None,
        METHOD_COLLECTIONS_CREATE,
    )?;
    let keys = normalize_keys(args.body_keys.clone().unwrap_or_default());
    let created = build_collection_info(doc.allocate_collection_id(), name, &args, &keys);
    let wire = created.clone();
    doc.mutate_collections(|items| {
        detach_bodies(items, &keys, None);
        items.push(created);
    });
    encode_json(&CollectionResult { collection: wire })
}

fn build_collection_info(
    id: String,
    name: String,
    args: &CollectionsCreateArgs,
    keys: &[String],
) -> BodyCollectionInfo {
    BodyCollectionInfo {
        id,
        name,
        visible: args.visible.as_deref().copied().unwrap_or(true),
        color: args.color.clone(),
        reference_lock: args.reference_lock,
        body_keys: (!keys.is_empty()).then(|| keys.to_vec()),
        ..Default::default()
    }
}

fn handle_rename(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let args: CollectionsRenameArgs = decode_json(METHOD_COLLECTIONS_RENAME, json)?;
    let idx = find_collection_idx(doc.collections(), &args.id, METHOD_COLLECTIONS_RENAME)?;
    let name = validate_unique_name(
        doc.collections(),
        &args.name,
        Some(&args.id),
        METHOD_COLLECTIONS_RENAME,
    )?;
    let updated = doc.mutate_collections(|items| {
        items[idx].name = name;
        items[idx].clone()
    });
    encode_json(&CollectionResult {
        collection: updated,
    })
}

fn handle_delete(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let args: CollectionsDeleteArgs = decode_json(METHOD_COLLECTIONS_DELETE, json)?;
    let idx = find_collection_idx(doc.collections(), &args.id, METHOD_COLLECTIONS_DELETE)?;
    doc.mutate_collections(|items| {
        items.remove(idx);
    });
    doc.change_layer_tree(|folders| folders.take_out(&args.id));
    encode_json(&CollectionsDeleteResult {
        id: args.id,
        deleted: true,
    })
}

fn handle_assign_bodies(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let args: CollectionsAssignBodiesArgs = decode_json(METHOD_COLLECTIONS_ASSIGN_BODIES, json)?;
    let idx = find_collection_idx(
        doc.collections(),
        &args.id,
        METHOD_COLLECTIONS_ASSIGN_BODIES,
    )?;
    let incoming = normalize_keys(args.body_keys.unwrap_or_default());
    let mode = args.mode.trim().to_owned();
    if !matches!(mode.as_str(), "" | "replace" | "add" | "remove") {
        let msg = format!("replace|add|remove, got {mode:?}");
        return Err(wire_err(METHOD_COLLECTIONS_ASSIGN_BODIES, msg));
    }
    let collection = doc.mutate_collections(|items| {
        apply_assign_mode(items, idx, &args.id, &mode, incoming);
        items[idx].clone()
    });
    encode_json(&CollectionResult { collection })
}

fn apply_assign_mode(
    items: &mut [BodyCollectionInfo],
    idx: usize,
    id: &str,
    mode: &str,
    incoming: Vec<String>,
) {
    match mode {
        "" | "replace" => {
            detach_bodies(items, &incoming, Some(id));
            items[idx].body_keys = (!incoming.is_empty()).then_some(incoming);
        }
        "add" => assign_add_bodies(items, idx, id, incoming),
        "remove" => remove_keys_from_item(&mut items[idx], &incoming),
        _ => {}
    }
}

fn assign_add_bodies(
    items: &mut [BodyCollectionInfo],
    idx: usize,
    id: &str,
    incoming: Vec<String>,
) {
    detach_bodies(items, &incoming, Some(id));
    let mut merged = items[idx].body_keys.clone().unwrap_or_default();
    for k in incoming {
        if !merged.contains(&k) {
            merged.push(k);
        }
    }
    items[idx].body_keys = (!merged.is_empty()).then_some(merged);
}

fn remove_keys_from_item(item: &mut BodyCollectionInfo, keys: &[String]) {
    let Some(list) = item.body_keys.as_mut() else {
        return;
    };
    list.retain(|k| !keys.contains(k));
    if list.is_empty() {
        item.body_keys = None;
    }
}

fn handle_set_properties(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let args: CollectionsSetPropertiesArgs = decode_json(METHOD_COLLECTIONS_SET_PROPERTIES, json)?;
    let idx = find_collection_idx(
        doc.collections(),
        &args.id,
        METHOD_COLLECTIONS_SET_PROPERTIES,
    )?;
    if let (true, Some(color)) = (args.clear_color, &args.color) {
        let subject = format!("clearColor true with color {color:?}");
        return Err(wire_err(subject, "only one of the two"));
    }
    let collection = doc.mutate_collections(|items| {
        apply_collection_props(&mut items[idx], &args);
        items[idx].clone()
    });
    encode_json(&CollectionResult { collection })
}

fn apply_collection_props(item: &mut BodyCollectionInfo, args: &CollectionsSetPropertiesArgs) {
    if let Some(vis) = args.visible.as_deref() {
        item.visible = *vis;
    }
    if let Some(color) = args.color.clone() {
        item.color = Some(color);
    }
    if args.clear_color {
        item.color = None;
    }
    if let Some(locked) = args.reference_lock.as_deref() {
        item.reference_lock = *locked;
    }
}

fn find_collection_idx(
    items: &[BodyCollectionInfo],
    id: &str,
    method: &str,
) -> Result<usize, DomainError> {
    items
        .iter()
        .position(|c| c.id == id)
        .ok_or_else(|| wire_err(method, format!("existing collection id, got {id:?}")))
}

fn validate_unique_name(
    items: &[BodyCollectionInfo],
    raw: &str,
    except_id: Option<&str>,
    method: &str,
) -> Result<String, DomainError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.contains('\0') {
        return Err(wire_err(method, "non-empty collection name"));
    }
    if items
        .iter()
        .any(|c| c.name == trimmed && Some(c.id.as_str()) != except_id)
    {
        let msg = format!("unique collection name, but {trimmed:?} already exists");
        return Err(wire_err(method, msg));
    }
    Ok(trimmed.to_owned())
}

fn normalize_keys(raw: Vec<String>) -> Vec<String> {
    let mut out = Vec::new();
    for key in raw {
        let trimmed = key.trim().to_ascii_lowercase();
        if !trimmed.is_empty() && !out.contains(&trimmed) {
            out.push(trimmed);
        }
    }
    out
}

fn detach_bodies(items: &mut [BodyCollectionInfo], keys: &[String], except_id: Option<&str>) {
    if keys.is_empty() {
        return;
    }
    for item in items {
        if Some(item.id.as_str()) != except_id {
            remove_keys_from_item(item, keys);
        }
    }
}
