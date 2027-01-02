// SPDX-License-Identifier: GPL-2.0-only
//! The items for which the selected root row of the Model Browser stands (#4429).

use super::DesktopRuntime;
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(in crate::runtime) fn select_whole_document(&mut self) {
        self.clear_model_items();
        self.model_selection().whole_document = true;
        self.follow_document_items();
    }

    /// The root row stands for each visible body of a part or component of an assembly. A change
    /// of the document can bring others.
    pub(in crate::runtime) fn follow_document_items(&mut self) {
        if !self.model_selection().whole_document {
            return;
        }
        let items = match self.is_active_part() {
            true => self.visible_body_items(),
            false => self.component_items(),
        };
        self.model_selection().document_items = items;
    }

    fn visible_body_items(&mut self) -> Vec<String> {
        // The Model Browser reports a part whose bodies cannot be read.
        let bodies = self.active_body_rows().unwrap_or_default().into_iter();
        let shown = bodies.filter(|body| body.visible);
        shown.map(|body| format!("body/{}", body.index)).collect()
    }

    fn component_items(&self) -> Vec<String> {
        let components = self.frame.projection.components().iter();
        components.map(|(item, _)| item.clone()).collect()
    }
}
