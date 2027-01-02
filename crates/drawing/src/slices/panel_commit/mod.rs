// SPDX-License-Identifier: GPL-2.0-only
//! What OK does in the panel of a drawing command (#4399).

mod break_outs;
mod breaks;
mod detail_edit;
#[cfg(test)]
mod detail_edit_tests;
mod dimension;
mod dimension_arrow;
#[cfg(test)]
mod dimension_arrow_tests;
mod items;
#[cfg(test)]
mod items_tests;
mod notes;
mod ordinate_edit;
mod overlays;
mod section_edit;
#[cfg(test)]
mod section_edit_tests;
mod sheet;
#[cfg(test)]
mod sheet_tests;
mod table;
#[cfg(test)]
mod tests;
pub(super) mod unit_attributes;
#[cfg(test)]
mod unit_attributes_tests;
mod view_changes;
mod view_links;
mod view_values;
mod views;
#[cfg(test)]
mod views_tests;

pub(super) use detail_edit::detail_tool;
pub(super) use dimension::{apply_display, dimension_tool, places_of};
pub(super) use dimension_arrow::{dimension_arrowhead_tool, leader_arrowhead_tool};
pub(super) use items::item_tool;
pub(super) use notes::{note_tool, turn_note};
pub(super) use section_edit::{arrowhead_tool, reverse_section, section_tool, show_section_line};
pub(super) use sheet::{CORNERS, format_tool, sheet_tool};
pub(super) use table::HEADINGS;
pub(super) use unit_attributes::unit_attributes_tool;
pub(super) use view_values::view_tool;

use super::wire::{encode_json, wire_err};
use crate::model::DrawingDocument;
use crate::slices::DrawingCommandSlice;
use oblikovati_api::wire::{AddCenterlinesArgs, METHOD_DRAWING_ANNOTATIONS_ADD_CENTERLINES};
use oblikovati_command_core::{
    InteractiveTool, PanelControlSpec, PanelValue, PropertyPanelSpec, ToolLaunchMode,
};
use oblikovati_foundation::DomainError;
use std::collections::BTreeMap;

type Values = BTreeMap<String, PanelValue>;

/// The values of a panel: the defaults of its fields, the edits, and the picks.
struct PanelInput {
    spec: PropertyPanelSpec,
    picks: BTreeMap<String, PanelValue>,
    is_create: bool,
}

