// SPDX-License-Identifier: GPL-2.0-only
//! The selected items of all open documents.

use oblikovati_foundation::DocumentId;
use serde::{Deserialize, Serialize};

/// Semantic entity category carried by a [`SelectionItem`].
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum SelectionKind {
    Face,
    Edge,
    Vertex,
    Profile,
    Body,
    SketchEntity,
    Axis,
    Plane,
    WorkPoint,
    Occurrence,
    DrawingView,
    Any,
}

/// One uniquely identified selected entity within an open document.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SelectionItem {
    pub(crate) document: DocumentId,
    pub(crate) kind: SelectionKind,
    pub(crate) reference_key: String,
    pub(crate) label: String,
}

/// The selection of the workspace. The open tool decides itself which items it takes.
#[derive(Clone, Debug, Default)]
pub(crate) struct SelectionEngine {
    items: Vec<SelectionItem>,
}

impl SelectionEngine {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn items(&self) -> &[SelectionItem] {
        &self.items
    }

    /// Replace the current selection with `item`.
    pub(crate) fn select_single(&mut self, item: SelectionItem) {
        self.items.clear();
        self.items.push(item);
    }

    /// Idempotently add `item` to the selection set.
    pub(crate) fn add(&mut self, item: SelectionItem) -> bool {
        if self.items.contains(&item) {
            return false;
        }
        self.items.push(item);
        true
    }

    /// Toggle `item` in the selection set.
    pub(crate) fn toggle(&mut self, item: SelectionItem) {
        match self.items.iter().position(|existing| existing == &item) {
            Some(known) => drop(self.items.remove(known)),
            None => self.items.push(item),
        }
    }

    /// Clear all selected entities; returns `true` if the selection changed.
    pub(crate) fn clear(&mut self) -> bool {
        if self.items.is_empty() {
            return false;
        }
        self.items.clear();
        true
    }

    /// Replace the items of one document, but not those of its open sketch, which has its own
    /// selection. Returns `true` if the selection changed.
    pub(crate) fn replace(&mut self, document: DocumentId, items: Vec<SelectionItem>) -> bool {
        let is_replaced = |item: &SelectionItem| {
            item.document == document && item.kind != SelectionKind::SketchEntity
        };
        if self
            .items
            .iter()
            .filter(|item| is_replaced(item))
            .eq(&items)
        {
            return false;
        }
        self.items.retain(|item| !is_replaced(item));
        self.items.extend(items);
        true
    }

    /// Remove all selection entries belonging to `document` (e.g., on document close).
    pub(crate) fn remove_document(&mut self, document: DocumentId) -> bool {
        let before = self.items.len();
        self.items.retain(|item| item.document != document);
        self.items.len() != before
    }
}
