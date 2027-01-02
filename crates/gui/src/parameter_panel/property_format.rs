// SPDX-License-Identifier: GPL-2.0-only
//! How a parameter is written when it is exported as a custom property of the document.

use super::request_state::ParameterEditRequest;
use super::{GuiParameterTextField, GuiParameterTextTarget};
use crate::GuiParameterRow;
use crate::accessible_controls::AccessibleControls;
use imgui::Ui;
use oblikovati_api::wire::CustomPropertyFormatInfo;

const KINDS: [(&str, &str); 2] = [("Text", "text"), ("Number", "number")];
/// The caption of each precision, and its name in the API.
const PRECISIONS: [(&str, &str); 17] = [
    ("0", "zeroDecimalPlace"),
    ("0.1", "oneDecimalPlace"),
    ("0.12", "twoDecimalPlaces"),
    ("0.123", "threeDecimalPlaces"),
    ("0.1234", "fourDecimalPlaces"),
    ("0.12345", "fiveDecimalPlaces"),
    ("0.123456", "sixDecimalPlaces"),
    ("0.1234567", "sevenDecimalPlaces"),
    ("0.12345678", "eightDecimalPlaces"),
    ("0 (fraction)", "zeroFractional"),
    ("1/2", "halfFractional"),
    ("1/4", "quarterFractional"),
    ("1/8", "eighthsFractional"),
    ("1/16", "sixteenthsFractional"),
    ("1/32", "thirtySecondsFractional"),
    ("1/64", "sixtyFourthsFractional"),
    ("1/128", "oneTwentyEighthsFractional"),
];

#[derive(Clone, Debug, PartialEq)]
pub struct GuiParameterPropertyFormatEdit {
    pub target: GuiParameterTextTarget,
    pub request: u64,
    pub format: CustomPropertyFormatInfo,
}

#[derive(Default)]
pub(super) struct ParameterPropertyFormatEditor {
    target: Option<GuiParameterTextTarget>,
    dock_state: crate::dockable_lifecycle::DockableState,
    format: CustomPropertyFormatInfo,
    request: ParameterEditRequest<GuiParameterPropertyFormatEdit>,
}

impl crate::dockable_window::DockableWindow for ParameterPropertyFormatEditor {}

super::request_state::impl_parameter_modal_methods! {
    ParameterPropertyFormatEditor,
    title: "Custom Property Format",
    size: [360., 260.],
    edit: GuiParameterPropertyFormatEdit,
    action_variant: PropertyFormat,
    clear_extra: |this| this.format = CustomPropertyFormatInfo::default(),
    draw_fields: |this, ui| this.draw_fields(ui)
}

impl ParameterPropertyFormatEditor {
    pub(super) fn open(&mut self, document: u64, row: &GuiParameterRow) -> Result<(), String> {
        let format = row.detail.custom_property_format.as_deref();
        self.format = format.cloned().ok_or_else(|| {
            let name = &row.detail.parameter_info.name;
            format!("custom property format of {name:?}: expected a format, found none")
        })?;
        self.target = Some(GuiParameterTextTarget {
            document,
            parameter: row.parameter,
            field: GuiParameterTextField::Equation,
        });
        self.dock_state.set_open(true);
        self.request.retire();
        Ok(())
    }

    fn draw_fields(&mut self, ui: &Ui) {
        let format = &mut self.format;
        choose_name(ui, "Property Type", &KINDS, &mut format.property_type);
        ui.input_text("Units", &mut format.units).build();
        ui.tell_field("Units", &format.units);
        choose_name(ui, "Format", &PRECISIONS, &mut format.precision);
        ui.check_row("Units String", &mut format.show_units_string);
        ui.check_row("Leading Zeros", &mut format.show_leading_zeros);
        ui.check_row("Trailing Zeros", &mut format.show_trailing_zeros);
    }

    fn submit(&mut self) -> Result<Option<GuiParameterPropertyFormatEdit>, String> {
        if self.request.pending.is_some() {
            return Ok(None);
        }
        let target = self
            .target
            .ok_or("custom property format: expected a parameter")?;
        let request = self.request.prepare()?;
        let edit = GuiParameterPropertyFormatEdit {
            target,
            request,
            format: self.format.clone(),
        };
        self.request.publish(request, edit.clone())?;
        Ok(Some(edit))
    }
}

/// A list of captions for the names of the API. A name that is not in the list stays.
fn choose_name(ui: &Ui, label: &str, rows: &[(&str, &str)], name: &mut String) {
    let found = rows.iter().position(|(_, known)| known == name);
    let mut chosen = found.unwrap_or(rows.len());
    let shown = found.map_or(name.as_str(), |row| rows[row].0).to_owned();
    let captions: Vec<_> = rows.iter().map(|(caption, _)| *caption).collect();
    if ui.drop_list(label, shown).choose(&mut chosen, &captions) {
        *name = rows[chosen].1.to_owned();
    }
}

#[cfg(test)]
mod tests {
    use super::super::{GuiParameterAck, tests::parameter_view};
    use super::*;

    #[test]
    fn the_format_of_the_row_is_edited_and_closes_after_success() {
        let mut row = parameter_view().rows.remove(0);
        let mut editor = ParameterPropertyFormatEditor::default();
        let refusal = editor.open(7, &row).unwrap_err();
        assert!(refusal.contains("width"), "{refusal}");
        let format = CustomPropertyFormatInfo {
            property_type: "text".into(),
            precision: "threeDecimalPlaces".into(),
            ..Default::default()
        };
        row.detail.custom_property_format = Some(Box::new(format));
        editor.open(7, &row).unwrap();
        editor.format.units = "in".into();
        let edit = editor.submit().unwrap().unwrap();
        assert_eq!((edit.format.units.as_str(), edit.request), ("in", 1));
        assert_eq!(editor.submit().unwrap(), None);
        let refused = editor.acknowledge(&edit, Err("unit".into()));
        assert_eq!(refused, GuiParameterAck::Failed);
        let edit = editor.submit().unwrap().unwrap();
        assert_eq!(editor.acknowledge(&edit, Ok(())), GuiParameterAck::Applied);
        assert!(editor.target.is_none());
    }
}