impl PanelInput {
    fn of(tool: &dyn InteractiveTool) -> Self {
        Self {
            spec: tool.panel_spec(),
            picks: tool.commit_values(),
            is_create: tool.launch_mode() == ToolLaunchMode::Create,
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

    /// A positive length in millimetres.
    fn length(&self, id: &str) -> Result<f64, DomainError> {
        let expected = "a positive number of millimetres";
        let value: f64 = self.number(id, expected)?;
        let is_length = value.is_finite() && value > 0.0;
        let refusal = || wire_err(id, format!("{expected}, got {value}"));
        is_length.then_some(value).ok_or_else(refusal)
    }

    fn picked(&self, id: &str) -> Option<&str> {
        match self.picks.get(id) {
            Some(PanelValue::Selection(tags)) => tags.first().map(String::as_str),
            _ => None,
        }
    }

    /// The name of the change that the panel opened; empty in the panel of a new one.
    fn item_name(&self) -> &str {
        match self.picks.get("item") {
            Some(PanelValue::Text(name)) => name,
            _ => "",
        }
    }

    /// The name of the view that the user clicked for a selector.
    fn view(&self, id: &str) -> Result<&str, DomainError> {
        let picked = self.picked(id);
        let name = picked.and_then(|tag| tag.strip_prefix("view:"));
        name.ok_or_else(|| wire_err(id, format!("a click on a view, got {picked:?}")))
    }

    /// The view and the name of the sketch that the user clicked for a selector.
    fn sketch(&self, id: &str) -> Result<(&str, &str), DomainError> {
        let picked = self.picked(id);
        // The name of a view can contain a slash, and the name of a sketch cannot.
        let names = picked.and_then(|tag| tag.strip_prefix("sketch:")?.rsplit_once('/'));
        names.ok_or_else(|| wire_err(id, format!("a click on a sketch, got {picked:?}")))
    }

    /// The view, and the position on the sheet, of the hole that the user clicked for a selector.
    fn hole(&self, id: &str) -> Result<(&str, [f64; 2]), DomainError> {
        let picked = self.picked(id);
        let hole = picked.and_then(|tag| {
            let (view, at) = tag.strip_prefix("hole:")?.rsplit_once('/')?;
            Some((view, sheet_position(at)?))
        });
        hole.ok_or_else(|| wire_err(id, format!("a click on a hole, got {picked:?}")))
    }

    fn shows_assembly(&self) -> bool {
        crate::slices::panel_rules::shows_assembly(&self.picks)
    }

    /// The straight curve that the user clicked for a selector.
    fn line(&self, id: &str) -> Result<[[f64; 2]; 2], DomainError> {
        let picked = self.picked(id);
        let ends = picked.and_then(|tag| {
            let (start, end) = tag.strip_prefix("line:")?.split_once(';')?;
            Some([sheet_position(start)?, sheet_position(end)?])
        });
        ends.ok_or_else(|| wire_err(id, format!("a click on a straight edge, got {picked:?}")))
    }

    /// The sheet position that the user clicked for a selector.
    fn point(&self, id: &str) -> Result<[f64; 2], DomainError> {
        clicked_point(id, self.picked(id))
    }

    /// All sheet positions of a selector that takes more than one click.
    fn points(&self, id: &str) -> Result<Vec<[f64; 2]>, DomainError> {
        let Some(PanelValue::Selection(tags)) = self.picks.get(id) else {
            return Ok(Vec::new());
        };
        tags.iter()
            .map(|tag| clicked_point(id, Some(tag)))
            .collect()
    }
}

fn clicked_point(id: &str, tag: Option<&str>) -> Result<[f64; 2], DomainError> {
    let position = tag.and_then(|tag| sheet_position(tag.strip_prefix("pt2:")?));
    position.ok_or_else(|| wire_err(id, format!("a click on the sheet, got {tag:?}")))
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

/// Read a position in millimetres, for example `80.000,220.000`.
fn sheet_position(text: &str) -> Option<[f64; 2]> {
    let (x, y) = text.split_once(',')?;
    Some([x.parse().ok()?, y.parse().ok()?])
}

pub(super) fn break_guide(
    tool: &dyn InteractiveTool,
    corners: [[f64; 2]; 2],
    at: [f64; 2],
) -> Result<Vec<Vec<[f64; 2]>>, DomainError> {
    breaks::guide(&PanelInput::of(tool), corners, at)
}

pub(super) fn commit_panel(
    doc: &mut DrawingDocument,
    tool: &dyn InteractiveTool,
    source: Option<&str>,
) -> Result<String, DomainError> {
    let input = PanelInput::of(tool);
    let mode = tool.launch_mode();
    if let Some(res) = try_commit_sheet_or_view(doc, tool.command_id(), &input, mode, source) {
        return res;
    }
    commit_panel_annotation(doc, tool.command_id(), &input, mode)
}

fn try_commit_sheet_or_view(
    doc: &mut DrawingDocument,
    cmd: &str,
    input: &PanelInput,
    mode: ToolLaunchMode,
    source: Option<&str>,
) -> Option<Result<String, DomainError>> {
    Some(match cmd {
        "Drawing.AddSheet" => sheet::commit(doc, input, mode),
        "Drawing.CreateSheetFormat" => sheet::commit_format(doc, input, mode),
        "Drawing.AddNote" => notes::commit_note(doc, input, mode),
        "Drawing.LeaderText" => notes::commit_leader(doc, input, mode),
        "Drawing.GeneralTable" => table::add_table(doc, input, source),
        "Drawing.EditSection" => section_edit::commit(doc, input, mode),
        "Drawing.EditDetail" => detail_edit::commit(doc, input, mode),
        _ if is_view_command(cmd) => views::commit(doc, input, mode),
        _ => return None,
    })
}

fn is_view_command(cmd: &str) -> bool {
    matches!(
        cmd,
        "Drawing.BaseView"
            | "Drawing.ProjectedView"
            | "Drawing.SectionView"
            | "Drawing.DetailView"
            | "Drawing.AuxiliaryView"
    )
}

fn commit_panel_annotation(
    doc: &mut DrawingDocument,
    cmd: &str,
    input: &PanelInput,
    mode: ToolLaunchMode,
) -> Result<String, DomainError> {
    if let Some(res) = try_commit_view_modifier(doc, cmd, input, mode) {
        return res;
    }
    match cmd {
        "Drawing.SectionArrowhead" => section_edit::commit_arrowhead(doc, input, mode),
        ordinate_edit::COMMAND => ordinate_edit::commit(doc, input, mode),
        dimension_arrow::COMMAND => dimension_arrow::commit(doc, input, mode),
        unit_attributes::COMMAND => unit_attributes::commit(doc, input, mode),
        "Drawing.GeneralDimension" => dimension::edit(doc, input, mode),
        other => Err(unsupported_panel_command(other)),
    }
}

fn unsupported_panel_command(other: &str) -> DomainError {
    wire_err(
        "commit",
        format!("a command that can put an item on the sheet from its panel, got {other:?}"),
    )
}

fn try_commit_view_modifier(
    doc: &mut DrawingDocument,
    cmd: &str,
    input: &PanelInput,
    mode: ToolLaunchMode,
) -> Option<Result<String, DomainError>> {
    Some(match cmd {
        "Drawing.BreakView" => breaks::commit(doc, input, mode),
        "Drawing.BreakOutView" => break_outs::commit(doc, input, mode),
        "Drawing.SliceView" => view_changes::commit_slice(doc, input, mode),
        "Drawing.AddCenterline" => add_centerlines(doc, input),
        "Drawing.SetModelReference" => set_model(doc, input),
        "Drawing.SetStandard" => set_standard(doc, input),
        "Drawing.OverlayView" => overlays::commit(doc, input, mode),
        _ => return None,
    })
}

fn add_centerlines(doc: &mut DrawingDocument, input: &PanelInput) -> Result<String, DomainError> {
    let view_name = input.view("view")?.to_owned();
    let done = format!("Added center lines to view {view_name}");
    let name = String::new();
    let request = encode_json(&AddCenterlinesArgs { name, view_name })?;
    let method = METHOD_DRAWING_ANNOTATIONS_ADD_CENTERLINES;
    DrawingCommandSlice::dispatch_wire(doc, None, method, &request).map(|_| done)
}

fn set_model(doc: &mut DrawingDocument, input: &PanelInput) -> Result<String, DomainError> {
    let model = input.shown("model")?.trim();
    if model.is_empty() {
        let expected = "the file of a part or an assembly, got an empty name";
        return Err(wire_err("model", expected));
    }
    doc.set_model_reference(model)
        .map_err(|cause| wire_err("model", cause))?;
    Ok(format!("The drawing shows {model}"))
}

fn set_standard(doc: &mut DrawingDocument, input: &PanelInput) -> Result<String, DomainError> {
    let standard = input.shown("standard")?;
    doc.set_drafting_standard(standard)
        .map_err(|cause| wire_err("standard", cause))?;
    Ok(format!("The drafting standard is {standard}"))
}
