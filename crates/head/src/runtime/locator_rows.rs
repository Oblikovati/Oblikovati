// SPDX-License-Identifier: GPL-2.0-only
//! The rows of the locators in the browser, and the commands of the menu of a row (#4405).

use crate::runtime::DesktopRuntime;
use oblikovati_gui::{GuiBrowserChoice, GuiBrowserLocator};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// One row for each locator of the document. The one of the open tool has no row yet.
    pub(super) fn locator_rows(&self) -> Vec<GuiBrowserLocator> {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let kept = part.map_or(0, |part| part.document().locator_names().len());
        let drawn = self.frame.locators.drawn.iter().take(kept);
        drawn.map(|it| it.row.clone()).collect()
    }

    /// Do the work of the menu of a locator row as one step; `None` for each other choice.
    pub(in crate::runtime) fn locator_choice(
        &mut self,
        choice: &GuiBrowserChoice,
    ) -> Option<Result<(), String>> {
        let (label, id) = step_of(choice)?;
        let document = self.workspace.active_document_id()?;
        let edited = self
            .workspace
            .edit_part(document, label, |part| match choice {
                GuiBrowserChoice::LocatorVisible { visible, .. } => part.show_locator(id, *visible),
                GuiBrowserChoice::RenameLocator { name, .. } => part.rename_locator(id, name),
                _ => part.delete_locator(id),
            });
        self.refresh_locators();
        Some(edited.map(|_| ()).map_err(|cause| cause.to_string()))
    }
}

/// The name of the step in the history, and the locator.
fn step_of(choice: &GuiBrowserChoice) -> Option<(&'static str, u64)> {
    match choice {
        GuiBrowserChoice::LocatorVisible { id, .. } => Some(("Locator Visibility", *id)),
        GuiBrowserChoice::RenameLocator { id, .. } => Some(("Rename Locator", *id)),
        GuiBrowserChoice::DeleteLocator(id) => Some(("Delete Locator", *id)),
        _ => None,
    }
}

pub(super) fn locator_row(
    (id, name): (u64, String),
    visible: bool,
    details: Vec<String>,
    problem: Option<String>,
) -> GuiBrowserLocator {
    GuiBrowserLocator {
        id,
        name,
        visible,
        details,
        problem,
    }
}
