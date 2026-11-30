// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `model.select`, `model.deselect`, `model.clearSelection`,
//! and `model.highlightSets.*`.

use crate::{decode, encode};
use oblikovati_api::{
    Error,
    wire::{
        CreateHighlightSetArgs, DeselectArgs, HighlightSetInfo, HighlightSetItemsArgs,
        HighlightSetRefArgs, ListHighlightSetsResult, OKResult, SelectArgs, SelectionResult,
        SetHighlightSetColorArgs,
    },
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{
    TransactionObserver, files::FileWorkspace, selection::SelectionKind,
    workspace::WorkspaceObserver,
};
use std::collections::{BTreeMap, BTreeSet};

struct HighlightSetRecord {
    color: String,
    items: BTreeSet<String>,
}

#[derive(Default)]
pub(crate) struct ModelExtState {
    selected_refs: BTreeMap<u64, Vec<String>>,
    highlight_sets: BTreeMap<String, HighlightSetRecord>,
}

fn kind_for_ref(reference: &str) -> i64 {
    let kind = if reference.starts_with("face/") {
        SelectionKind::Face
    } else if reference.starts_with("edge/") {
        SelectionKind::Edge
    } else if reference.starts_with("vertex/") {
        SelectionKind::Vertex
    } else if reference.starts_with("body/") {
        SelectionKind::Body
    } else if reference.starts_with("feature/") {
        SelectionKind::Feature
    } else if reference.starts_with("sketch/") {
        SelectionKind::Sketch
    } else {
        SelectionKind::Face
    };
    kind as i64
}

fn validate_hex_color(raw: &str, method: &str) -> Result<String, Error> {
    let trimmed = raw.trim();
    let hex = trimmed.strip_prefix('#').unwrap_or(trimmed);
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(Error(format!(
            "{method}: color {raw:?}: expected #rrggbb hex string"
        )));
    }
    Ok(format!("#{}", hex.to_ascii_lowercase()))
}

fn selection_result(refs: &[String]) -> SelectionResult {
    let kinds = refs.iter().map(|r| kind_for_ref(r)).collect();
    SelectionResult {
        count: i64::try_from(refs.len()).unwrap_or(i64::MAX),
        kinds: Some(kinds),
        refs: Some(refs.to_vec()),
    }
}

fn highlight_info(name: &str, record: &HighlightSetRecord) -> HighlightSetInfo {
    HighlightSetInfo {
        name: name.to_string(),
        color: record.color.clone(),
        count: i64::try_from(record.items.len()).unwrap_or(i64::MAX),
    }
}

impl ModelExtState {
    pub(crate) fn active_selection_override<
        O: TransactionObserver,
        W: WorkspaceObserver,
        F: DocumentFiles,
    >(
        &self,
        files: &FileWorkspace<O, W, F>,
    ) -> Option<Result<Vec<u8>, Error>> {
        let doc_id = files.workspace().active_document()?;
        let refs = self.selected_refs.get(&doc_id)?;
        if refs.is_empty() {
            return None;
        }
        Some(encode(&selection_result(refs)))
    }

    pub(crate) fn select<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &FileWorkspace<O, W, F>,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let doc_id = files
            .workspace()
            .active_document()
            .ok_or_else(|| Error(format!("{method}: no active document")))?;
        let args: SelectArgs = decode(method, request)?;
        let entry = self.selected_refs.entry(doc_id).or_default();
        if args.mode != "add" {
            entry.clear();
        }
        for reference in args.refs.unwrap_or_default() {
            let trimmed = reference.trim();
            if trimmed.is_empty() {
                return Err(Error(format!(
                    "{method}: cannot resolve empty reference {reference:?}"
                )));
            }
            if !entry.iter().any(|existing| existing == trimmed) {
                entry.push(trimmed.to_string());
            }
        }
        encode(&selection_result(entry))
    }

    pub(crate) fn deselect<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &FileWorkspace<O, W, F>,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let doc_id = files
            .workspace()
            .active_document()
            .ok_or_else(|| Error(format!("{method}: no active document")))?;
        let args: DeselectArgs = decode(method, request)?;
        let entry = self.selected_refs.entry(doc_id).or_default();
        let remove_set: BTreeSet<String> = args
            .refs
            .unwrap_or_default()
            .into_iter()
            .map(|r| r.trim().to_string())
            .collect();
        entry.retain(|existing| !remove_set.contains(existing));
        encode(&selection_result(entry))
    }

    pub(crate) fn clear_selection<
        O: TransactionObserver,
        W: WorkspaceObserver,
        F: DocumentFiles,
    >(
        &mut self,
        files: &FileWorkspace<O, W, F>,
    ) -> Result<Vec<u8>, Error> {
        if let Some(doc_id) = files.workspace().active_document() {
            self.selected_refs.remove(&doc_id);
        }
        encode(&selection_result(&[]))
    }

    pub(crate) fn create_highlight_set(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: CreateHighlightSetArgs = decode(method, request)?;
        let name = args.name.trim();
        if name.is_empty() {
            return Err(Error(format!("{method}: name must not be empty")));
        }
        if self.highlight_sets.contains_key(name) {
            return Err(Error(format!(
                "{method}: highlight set {name:?} already exists"
            )));
        }
        let color = validate_hex_color(&args.color, method)?;
        let record = HighlightSetRecord {
            color,
            items: BTreeSet::new(),
        };
        let info = highlight_info(name, &record);
        self.highlight_sets.insert(name.to_string(), record);
        encode(&info)
    }

    pub(crate) fn add_highlight_items(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: HighlightSetItemsArgs = decode(method, request)?;
        let record = self
            .highlight_sets
            .get_mut(&args.name)
            .ok_or_else(|| Error(format!("{method}: no highlight set {:?}", args.name)))?;
        for item in args.refs.unwrap_or_default() {
            let trimmed = item.trim();
            if !trimmed.is_empty() {
                record.items.insert(trimmed.to_string());
            }
        }
        encode(&highlight_info(&args.name, record))
    }

    pub(crate) fn set_highlight_set_color(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: SetHighlightSetColorArgs = decode(method, request)?;
        let color = validate_hex_color(&args.color, method)?;
        let record = self
            .highlight_sets
            .get_mut(&args.name)
            .ok_or_else(|| Error(format!("{method}: no highlight set {:?}", args.name)))?;
        record.color = color;
        encode(&highlight_info(&args.name, record))
    }

    pub(crate) fn delete_highlight_set(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: HighlightSetRefArgs = decode(method, request)?;
        if self.highlight_sets.remove(&args.name).is_none() {
            return Err(Error(format!("{method}: no highlight set {:?}", args.name)));
        }
        encode(&OKResult { ok: true })
    }

    pub(crate) fn list_highlight_sets(&self) -> Result<Vec<u8>, Error> {
        let sets = self
            .highlight_sets
            .iter()
            .map(|(name, record)| highlight_info(name, record))
            .collect();
        encode(&ListHighlightSetsResult { sets: Some(sets) })
    }
}
