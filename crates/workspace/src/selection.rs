// SPDX-License-Identifier: GPL-2.0-only
//! Workspace selection engine supporting ambient selection and active `InteractiveTool` filters.

use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::DocumentId;
use serde::{Deserialize, Serialize};

/// Semantic entity category carried by a [`SelectionItem`].
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SelectionKind {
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

impl SelectionKind {
    /// Check whether this entity satisfies an active tool's [`SelectorKind`] filter.
    pub const fn matches_filter(self, filter: SelectorKind) -> bool {
        match filter {
            SelectorKind::AnyEntity => true,
            SelectorKind::Profile => matches!(self, Self::Profile),
            SelectorKind::Face => matches!(self, Self::Face),
            SelectorKind::WorkPlane => matches!(self, Self::Plane | Self::Face),
            SelectorKind::Edge => matches!(self, Self::Edge),
            SelectorKind::Axis => matches!(self, Self::Axis | Self::Edge),
            SelectorKind::Body => matches!(self, Self::Body | Self::Occurrence),
            SelectorKind::Vertex => matches!(self, Self::Vertex | Self::WorkPoint),
            SelectorKind::SketchEntity => matches!(self, Self::SketchEntity),
        }
    }
}

/// One uniquely identified selected entity within an open document.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectionItem {
    pub document: DocumentId,
    pub kind: SelectionKind,
    pub reference_key: String,
    pub label: String,
}

/// Workspace-scoped selection store honoring optional active-tool [`SelectorKind`] filtering.
#[derive(Clone, Debug, Default)]
pub struct SelectionEngine {
    items: Vec<SelectionItem>,
    active_filter: Option<SelectorKind>,
}

impl SelectionEngine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn items(&self) -> &[SelectionItem] {
        &self.items
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub const fn active_filter(&self) -> Option<SelectorKind> {
        self.active_filter
    }

    /// Set or clear the active [`InteractiveTool`] selection filter.
    pub fn set_filter(&mut self, filter: Option<SelectorKind>) {
        self.active_filter = filter;
    }

    /// Check whether `kind` is accepted under the current filter (always `true` in ambient mode).
    pub fn accepts(&self, kind: SelectionKind) -> bool {
        self.active_filter
            .is_none_or(|filter| kind.matches_filter(filter))
    }

    /// Replace the current selection with `item` if accepted by the active filter.
    pub fn select_single(&mut self, item: SelectionItem) -> bool {
        if !self.accepts(item.kind) {
            return false;
        }
        self.items.clear();
        self.items.push(item);
        true
    }

    /// Idempotently add `item` to the selection set if accepted by the active filter.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_workspace::{SelectionEngine, SelectionItem, SelectionKind};
    /// let mut sel = SelectionEngine::new();
    /// let item = SelectionItem {
    ///     document: DocumentId::new(1).unwrap(),
    ///     kind: SelectionKind::Face,
    ///     reference_key: "face/0".into(),
    ///     label: "face/0".into(),
    /// };
    /// assert!(sel.add(item.clone()));
    /// assert!(!sel.add(item));
    /// assert_eq!(sel.items().len(), 1);
    /// ```
    pub fn add(&mut self, item: SelectionItem) -> bool {
        if self.items.contains(&item) || !self.accepts(item.kind) {
            return false;
        }
        self.items.push(item);
        true
    }

    /// Toggle `item` in the selection set (additive/subtractive pick) if accepted.
    pub fn toggle(&mut self, item: SelectionItem) -> bool {
        if let Some(pos) = self.items.iter().position(|existing| existing == &item) {
            self.items.remove(pos);
            return true;
        }
        if !self.accepts(item.kind) {
            return false;
        }
        self.items.push(item);
        true
    }

    /// Clear all selected entities; returns `true` if the selection changed.
    pub fn clear(&mut self) -> bool {
        if self.items.is_empty() {
            return false;
        }
        self.items.clear();
        true
    }

    /// Remove all selection entries belonging to `document` (e.g., on document close).
    pub fn remove_document(&mut self, document: DocumentId) -> bool {
        let before = self.items.len();
        self.items.retain(|item| item.document != document);
        self.items.len() != before
    }
}
