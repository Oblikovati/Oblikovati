// SPDX-License-Identifier: GPL-2.0-only
//! The bodies of a new feature are the selection after OK, for a tool that wants it, and a body
//! that an undo removes is not selected any more (#4405).

use super::sketch3d::hex_key;
use crate::{
    DocumentFiles, Workspace, part_panel_commit::feature_kind, selection::SelectionItem,
    types::WorkspaceError, workspace_state::WorkspaceState,
};
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_foundation::{DatumFeatureId, DocumentId};
use oblikovati_part::PartFeatureSlice;
use std::collections::BTreeSet;

impl<F: DocumentFiles> Workspace<F> {
    /// Read before OK the features of the part, if the open panel makes a new feature and its slice
    /// selects the result.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.features_before_commit().is_none(), "no panel is open");
    /// ```
    pub fn features_before_commit(&self) -> Option<BTreeSet<DatumFeatureId>> {
        let tool = self.state.repl.active_tool()?;
        let slice = PartFeatureSlice::new(feature_kind(tool.command_id())?);
        if tool.launch_mode() != ToolLaunchMode::Create || !slice.selects_result() {
            return None;
        }
        let document = self.active_document_id()?;
        self.state.feature_ids(document)
    }

    /// Select the bodies of the features that are not in `before`. Without a new one, for example
    /// after a step of the tool that is not its last, the selection stays.
    ///
    /// # Example
    /// ```no_run
    /// # let mut ws = oblikovati_workspace::Workspace::new(
    /// #     oblikovati_workspace::MemoryDocumentFiles::default());
    /// let before = ws.features_before_commit().expect("the panel of Surface Primitive");
    /// ws.commit_active_tool(false).unwrap();
    /// ws.select_new_bodies(&before).unwrap();
    /// ```
    pub fn select_new_bodies(
        &mut self,
        before: &BTreeSet<DatumFeatureId>,
    ) -> Result<(), WorkspaceError> {
        let Some(document) = self.active_document_id() else {
            return Ok(());
        };
        let evaluated = self.state.evaluate_part(document)?;
        let slots = evaluated.live_body_slots().into_iter();
        let bodies = slots.zip(evaluated.live_body_keys()?);
        let new = bodies.filter(|((feature, _), _)| !before.contains(feature));
        let keys: Vec<String> = new.map(|(_, key)| hex_key(&key)).collect();
        if !keys.is_empty() {
            self.show_window_selection(&keys);
        }
        Ok(())
    }
}

impl WorkspaceState {
    fn feature_ids(&self, document: DocumentId) -> Option<BTreeSet<DatumFeatureId>> {
        let part = self.require_part(document).ok()?.document();
        let features = part.features().features().iter();
        Some(features.map(|feature| feature.id()).collect())
    }

    /// The selected bodies of a part. They can go away with an undo or a redo.
    pub(crate) fn selected_bodies(&mut self, document: DocumentId) -> BTreeSet<String> {
        if self.selection.items().is_empty() {
            return BTreeSet::new();
        }
        let live = self.live_body_texts(document);
        let items = self.selection.items().iter();
        let own = items.filter(|item| item.document == document);
        let texts = own.map(|item| item.reference_key.clone());
        texts.filter(|text| live.contains(text)).collect()
    }

    /// Take each of `selected` that is not a body any more out of the selection.
    pub(crate) fn deselect_missing_bodies(
        &mut self,
        document: DocumentId,
        selected: &BTreeSet<String>,
    ) {
        if selected.is_empty() {
            return;
        }
        let live = self.live_body_texts(document);
        let is_gone = |item: &SelectionItem| {
            let text = &item.reference_key;
            item.document == document && selected.contains(text) && !live.contains(text)
        };
        if self.selection.remove_matching(is_gone) {
            self.tell_selection_change();
        }
    }

    /// A part without a result has no bodies.
    fn live_body_texts(&mut self, document: DocumentId) -> BTreeSet<String> {
        let evaluated = self.evaluate_part(document).ok();
        let keys = evaluated.and_then(|part| part.live_body_keys().ok());
        keys.iter().flatten().map(|key| hex_key(key)).collect()
    }
}
