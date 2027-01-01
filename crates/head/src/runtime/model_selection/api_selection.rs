// SPDX-License-Identifier: GPL-2.0-only
//! The selection that an add-in makes is the selection of the window (#4429).

use super::ModelSelection;
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::SelectionResult;
use oblikovati_workspace::DocumentFiles;

impl ModelSelection {
    /// The place of a click belongs to the items before, thus it goes away.
    fn take_items(&mut self, items: Vec<String>) {
        *self = Self {
            document: self.document,
            items,
            known: std::mem::take(&mut self.known),
            ..Self::default()
        };
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Make `items` the selection of the window, as a selection tool does.
    pub(in crate::runtime) fn select_items(&mut self, items: Vec<String>) {
        self.model_selection().take_items(items);
    }

    /// Make `items` the selection of the window, and tell it to the readers of `model.selection`.
    pub(in crate::runtime) fn show_selected_items(&mut self, items: Vec<String>) {
        self.select_items(items);
        self.tell_model_selection();
    }

    /// Show the items of `model.select` that have an outline. The items of an open sketch belong
    /// to the sketch, thus they stay out.
    pub(in crate::runtime) fn follow_api_selection(&mut self, told: SelectionResult) {
        let refs = told.refs.unwrap_or_default();
        if self.frame.selection.known == refs {
            return;
        }
        self.frame.selection.known.clone_from(&refs);
        if self.frame.in_sketch {
            return;
        }
        let items = refs
            .into_iter()
            .filter(|it| self.outline_of(it).is_ok())
            .collect();
        self.model_selection().take_items(items);
        self.note_wire_bodies();
        self.report_measured_items();
    }
}
