// SPDX-License-Identifier: GPL-2.0-only
//! The values that a drawing gives to the panel of a view: a free identifier, and the scale and the
//! style of the parent while they are linked (#4434).

use super::{
    spec_view_fields::{FIXED_FIELDS, label_of_style},
    wire::{find_view, next_view_name, style_name, wire_err},
};
use crate::model::{
    DEFAULT_OVERLAY_LABEL_FORMAT, DrawingBaseViewDefinition, DrawingDocument, format_scale,
    next_detail_identifier,
};
use oblikovati_command_core::{
    InteractiveTool, PanelControlSpec, PanelValue, PropertyPanelSpec, ToolLaunchMode,
    ToolStepOutcome,
};
use oblikovati_foundation::DomainError;
use std::collections::BTreeMap;

/// The title of the editor of a view, and of a new base view.
pub(super) const TITLE: &str = "Drawing View";
const VIEW_COMMANDS: &[&str] = &[
    "Drawing.BaseView",
    "Drawing.ProjectedView",
    "Drawing.SectionView",
    "Drawing.DetailView",
    "Drawing.AuxiliaryView",
];
/// A detail starts with this multiple of the scale of its parent.
pub(super) const DETAIL_SCALE: f64 = 2.0;

pub(super) fn makes_a_view(command: &str) -> bool {
    VIEW_COMMANDS.contains(&command)
}

/// Only a new base view selects a model, and only it makes more views at the same time.
fn adapt_model(panel: &mut PropertyPanelSpec, mode: ToolLaunchMode) {
    let is_base = panel.command_id == "Drawing.BaseView";
    match (mode == ToolLaunchMode::Create, is_base) {
        // The user finds the file of the model in a dialog, or types its name in the field above.
        (true, true) => add_button(panel, "model", ("browse", "Browse")),
        (true, false) => {
            remove(panel, "model");
            remove(panel, "model_state");
        }
        (false, _) => {
            remove(panel, "projected");
            panel.set_enabled("model", false);
        }
    }
}

/// Lock the fields that a parent or the application controls.
pub(super) fn adapt(panel: &mut PropertyPanelSpec, mode: ToolLaunchMode) {
    adapt_model(panel, mode);
    add_button(panel, "label", ("edit_label", "Edit View Label"));
    lock_section(panel);
    lock_detail(panel);
    let links = [
        ("scale_link", "scale"),
        ("style_link", "style"),
        ("align_base", "definition_base"),
        ("align_base", "justification"),
    ];
    for (link, field) in links {
        let is_linked = is_checked(panel, link);
        panel.set_enabled(field, !is_linked);
    }
    if panel.command_id == "Drawing.DetailView" {
        // The fence on the parent gives the middle of a detail.
        panel.set_enabled("justification", false);
    }
}

/// Lock the fields without an effect, and those that a different field of a section controls.
pub(super) fn lock_section(panel: &mut PropertyPanelSpec) {
    for field in FIXED_FIELDS {
        panel.set_enabled(field, false);
    }
    let has_distance = chosen(panel, "depth") == Some("Distance");
    panel.set_enabled("depth_mm", has_distance);
    let has_slice = is_checked(panel, "include_slice");
    panel.set_enabled("only_cut", has_slice);
}

/// Only a smooth cutout has a boundary, and only a boundary has a connection line.
pub(super) fn lock_detail(panel: &mut PropertyPanelSpec) {
    panel.set_enabled("attach_fence", false);
    let is_smooth = chosen(panel, "cutout") == Some("Smooth");
    panel.set_enabled("full_boundary", is_smooth);
    let has_boundary = is_smooth && is_checked(panel, "full_boundary");
    panel.set_enabled("connection_line", has_boundary);
}

fn chosen<'a>(panel: &'a PropertyPanelSpec, field: &str) -> Option<&'a str> {
    let mut controls = panel.sections.iter().flat_map(|section| &section.controls);
    controls.find_map(|control| match control {
        PanelControlSpec::EnumChoice { id, selected, .. } if id == field => Some(selected.as_str()),
        _ => None,
    })
}

