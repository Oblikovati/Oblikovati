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
        let Some(_menu) = self.ui.item_menu(None) else {
            return;
        };
        let owned = row.path.len() == 1;
        if !owned {
            self.ui.muted_text("Open its own assembly to change it");
        }
        self.file_rows(row, actions);
        self.ui.separator();
        self.document_rows(row, actions);
        self.draw_disabled_rows(&BEFORE_STRUCTURE);
        let can_change = owned && !self.state.transaction_open;
        self.structure_menu(row, can_change, actions);
        self.draw_switches_and_tail(row, can_change, actions);
    }

    fn draw_switches_and_tail(
        &self,
        row: &GuiBrowserOccurrence,
        can_change: bool,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.draw_disabled_rows(&["Component Settings"]);
        for (label, checked, choice) in switches(row) {
            let item = self.ui.menu_row_config(label).selected(checked);
            if item.enabled(can_change).build() {
                actions.push(self.action(choice));
            }
        }
        self.ui.separator();
        self.component_rows(row, can_change, actions);
    }

    fn draw_disabled_rows(&self, labels: &[&str]) {
        for &label in labels {
            self.ui.menu_row_config(label).enabled(false).build();
        }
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
        let props = GuiBrowserChoice::OccurrenceProperties(path());
        let free_move = GuiBrowserChoice::FreeMoveOccurrence(path());
        let delete = GuiBrowserChoice::DeleteOccurrence(path());
        let rows = [
            ("Free Move", can_change && !row.suppressed, free_move),
            ("Delete", can_change, delete),
            ("iProperties", owned, props.clone()),
            ("Properties", owned, props),
        ];
        self.draw_choice_rows(rows, actions);
        self.draw_disabled_rows(&LATER_ROWS);
    }

    fn draw_choice_rows<const N: usize>(
        &self,
        rows: [(&str, bool, GuiBrowserChoice); N],
        actions: &mut Vec<GuiShellAction>,
    ) {
        for (label, enabled, choice) in rows {
            if self.ui.menu_row_config(label).enabled(enabled).build() {
                actions.push(self.action(choice));
            }
        }
    }

    /// A virtual component has no document, thus it cannot be open or have a substitute.
    fn document_rows(&self, row: &GuiBrowserOccurrence, actions: &mut Vec<GuiShellAction>) {
        let has_doc = !row.suppressed && !row.virtual_ && !self.state.transaction_open;
        let owned = row.path.len() == 1;
        let path = || row.path.clone();
        let rows = [
            (
                "Open",
                has_doc && owned,
                GuiBrowserChoice::OpenOccurrence(path()),
            ),
            ("Edit", has_doc, GuiBrowserChoice::EditOccurrence(path())),
            (
                "Copy",
                has_doc && owned,
                GuiBrowserChoice::CopyOccurrence(path()),
            ),
        ];
        self.draw_choice_rows(rows, actions);
        self.ui.menu_row_config("Substitute").enabled(false).build();
    }

    fn structure_menu(
        &self,
        row: &GuiBrowserOccurrence,
        can_change: bool,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(_list) = self.ui.sub_menu_enabled("BOM Structure", can_change) else {
            return;
        };
        let default = format!("Default ({})", structure_name(&row.bom_default));
        let is_ref = row.bom_override.eq_ignore_ascii_case("reference");
        for (label, checked, structure) in [
            (default.as_str(), row.bom_override.is_empty(), BOM_DEFAULT),
            ("Reference", is_ref, BOM_REFERENCE),
        ] {
            self.structure_row(row, label, checked, structure, actions);
        }
    }

    fn structure_row(
        &self,
        row: &GuiBrowserOccurrence,
        label: &str,
        checked: bool,
        structure: oblikovati_api::types::BOMStructure,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.ui.menu_row_config(label).selected(checked).build() {
            let path = row.path.clone();
            let choice = GuiBrowserChoice::SetOccurrenceStructure { path, structure };
            actions.push(self.action(choice));
        }
    }
}

/// `Purchased` for the stored word `purchased`.
fn structure_name(stored: &str) -> String {
    let mut letters = stored.chars();
    let first = letters.next().map(|letter| letter.to_ascii_uppercase());
    first.into_iter().chain(letters).collect()
}

type OccPath = Vec<(u64, u64, usize)>;

/// Each switch of the menu, its present value, and the choice that changes it.
fn switches(row: &GuiBrowserOccurrence) -> [(&'static str, bool, GuiBrowserChoice); 4] {
    let p = || row.path.clone();
    [
        switch_visible(p(), row.hidden),
        switch_enabled(p(), row.disabled),
        switch_grounded(p(), row.grounded),
        switch_suppressed(p(), row.suppressed),
    ]
}

fn switch_visible(path: OccPath, hidden: bool) -> (&'static str, bool, GuiBrowserChoice) {
    (
        "Visibility",
        !hidden,
        GuiBrowserChoice::SetOccurrenceVisible {
            path,
            visible: hidden,
        },
    )
}

fn switch_enabled(path: OccPath, disabled: bool) -> (&'static str, bool, GuiBrowserChoice) {
    (
        "Enabled",
        !disabled,
        GuiBrowserChoice::SetOccurrenceEnabled {
            path,
            enabled: disabled,
        },
    )
}

fn switch_grounded(path: OccPath, grounded: bool) -> (&'static str, bool, GuiBrowserChoice) {
    (
        "Grounded",
        grounded,
        GuiBrowserChoice::SetOccurrenceGrounded {
            path,
            grounded: !grounded,
        },
    )
}

fn switch_suppressed(path: OccPath, suppressed: bool) -> (&'static str, bool, GuiBrowserChoice) {
    (
        "Suppress",
        suppressed,
        GuiBrowserChoice::SetOccurrenceSuppressed {
            path,
            suppressed: !suppressed,
        },
    )
}
