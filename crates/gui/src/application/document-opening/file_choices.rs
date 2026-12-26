// SPDX-License-Identifier: GPL-2.0-only
//! How a selected file should open. A new selection starts these again.
use crate::accessible_controls::AccessibleControls;
use imgui::Ui;
use std::path::Path;

const LAST_ACTIVE: &str = "Last Active";
const PRIMARY: &str = "Primary";
const SKIP_UNRESOLVED: &str = "Skip all unresolved files";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FileKind {
    Part,
    Assembly,
    Drawing,
    Other,
}
impl FileKind {
    pub(super) fn of(path: &str) -> Self {
        match Path::new(path).extension().and_then(|kind| kind.to_str()) {
            Some("opd") => Self::Part,
            Some("oad") => Self::Assembly,
            Some("odd") => Self::Drawing,
            _ => Self::Other,
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct FileChoices {
    express: bool,
    defer: bool,
    skip_unresolved: bool,
    design_view: usize,
}
impl FileChoices {
    /// This drawing should open with its updates deferred.
    pub(super) fn defers(&self) -> bool {
        self.defer
    }
    /// Apply the express choice only to an assembly file.
    pub(super) fn express_for(&self, path: &str) -> bool {
        self.express && FileKind::of(path) == FileKind::Assembly
    }
    pub(super) fn panel(&mut self, ui: &Ui, kind: FileKind, views: &[String]) {
        match kind {
            FileKind::Part => self.part_rows(ui, views),
            FileKind::Assembly => self.assembly_rows(ui, views),
            FileKind::Drawing => self.drawing_rows(ui),
            FileKind::Other => {}
        }
    }
    fn part_rows(&mut self, ui: &Ui, views: &[String]) {
        let state_label = format!("Model State: {PRIMARY}");
        ui.plain_text(&state_label);
        crate::accessibility::record_last_item(
            ui,
            crate::GuiAccessibleRole::StaticText,
            &state_label,
            true,
        );
        self.design_view_row(ui, views, true);
    }
    fn assembly_rows(&mut self, ui: &Ui, views: &[String]) {
        crate::accessibility::checkbox(ui, "Load in Express Mode", &mut self.express, true);
        let state_label = format!("Model State: {PRIMARY}");
        ui.plain_text(&state_label);
        crate::accessibility::record_last_item(
            ui,
            crate::GuiAccessibleRole::StaticText,
            &state_label,
            true,
        );
        let en = !self.express;
        let _express = ui.begin_disabled(self.express);
        self.design_view_row(ui, views, en);
        let pos_label = format!("Position View: {PRIMARY}");
        ui.plain_text(&pos_label);
        crate::accessibility::record_last_item(
            ui,
            crate::GuiAccessibleRole::StaticText,
            &pos_label,
            en,
        );
    }
    /// Deferring leaves nothing to resolve, so it takes the choice back as well.
    fn drawing_rows(&mut self, ui: &Ui) {
        if crate::accessibility::checkbox(ui, "Load in Defer Mode", &mut self.defer, true)
            && self.defer
        {
            self.skip_unresolved = false;
        }
        let en = !self.defer;
        let _deferred = ui.begin_disabled(self.defer);
        crate::accessibility::checkbox(ui, SKIP_UNRESOLVED, &mut self.skip_unresolved, en);
    }
    fn design_view_row(&mut self, ui: &Ui, views: &[String], enabled: bool) {
        let mut rows = vec![LAST_ACTIVE, PRIMARY];
        rows.extend(views.iter().map(String::as_str));
        let shown = rows.get(self.design_view).copied().unwrap_or(LAST_ACTIVE);
        let label = format!("Design View: {shown}");
        let chosen = crate::widget_abi::popup_choice(ui, &label, "##file-view", &rows);
        crate::accessibility::record_button(ui, &label, enabled);
        if let Some(row) = chosen {
            self.design_view = row;
        }
    }
}

/// The names of several selected files, as the name field shows them.
pub(super) fn quoted_names(names: &[String]) -> String {
    names
        .iter()
        .map(|name| format!("\"{name}\""))
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_files_kind_comes_from_its_extension() {
        assert_eq!(FileKind::of("/a/part.opd"), FileKind::Part);
        assert_eq!(FileKind::of("/a/set.oad"), FileKind::Assembly);
        assert_eq!(FileKind::of("/a/sheet.odd"), FileKind::Drawing);
        assert_eq!(FileKind::of("/a/notes.txt"), FileKind::Other);
    }
    #[test]
    fn express_loading_applies_only_to_an_assembly_with_the_option_selected() {
        let mut choices = FileChoices::default();
        assert!(!choices.express_for("gearbox.oad"));
        choices.express = true;
        assert!(choices.express_for("gearbox.oad"));
        assert!(!choices.express_for("part.opd"));
    }
}
