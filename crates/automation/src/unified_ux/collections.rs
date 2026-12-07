// SPDX-License-Identifier: GPL-2.0-only
//! Model Browser Collections / Layers wire handlers (`collections.*`) and
//! `partDesignViews.setCollectionVisibility` (`Oblikovati.API v0.169.0`, #4258, #4260).

use crate::{PartTopologyAccess, PartUpdateAccess, decode, encode};
use oblikovati_api::{
    Error,
    contract::PartDesignView as _,
    json::EmptyObject,
    types::Color,
    wire::{
        BodyCollectionInfo, CollectionResult, CollectionsAssignBodiesArgs, CollectionsCreateArgs,
        CollectionsDeleteArgs, CollectionsDeleteResult, CollectionsListResult,
        CollectionsRenameArgs, CollectionsSetPropertiesArgs, METHOD_COLLECTIONS_ASSIGN_BODIES,
        METHOD_COLLECTIONS_CREATE, METHOD_COLLECTIONS_DELETE, METHOD_COLLECTIONS_LIST,
        METHOD_COLLECTIONS_RENAME, METHOD_COLLECTIONS_SET_PROPERTIES,
        METHOD_PART_DESIGN_VIEWS_SET_COLLECTION_VISIBILITY, PartDesignViewResult,
        SetPartDesignViewCollectionVisibilityArgs,
    },
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use std::collections::{BTreeMap, BTreeSet};

/// All `collections.*` wire methods.
pub const COLLECTIONS_METHODS: [&str; 6] = [
    METHOD_COLLECTIONS_LIST,
    METHOD_COLLECTIONS_CREATE,
    METHOD_COLLECTIONS_RENAME,
    METHOD_COLLECTIONS_DELETE,
    METHOD_COLLECTIONS_ASSIGN_BODIES,
    METHOD_COLLECTIONS_SET_PROPERTIES,
];

#[derive(Clone, Debug)]
struct StoredCollection {
    id: String,
    name: String,
    visible: bool,
    color: Option<Color>,
    reference_lock: bool,
    body_keys: Vec<String>,
}

impl StoredCollection {
    fn to_wire(&self) -> BodyCollectionInfo {
        BodyCollectionInfo {
            id: self.id.clone(),
            name: self.name.clone(),
            visible: self.visible,
            color: self.color.clone().map(Box::new),
            reference_lock: self.reference_lock,
            body_keys: (!self.body_keys.is_empty()).then(|| self.body_keys.clone()),
        }
    }
}

#[derive(Default)]
struct DocCollections {
    next_id: u64,
    items: Vec<StoredCollection>,
}

impl DocCollections {
    fn allocate_id(&mut self) -> String {
        self.next_id += 1;
        format!("c{}", self.next_id)
    }

    fn detach_bodies(&mut self, keys: &[String], except_id: Option<&str>) {
        for item in &mut self.items {
            if Some(item.id.as_str()) == except_id {
                continue;
            }
            item.body_keys.retain(|k| !keys.contains(k));
        }
    }

    fn find_idx(&self, id: &str, method: &str) -> Result<usize, Error> {
        self.items
            .iter()
            .position(|c| c.id == id)
            .ok_or_else(|| Error(format!("{method}: collection {id:?} not found")))
    }

    fn validate_unique_name(
        &self,
        name: &str,
        except_id: Option<&str>,
        method: &str,
    ) -> Result<String, Error> {
        let trimmed = name.trim();
        if trimmed.is_empty() || trimmed.contains('\0') {
            return Err(Error(format!(
                "{method}: collection name must be non-empty"
            )));
        }
        if self
            .items
            .iter()
            .any(|c| c.name == trimmed && Some(c.id.as_str()) != except_id)
        {
            return Err(Error(format!(
                "{method}: collection name {trimmed:?} already exists"
            )));
        }
        Ok(trimmed.to_string())
    }
}

/// Per-document Browser Collections / Layers state retained on `FileHost`.
#[derive(Default)]
pub(crate) struct CollectionsStore {
    by_doc: BTreeMap<u64, DocCollections>,
}

impl CollectionsStore {
    pub(crate) fn collection_id_for_body(&self, doc_id: u64, body_key: &str) -> Option<&str> {
        if body_key.is_empty() {
            return None;
        }
        let doc = self.by_doc.get(&doc_id)?;
        doc.items
            .iter()
            .find(|c| c.body_keys.iter().any(|k| k.eq_ignore_ascii_case(body_key)))
            .map(|c| c.id.as_str())
    }

    pub(crate) fn body_keys_for_collection(
        &self,
        doc_id: u64,
        collection_id: &str,
    ) -> Result<Vec<String>, Error> {
        let doc = self.by_doc.get(&doc_id).ok_or_else(|| {
            Error(format!(
                "collection {collection_id:?}: not found in active part"
            ))
        })?;
        let item = doc
            .items
            .iter()
            .find(|c| c.id == collection_id)
            .ok_or_else(|| {
                Error(format!(
                    "collection {collection_id:?}: not found in active part"
                ))
            })?;
        Ok(item.body_keys.clone())
    }

    pub(crate) fn contains_collection(&self, doc_id: u64, collection_id: &str) -> bool {
        self.by_doc
            .get(&doc_id)
            .is_some_and(|doc| doc.items.iter().any(|c| c.id == collection_id))
    }

    pub(crate) fn sync_active_view_visibility(
        &mut self,
        doc_id: u64,
        hidden_collection_ids: &BTreeSet<String>,
    ) {
        if let Some(doc) = self.by_doc.get_mut(&doc_id) {
            for item in &mut doc.items {
                item.visible = !hidden_collection_ids.contains(&item.id);
            }
        }
    }

    pub(crate) fn dispatch<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &FileWorkspace<O, W, F>,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let doc_id = crate::part_owner::active_part(files)?;
        match method {
            METHOD_COLLECTIONS_LIST => {
                if !request.is_empty() && request != b"{}" {
                    let _: EmptyObject = decode(method, request)?;
                }
                let list: Vec<BodyCollectionInfo> = self
                    .by_doc
                    .get(&doc_id)
                    .map(|doc| doc.items.iter().map(StoredCollection::to_wire).collect())
                    .unwrap_or_default();
                encode(&CollectionsListResult {
                    collections: (!list.is_empty()).then_some(list),
                })
            }
            METHOD_COLLECTIONS_CREATE => {
                let args: CollectionsCreateArgs = decode(method, request)?;
                let doc = self.by_doc.entry(doc_id).or_default();
                let name = doc.validate_unique_name(&args.name, None, method)?;
                let id = doc.allocate_id();
                let body_keys = normalize_body_keys(args.body_keys.unwrap_or_default());
                doc.detach_bodies(&body_keys, None);
                let item = StoredCollection {
                    id,
                    name,
                    visible: args.visible.as_deref().copied().unwrap_or(true),
                    color: args.color.map(|c| *c),
                    reference_lock: args.reference_lock,
                    body_keys,
                };
                let wire = item.to_wire();
                doc.items.push(item);
                encode(&CollectionResult { collection: wire })
            }
            METHOD_COLLECTIONS_RENAME => {
                let args: CollectionsRenameArgs = decode(method, request)?;
                let doc = self.by_doc.entry(doc_id).or_default();
                let idx = doc.find_idx(&args.id, method)?;
                let name = doc.validate_unique_name(&args.name, Some(&args.id), method)?;
                doc.items[idx].name = name;
                encode(&CollectionResult {
                    collection: doc.items[idx].to_wire(),
                })
            }
            METHOD_COLLECTIONS_DELETE => {
                let args: CollectionsDeleteArgs = decode(method, request)?;
                let doc = self.by_doc.entry(doc_id).or_default();
                let idx = doc.find_idx(&args.id, method)?;
                doc.items.remove(idx);
                encode(&CollectionsDeleteResult {
                    id: args.id,
                    deleted: true,
                })
            }
            METHOD_COLLECTIONS_ASSIGN_BODIES => {
                let args: CollectionsAssignBodiesArgs = decode(method, request)?;
                let doc = self.by_doc.entry(doc_id).or_default();
                let idx = doc.find_idx(&args.id, method)?;
                let incoming = normalize_body_keys(args.body_keys.unwrap_or_default());
                let mode = args.mode.trim();
                match mode {
                    "" | "replace" => {
                        doc.detach_bodies(&incoming, Some(&args.id));
                        doc.items[idx].body_keys = incoming;
                    }
                    "add" => {
                        doc.detach_bodies(&incoming, Some(&args.id));
                        let target = &mut doc.items[idx].body_keys;
                        for key in incoming {
                            if !target.contains(&key) {
                                target.push(key);
                            }
                        }
                    }
                    "remove" => {
                        doc.items[idx].body_keys.retain(|k| !incoming.contains(k));
                    }
                    other => {
                        return Err(Error(format!(
                            "{method} mode {other:?}: expected \"replace\", \"add\", or \"remove\""
                        )));
                    }
                }
                encode(&CollectionResult {
                    collection: doc.items[idx].to_wire(),
                })
            }
            METHOD_COLLECTIONS_SET_PROPERTIES => {
                let args: CollectionsSetPropertiesArgs = decode(method, request)?;
                let doc = self.by_doc.entry(doc_id).or_default();
                let idx = doc.find_idx(&args.id, method)?;
                let item = &mut doc.items[idx];
                if let Some(visible) = args.visible.as_deref() {
                    item.visible = *visible;
                }
                if let Some(color) = args.color {
                    item.color = Some(*color);
                }
                if let Some(locked) = args.reference_lock.as_deref() {
                    item.reference_lock = *locked;
                }
                encode(&CollectionResult {
                    collection: item.to_wire(),
                })
            }
            _ => Err(Error(format!("collections: unsupported method {method:?}"))),
        }
    }

    pub(crate) fn set_view_collection_visibility<
        O: TransactionObserver,
        W: WorkspaceObserver,
        F: DocumentFiles,
    >(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        part_update: &Option<&mut dyn PartUpdateAccess<O, W, F>>,
        part_topology: &Option<&mut dyn PartTopologyAccess<O, W, F>>,
        encoded: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let request: SetPartDesignViewCollectionVisibilityArgs =
            decode(METHOD_PART_DESIGN_VIEWS_SET_COLLECTION_VISIBILITY, encoded)?;
        let document = crate::part_owner::active_part(files)?;
        let session = files
            .workspace()
            .session(document)
            .map_err(|cause| Error(cause.to_string()))?;
        let views = session
            .snapshot()
            .part_design_views
            .as_ref()
            .ok_or_else(|| {
                Error("part view collection visibility: expected retained views".into())
            })?;
        let active = views.active();
        if active.is_none_or(|view| view.id() != request.id) {
            return Err(Error(format!(
                "part view ID {}: expected the active part view",
                request.id
            )));
        }
        let locked = views.get(request.id).map_err(Error)?.locked();
        let available: BTreeSet<String> = self
            .by_doc
            .get(&document)
            .map(|doc| doc.items.iter().map(|c| c.id.clone()).collect())
            .unwrap_or_default();
        let requested = request.collection_i_ds.unwrap_or_default();
        let selected: Vec<String> = if requested.is_empty() {
            available.iter().cloned().collect()
        } else {
            let mut seen = BTreeSet::new();
            for cid in &requested {
                if cid.is_empty() || !seen.insert(cid) || !available.contains(cid) {
                    return Err(Error(format!(
                        "collection IDs {requested:?}: expected distinct current collection IDs"
                    )));
                }
            }
            requested
        };

        let mut candidate = views.clone();
        if !locked {
            candidate
                .set_collection_visibility(request.id, &selected, &available, request.visible)
                .map_err(Error)?;
        }
        let reply = encode(&PartDesignViewResult {
            view: crate::part_design_views::info(candidate.get(request.id).map_err(Error)?),
        })?;

        if !locked {
            let policy = part_update
                .as_deref()
                .map(|owner| owner.resolution_policy())
                .or_else(|| {
                    part_topology
                        .as_deref()
                        .map(|owner| owner.resolution_policy())
                });
            let selected_for_edit = selected.clone();
            let available_for_edit = available.clone();
            let view_id = request.id;
            let visible = request.visible;
            let reply_for_run = reply.clone();
            let _ = crate::part_view_replay::run(
                files,
                document,
                policy,
                "Set Part View Collection Visibility",
                move |snapshot, _| {
                    let views = snapshot.part_design_views.as_mut().ok_or_else(|| {
                        Error("part view collection visibility: expected retained views".into())
                    })?;
                    views
                        .set_collection_visibility(
                            view_id,
                            &selected_for_edit,
                            &available_for_edit,
                            visible,
                        )
                        .map_err(Error)?;
                    Ok(reply_for_run)
                },
            )?;
        }

        if let Some(doc) = self.by_doc.get_mut(&document) {
            for item in &mut doc.items {
                if selected.contains(&item.id) {
                    item.visible = request.visible;
                }
            }
        }
        Ok(reply)
    }
}

fn normalize_body_keys(keys: Vec<String>) -> Vec<String> {
    let mut out = Vec::new();
    for key in keys {
        let trimmed = key.trim();
        if !trimmed.is_empty() && !out.iter().any(|existing: &String| existing == trimmed) {
            out.push(trimmed.to_string());
        }
    }
    out
}