/// Put a button below a field.
pub(super) fn add_button(panel: &mut PropertyPanelSpec, field: &str, (id, label): (&str, &str)) {
    for section in &mut panel.sections {
        let above = section.controls.iter().position(|it| it.id() == field);
        let Some(above) = above else {
            continue;
        };
        let button = PanelControlSpec::Button {
            id: id.into(),
            label: label.into(),
            enabled: true,
        };
        section.controls.insert(above + 1, button);
    }
}

pub(super) fn remove(panel: &mut PropertyPanelSpec, field: &str) {
    for section in &mut panel.sections {
        section.controls.retain(|control| control.id() != field);
    }
}

pub(super) fn is_checked(panel: &PropertyPanelSpec, field: &str) -> bool {
    let controls = panel.sections.iter().flat_map(|section| &section.controls);
    let mut toggles = controls.filter_map(|control| match control {
        PanelControlSpec::Toggle { id, checked, .. } => Some((id, *checked)),
        _ => None,
    });
    toggles.any(|(id, checked)| id == field && checked)
}

/// A list or a group of buttons shows this choice.
pub(super) fn is_chosen(panel: &PropertyPanelSpec, field: &str, choice: &str) -> bool {
    let mut controls = panel.sections.iter().flat_map(|section| &section.controls);
    controls.any(|control| match control {
        PanelControlSpec::EnumChoice { id, selected, .. } => id == field && selected == choice,
        _ => false,
    })
}

/// A new view starts with a free identifier, and a new base view with the model in the middle of
/// the sheet.
pub(super) fn start(
    doc: &DrawingDocument,
    tool: &mut dyn InteractiveTool,
    model: Option<&str>,
) -> Result<(), DomainError> {
    let command = tool.command_id().to_owned();
    if !makes_a_view(&command) || tool.launch_mode() != ToolLaunchMode::Create {
        return Ok(());
    }
    let name = match command.as_str() {
        "Drawing.SectionView" | "Drawing.DetailView" => next_letter(doc),
        _ => next_view_name(doc, ""),
    };
    give(tool, "name", PanelValue::Text(name))?;
    if command == "Drawing.BaseView" {
        start_base_view(doc, tool, model)?;
    }
    Ok(())
}

fn start_base_view(
    doc: &DrawingDocument,
    tool: &mut dyn InteractiveTool,
    model: Option<&str>,
) -> Result<(), DomainError> {
    let [width, height] = doc.sheets()[doc.active_sheet()]
        .dimensions_mm()
        .map_err(|cause| wire_err("sheet", cause))?;
    let middle = format!("pt2:{},{}", width / 2.0, height / 2.0);
    give(tool, "placement", PanelValue::Selection(vec![middle]))?;
    if let Some(model) = model {
        give(tool, "model", PanelValue::Text(model.to_owned()))?;
    }
    Ok(())
}

/// Sections and details use one sequence of letters.
fn next_letter(doc: &DrawingDocument) -> String {
    let views = &doc.sheets()[doc.active_sheet()].views;
    let has_letter =
        |view: &&DrawingBaseViewDefinition| view.section.is_some() || view.detail.is_some();
    let used = views.iter().filter(has_letter);
    next_detail_identifier(used.map(DrawingBaseViewDefinition::display_identifier))
}

/// The value of the hidden field for the type of the model.
pub(super) const ASSEMBLY: &str = "assembly";

/// The type of the model of a view, from the file name that the drawing keeps.
pub(super) fn model_kind(doc: &DrawingDocument, view: &DrawingBaseViewDefinition) -> &'static str {
    let views = &doc.sheets()[doc.active_sheet()].views;
    let name = view.resolved_model_reference(views, doc.model_reference());
    let is_assembly = name.to_ascii_lowercase().ends_with(".oad");
    if is_assembly { ASSEMBLY } else { "part" }
}

