// SPDX-License-Identifier: GPL-2.0-only
//! Which rows the Parameters window shows: a text and a class of parameters.

use crate::GuiParameterRow;
use crate::accessible_controls::AccessibleControls;
use imgui::Ui;

const CLASSES: [&str; 6] = ["All", "Key", "Non-Key", "Renamed", "Exported", "Unused"];
const CLASS_WIDTH: f32 = 130.;

#[derive(Default)]
pub(super) struct RowSearch {
    pub(super) text: String,
    /// The index in `CLASSES`.
    pub(super) class: usize,
}

impl RowSearch {
    pub(super) fn draw(&mut self, ui: &Ui) {
        ui.set_next_item_width(CLASS_WIDTH);
        ui.drop_list("##parameter-class", CLASSES[self.class])
            .name("Filter")
            .choose(&mut self.class, &CLASSES);
        ui.same_line();
        ui.set_next_item_width(-1.);
        ui.input_text("##parameter-search", &mut self.text).build();
        ui.tell_field("Search parameters", &self.text);
    }

    pub(super) fn admits(&self, row: &GuiParameterRow, section: &str) -> bool {
        in_section(row, section) && self.admits_class(row) && self.admits_text(row)
    }

    fn admits_class(&self, row: &GuiParameterRow) -> bool {
        match CLASSES[self.class] {
            "Key" => row.detail.is_key,
            "Non-Key" => !row.detail.is_key,
            "Renamed" => row.detail.renamed,
            "Exported" => row.detail.exposed_as_property,
            "Unused" => is_unused(row),
            _ => true,
        }
    }

    fn admits_text(&self, row: &GuiParameterRow) -> bool {
        let wanted = self.text.trim().to_lowercase();
        let info = &row.detail.parameter_info;
        let texts = [&info.name, &info.expression, &row.detail.comment];
        texts
            .iter()
            .any(|text| text.to_lowercase().contains(&wanted))
    }
}

fn in_section(row: &GuiParameterRow, section: &str) -> bool {
    match (row.detail.parameter_info.kind.as_str(), section) {
        ("user" | "reference", section) => row.detail.parameter_info.kind == section,
        (_, section) => section == "model",
    }
}

/// A user parameter that no parameter and no feature reads.
pub(super) fn is_unused(row: &GuiParameterRow) -> bool {
    let readers = row.detail.dependents.as_deref().unwrap_or_default();
    row.detail.parameter_info.kind == "user"
        && readers.is_empty()
        && row.feature_consumers.is_empty()
}

#[cfg(test)]
#[path = "row_filter/tests.rs"]
mod tests;
