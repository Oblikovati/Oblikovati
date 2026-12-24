// SPDX-License-Identifier: GPL-2.0-only
//! The menu of the right mouse button on a component in the Model Browser (#4433).

use super::browser_components::ComponentRows;
use crate::accessible_controls::AccessibleControls;
use crate::{GuiBrowserChoice, GuiBrowserOccurrence, GuiShellAction};
use oblikovati_api::types::{BOM_DEFAULT, BOM_REFERENCE};

/// Rows of the menu that this version does not have; they stay visible and disabled.
const BEFORE_STRUCTURE: [&str; 2] = ["Add to New Folder", "Component"];
const LATER_ROWS: [&str; 6] = [
    "Free Rotate",
    "Representation",
    "Instance Properties",
    "AEC Properties",
    "Undo Isolate",
    "Show Relationships",
];

impl ComponentRows<'_> {
    /// Only the open assembly can change its own components.
    pub(super) fn menu(&self, row: &GuiBrowserOccurrence, actions: &mut Vec<GuiShellAction>) {
        let Some(_menu) = self.ui.begin_popup_context_item() else {
            return;
        };
        let owned = row.path.len() == 1;
        if !owned {
            self.ui.text_disabled("Open its own assembly to change it");
        }
        self.file_rows(row, actions);
        self.ui.separator();
        self.document_rows(row, actions);
        for label in BEFORE_STRUCTURE {
            self.ui.menu_row_config(label).enabled(false).build();
        }
        let can_change = owned && !self.state.transaction_open;
        self.structure_menu(row, can_change, actions);
        self.ui
            .menu_row_config("Component Settings")
            .enabled(false)
            .build();
        for (label, checked, choice) in switches(row) {
            let item = self.ui.menu_row_config(label).selected(checked);
            if item.enabled(can_change).build() {
                actions.push(self.action(choice));
            }
        }
        self.ui.separator();
        self.component_rows(row, can_change, actions);
    }

    /// The file of the document of a component. A new document has no file before it is saved.
    fn file_rows(&self, row: &GuiBrowserOccurrence, actions: &mut Vec<GuiShellAction>) {
        let has_file = !row.file.is_empty();
        let item = self.ui.menu_row_config("Open File Location");
        if item.enabled(has_file).build() {
            let choice = GuiBrowserChoice::OccurrenceFolder(row.path.clone());
            actions.push(self.action(choice));
        }
        let item = self.ui.menu_row_config("Copy File Path");
        if item.enabled(has_file).build() {
            self.ui.set_clipboard_text(&row.file);
        }
    }

    fn component_rows(
        &self,
        row: &GuiBrowserOccurrence,
        can_change: bool,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let owned = row.path.len() == 1;
        let path = || row.path.clone();
        let properties = GuiBrowserChoice::OccurrenceProperties(path());
        let free_move = GuiBrowserChoice::FreeMoveOccurrence(path());
        for (label, enabled, choice) in [
            ("Free Move", can_change && !row.suppressed, free_move),
            (
                "Delete",
                can_change,
                GuiBrowserChoice::DeleteOccurrence(path()),
            ),
            ("iProperties", owned, properties.clone()),
            ("Properties", owned, properties),
        ] {
            if self.ui.menu_row_config(label).enabled(enabled).build() {
                actions.push(self.action(choice));
            }
        }
        for label in LATER_ROWS {
            self.ui.menu_row_config(label).enabled(false).build();
        }
    }

    /// A virtual component has no document, thus it cannot be open or have a substitute.
    fn document_rows(&self, row: &GuiBrowserOccurrence, actions: &mut Vec<GuiShellAction>) {
        let has_document = !row.suppressed && !row.virtual_ && !self.state.transaction_open;
        let owned = row.path.len() == 1;
        let path = || row.path.clone();
        let rows = [
            (
                "Open",
                has_document && owned,
                GuiBrowserChoice::OpenOccurrence(path()),
            ),
            (
                "Edit",
                has_document,
                GuiBrowserChoice::EditOccurrence(path()),
            ),
            (
                "Copy",
                has_document && owned,
                GuiBrowserChoice::CopyOccurrence(path()),
            ),
        ];
        for (label, enabled, choice) in rows {
            if self.ui.menu_row_config(label).enabled(enabled).build() {
                actions.push(self.action(choice));
            }
        }
        self.ui.menu_row_config("Substitute").enabled(false).build();
    }

    fn structure_menu(
        &self,
        row: &GuiBrowserOccurrence,
        can_change: bool,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let list = self.ui.begin_menu_with_enabled("BOM Structure", can_change);
        crate::accessibility::record_list_item(self.ui, "BOM Structure", can_change);
        let Some(_list) = list else {
            return;
        };
        let default = format!("Default ({})", structure_name(&row.bom_default));
        let is_reference = row.bom_override.eq_ignore_ascii_case("reference");
        let rows = [
            (default.as_str(), row.bom_override.is_empty(), BOM_DEFAULT),
            ("Reference", is_reference, BOM_REFERENCE),
        ];
        for (label, checked, structure) in rows {
            if self.ui.menu_row_config(label).selected(checked).build() {
                let path = row.path.clone();
                let choice = GuiBrowserChoice::SetOccurrenceStructure { path, structure };
                actions.push(self.action(choice));
            }
        }
    }
}

/// `Purchased` for the stored word `purchased`.
fn structure_name(stored: &str) -> String {
    let mut letters = stored.chars();
    let first = letters.next().map(|letter| letter.to_ascii_uppercase());
    first.into_iter().chain(letters).collect()
}

/// Each switch of the menu, its present value, and the choice that changes it.
fn switches(row: &GuiBrowserOccurrence) -> [(&'static str, bool, GuiBrowserChoice); 4] {
    let path = || row.path.clone();
    [
        (
            "Visibility",
            !row.hidden,
            GuiBrowserChoice::SetOccurrenceVisible {
                path: path(),
                visible: row.hidden,
            },
        ),
        (
            "Enabled",
            !row.disabled,
            GuiBrowserChoice::SetOccurrenceEnabled {
                path: path(),
                enabled: row.disabled,
            },
        ),
        (
            "Grounded",
            row.grounded,
            GuiBrowserChoice::SetOccurrenceGrounded {
                path: path(),
                grounded: !row.grounded,
            },
        ),
        (
            "Suppress",
            row.suppressed,
            GuiBrowserChoice::SetOccurrenceSuppressed {
                path: path(),
                suppressed: !row.suppressed,
            },
        ),
    ]
}