fn tell_model_kind(
    doc: &DrawingDocument,
    tool: &mut dyn InteractiveTool,
) -> Result<(), DomainError> {
    let values = tool.commit_values();
    let Some(PanelValue::Selection(tags)) = values.get("view") else {
        return Ok(());
    };
    let Some(name) = tags.first().and_then(|tag| tag.strip_prefix("view:")) else {
        return Ok(());
    };
    let view = find_view(doc, doc.active_sheet(), name)?;
    let kind = PanelValue::Text(model_kind(doc, view).to_owned());
    give(tool, "model_kind", kind)
}

/// Give the linked fields the values that the parent has now.
pub(super) fn follow_parent(
    doc: &DrawingDocument,
    tool: &mut dyn InteractiveTool,
) -> Result<(), DomainError> {
    if tool.command_id() == "Drawing.BreakOutView" {
        return tell_model_kind(doc, tool);
    }
    let values = tool.commit_values();
    if tool.command_id() == "Drawing.OverlayView" && !values.contains_key("label_text") {
        let text = PanelValue::Text(DEFAULT_OVERLAY_LABEL_FORMAT.into());
        return give(tool, "label_text", text);
    }
    let parent = parent_name(&values).filter(|_| makes_a_view(tool.command_id()));
    let Some(parent) = parent else {
        return Ok(());
    };
    let parent = find_view(doc, doc.active_sheet(), parent)?;
    show_linked(doc, tool, parent, values.contains_key("scale"))
}

fn parent_name(values: &BTreeMap<String, PanelValue>) -> Option<&str> {
    let Some(PanelValue::Selection(tags)) = values.get("parent") else {
        return None;
    };
    tags.first()?.strip_prefix("view:")
}

/// Show the scale and the style of `parent` in the fields that are linked to it. A detail without a
/// scale of its own starts with an enlargement.
fn show_linked(
    doc: &DrawingDocument,
    tool: &mut dyn InteractiveTool,
    parent: &DrawingBaseViewDefinition,
    has_scale: bool,
) -> Result<(), DomainError> {
    let panel = tool.panel_spec();
    if is_checked(&panel, "scale_link") {
        set_scale(tool, parent.scale)?;
    } else if !has_scale {
        set_scale(tool, parent.scale * DETAIL_SCALE)?;
    }
    if is_checked(&panel, "style_link") {
        show_style(doc, tool, parent)?;
    }
    Ok(())
}

/// Show the style that `parent` has; it can come from the parent of the parent.
fn show_style(
    doc: &DrawingDocument,
    tool: &mut dyn InteractiveTool,
    parent: &DrawingBaseViewDefinition,
) -> Result<(), DomainError> {
    let views = &doc.sheets()[doc.active_sheet()].views;
    match label_of_style(style_name(parent.resolved_style(views))) {
        Some(label) => give(tool, "style", PanelValue::Choice(label.to_owned())),
        None => Ok(()),
    }
}

/// Give a value to a field. A field that refuses it is a fault of the panel, not of the user.
fn give(tool: &mut dyn InteractiveTool, field: &str, value: PanelValue) -> Result<(), DomainError> {
    match tool.on_panel_edit(field, value) {
        ToolStepOutcome::Rejected { reason } => Err(wire_err(field, reason)),
        _ => Ok(()),
    }
}

fn set_scale(tool: &mut dyn InteractiveTool, scale: f64) -> Result<(), DomainError> {
    give(tool, "scale", PanelValue::Text(shown_scale(scale)))
}

/// A scale as a ratio, for example `1:4`, or as a number when a ratio cannot give it exactly.
pub(super) fn shown_scale(scale: f64) -> String {
    let ratio = format_scale(scale);
    if parse_scale(&ratio) == Some(scale) {
        ratio
    } else {
        scale.to_string()
    }
}

/// Read a scale as a number or as a ratio, for example `0.5` or `1:2`.
pub(super) fn parse_scale(text: &str) -> Option<f64> {
    let (up, down) = text.split_once(':').unwrap_or((text, "1"));
    let (up, down): (f64, f64) = up.trim().parse().ok().zip(down.trim().parse().ok())?;
    let scale = up / down;
    (scale.is_finite() && scale > 0.0).then_some(scale)
}

#[cfg(test)]
#[path = "view_panel_tests.rs"]
mod tests;
