// SPDX-License-Identifier: GPL-2.0-only
//! Wave 4A Unified Surfacing `Oblikovati.API v0.169.0` domain wire handlers:
//! `collections.*`, `partDesignViews.setCollectionVisibility`, `symmetry.*`, and `inspect.*`.

pub(crate) mod collections;
pub(crate) mod inspect;
pub(crate) mod symmetry;
mod symmetry_helpers;

pub use collections::COLLECTIONS_METHODS;
pub use inspect::INSPECT_METHODS;
pub use symmetry::SYMMETRY_METHODS;

use crate::{PartTopologyAccess, PartUpdateAccess};
use oblikovati_api::{Error, wire::METHOD_PART_DESIGN_VIEWS_SET_COLLECTION_VISIBILITY};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use std::collections::BTreeSet;

/// Retained per-session state for Unified Surfacing UX domains on `FileHost`.
#[derive(Default)]
pub struct UnifiedUxState {
    pub(crate) collections: collections::CollectionsStore,
    pub(crate) symmetry: symmetry::SymmetryStore,
    pub(crate) inspect: inspect::InspectStore,
}

/// Either request-local or session-borrowed [`UnifiedUxState`].
pub(crate) enum UnifiedUxStore<'a> {
    Owned(UnifiedUxState),
    Borrowed(&'a mut UnifiedUxState),
}

impl Default for UnifiedUxStore<'_> {
    fn default() -> Self {
        Self::Owned(UnifiedUxState::default())
    }
}

impl UnifiedUxStore<'_> {
    pub(crate) fn as_ref(&self) -> &UnifiedUxState {
        match self {
            Self::Owned(state) => state,
            Self::Borrowed(state) => state,
        }
    }

    pub(crate) fn as_mut(&mut self) -> &mut UnifiedUxState {
        match self {
            Self::Owned(state) => state,
            Self::Borrowed(state) => state,
        }
    }
}

impl UnifiedUxState {
    pub(crate) fn collection_id_for_body(&self, doc_id: u64, body_key: &str) -> Option<&str> {
        self.collections.collection_id_for_body(doc_id, body_key)
    }

    pub(crate) fn sync_active_view_collections(
        &mut self,
        doc_id: u64,
        hidden_collection_ids: &BTreeSet<String>,
    ) {
        self.collections
            .sync_active_view_visibility(doc_id, hidden_collection_ids);
    }

    pub(crate) fn dispatch<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        part_update: &mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
        part_topology: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, Error>> {
        if COLLECTIONS_METHODS.contains(&method) {
            return Some(self.collections.dispatch(files, method, request));
        }
        if method == METHOD_PART_DESIGN_VIEWS_SET_COLLECTION_VISIBILITY {
            return Some(self.collections.set_view_collection_visibility(
                files,
                part_update,
                part_topology,
                request,
            ));
        }
        if SYMMETRY_METHODS.contains(&method) {
            return Some(self.symmetry.dispatch(
                files,
                part_update,
                part_topology,
                &self.collections,
                method,
                request,
            ));
        }
        if INSPECT_METHODS.contains(&method) {
            return Some(
                self.inspect
                    .dispatch(files, part_update, part_topology, method, request),
            );
        }
        None
    }
}
