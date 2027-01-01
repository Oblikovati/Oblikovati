// SPDX-License-Identifier: GPL-2.0-only
//! The rows of the locators in the browser, and the commands of the menu of a row (#4405).

use super::drawing::DrawnLocator;
use crate::runtime::DesktopRuntime;
use oblikovati_gui::{GuiBrowserChoice, GuiBrowserLocator};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// One row for each locator of the document. The one of the open tool has no row yet.
    pub(super) fn locator_rows(&self) -> Vec<GuiBrowserLocator> {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let kept = part.map_or(0, |part| part.document().locator_names().len());
        let drawn = self.frame.locators.drawn.iter().take(kept);
        let picked = self.picked_locators();
        let row = |it: &DrawnLocator| GuiBrowserLocator {
            selected: picked.contains(&it.row.id),
            ..it.row.clone()
        };
        drawn.map(row).collect()
    }

    /// The work feature of a row, or the one body of a row as `body:<key>`.
    fn row_item(&mut self, row: &GuiBrowserChoice) -> Option<String> {
        let feature = match row {
            GuiBrowserChoice::Origin(item) => return Some(item.reference().to_owned()),
            GuiBrowserChoice::Body { key, .. } => return Some(format!("body:{key}")),
            GuiBrowserChoice::ToggleFeatureSelection(feature) => *feature,
            _ => return None,
        };
        if let Ok(datum) = self.datum_reference(feature) {
            return Some(datum);
        }
        let mut bodies = self.listed_bodies().ok()?;
        bodies.retain(|body| body.feature_id == feature.0);
        match bodies.as_slice() {
            [body] => Some(format!("body:{}", body.key)),
            _ => None,
        }
    }

    /// Give the item of a row to the running tool; `None` when the tool does not wait for it.
    pub(in crate::runtime) fn take_locator_row(
        &mut self,
        row: &GuiBrowserChoice,
    ) -> Option<Result<(), String>> {
        let item = self.row_item(row)?;
        if self.precision_runs() {
            let is_body = item.starts_with("body:");
            return is_body.then(|| self.take_precision_body(item));
        }
        let part = self.workspace.active_document()?.as_part()?.document();
        let tool = self.running_locator_tool()?;
        let slot = (tool.command.as_str(), tool.anchors.len());
        if tool.edited.is_some() || !part.locator_takes_row(slot, &item) {
            return None;
        }
        self.frame.locators.tool.as_mut()?.anchors.push(item);
        Some(self.finish_locator_items())
    }

    /// Do the work of the menu of a locator row as one step; `None` for each other choice.
    pub(in crate::runtime) fn locator_choice(
        &mut self,
        choice: &GuiBrowserChoice,
    ) -> Option<Result<(), String>> {
        if let GuiBrowserChoice::EditLocator(id) = choice {
            return Some(self.open_locator(*id));
        }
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
        selected: false,
    }
}
