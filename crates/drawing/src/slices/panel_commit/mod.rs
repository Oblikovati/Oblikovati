// SPDX-License-Identifier: GPL-2.0-only
//! What OK does in the panel of a drawing command (#4399).

mod dimension;
mod table;
#[cfg(test)]
mod tests;

pub(super) use dimension::dimension_tool;

use super::wire::{dispatch_wire, encode_json, wire_err};
use crate::model::DrawingDocument;
use oblikovati_api::wire::{
    AddDrawingNoteArgs, METHOD_DRAWING_ADD_SHEET, METHOD_DRAWING_ANNOTATIONS_ADD_NOTE,
};
use oblikovati_command_core::{InteractiveTool, PanelControlSpec, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::DomainError;
use std::collections::BTreeMap;

/// The values of a panel: the defaults of its fields, the edits, and the picks.
struct PanelInput {
    spec: PropertyPanelSpec,
    picks: BTreeMap<String, PanelValue>,
}

impl PanelInput {
    fn of(tool: &dyn InteractiveTool) -> Self {
        Self {
            spec: tool.panel_spec(),
            picks: tool.commit_values(),
        }
    }

    /// The text that the panel shows in a field.
    fn shown(&self, id: &str) -> Result<&str, DomainError> {
        let mut controls = self.controls();
        controls
            .find_map(|control| shown_text(control, id))
            .ok_or_else(|| self.no_field(id, "text"))
    }

    fn is_checked(&self, id: &str) -> Result<bool, DomainError> {
        let checked = self.controls().find_map(|control| match control {
            PanelControlSpec::Toggle {
                id: own, checked, ..
            } if own == id => Some(*checked),
            _ => None,
        });
        checked.ok_or_else(|| self.no_field(id, "check"))
    }

    fn controls(&self) -> impl Iterator<Item = &PanelControlSpec> {
        let sections = self.spec.sections.iter();
        sections.flat_map(|section| &section.controls)
    }

    fn no_field(&self, id: &str, kind: &str) -> DomainError {
        let command = &self.spec.command_id;
        wire_err(command, format!("a {kind} field {id:?} in the panel"))
    }

    fn number<T: std::str::FromStr>(&self, id: &str, expected: &str) -> Result<T, DomainError> {
        let text = self.shown(id)?.trim();
        let refusal = |_| wire_err(id, format!("{expected}, got {text:?}"));
        text.parse().map_err(refusal)
    }

    /// The sheet position that the user clicked for a selector.
    fn point(&self, id: &str) -> Result<[f64; 2], DomainError> {
        let picked = match self.picks.get(id) {
            Some(PanelValue::Selection(tags)) => tags.first(),
            _ => None,
        };
        let position = picked.and_then(|tag| sheet_position(tag));
        position.ok_or_else(|| wire_err(id, format!("a click on the sheet, got {picked:?}")))
    }
}

fn shown_text<'a>(control: &'a PanelControlSpec, field: &str) -> Option<&'a str> {
    let (id, text) = match control {
        PanelControlSpec::TextInput { id, value, .. } => (id, value),
        PanelControlSpec::QuantityInput { id, expression, .. } => (id, expression),
        PanelControlSpec::EnumChoice { id, selected, .. } => (id, selected),
        _ => return None,
    };
    (id == field).then_some(text.as_str())
}

/// Read the tag that the tool records for a click on the sheet, for example `pt2:80.000,220.000`.
fn sheet_position(tag: &str) -> Option<[f64; 2]> {
    let (x, y) = tag.strip_prefix("pt2:")?.split_once(',')?;
    Some([x.parse().ok()?, y.parse().ok()?])
}

pub(super) fn commit_panel(
    doc: &mut DrawingDocument,
    tool: &dyn InteractiveTool,
    source: Option<&str>,
) -> Result<String, DomainError> {
    let input = PanelInput::of(tool);
    match tool.command_id() {
        "Drawing.AddSheet" => add_sheet(doc, &input),
        "Drawing.AddNote" => add_note(doc, &input, None),
        "Drawing.LeaderText" => add_note(doc, &input, Some(input.point("arrow")?)),
        "Drawing.GeneralTable" => table::add_table(doc, &input, source),
        "Drawing.GeneralDimension" => dimension::edit(doc, &input, tool.launch_mode()),
        other => Err(wire_err(
            "commit",
            format!("a command that can put an item on the sheet from its panel, got {other:?}"),
        )),
    }
}

fn add_sheet(doc: &mut DrawingDocument, input: &PanelInput) -> Result<String, DomainError> {
    let request = serde_json::json!({
        "name": input.shown("name")?,
        "size": input.shown("size")?.to_ascii_lowercase(),
        "orientation": input.shown("orientation")?.to_ascii_lowercase(),
    });
    let request = encode_json(&request)?;
    dispatch_wire(doc, None, &[], METHOD_DRAWING_ADD_SHEET, &request)?;
    Ok("Added drawing sheet".into())
}

fn add_note(
    doc: &mut DrawingDocument,
    input: &PanelInput,
    arrow: Option<[f64; 2]>,
) -> Result<String, DomainError> {
    let [xmm, ymm] = input.point("anchor")?;
    // The API reads a leader at (0, 0) as no leader.
    let [leader_xmm, leader_ymm] = arrow.unwrap_or_default();
    let request = AddDrawingNoteArgs {
        name: String::new(),
        xmm,
        ymm,
        text: input.shown("text")?.to_owned(),
        leader_xmm,
        leader_ymm,
    };
    let request = encode_json(&request)?;
    let method = METHOD_DRAWING_ANNOTATIONS_ADD_NOTE;
    dispatch_wire(doc, None, &[], method, &request)?;
    Ok("Added a note to the sheet".into())
}
