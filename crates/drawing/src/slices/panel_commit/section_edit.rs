// SPDX-License-Identifier: GPL-2.0-only
//! The two windows that the menu of a cutting line opens: the depth of the section, and the form of
//! one arrowhead (#4434).

use super::{
    PanelInput,
    view_values::{choice, cut_field_values, view_at},
    views::cut_values,
};
use crate::{
    model::{
        DrawingBaseViewDefinition, DrawingDocument, DrawingSectionPropertiesEdit,
        DrawingSectionSpec, SectionArrowheadStyle,
    },
    slices::{
        spec::{DrawingSliceMeta, DrawingSliceSpec, SectionBlueprint},
        spec_view_fields::{SECTION_ARROWHEAD, SECTION_PROPERTIES},
        tool::DrawingInteractiveTool,
        wire::{find_view, wire_err},
    },
};
use oblikovati_api::types::SMALL_ICON_BUTTON;
use oblikovati_command_core::{InteractiveTool, PanelValue, ToolLaunchMode};
use oblikovati_foundation::{DomainError, FeatureId};
use std::collections::BTreeMap;

/// Tells which end of the line has the arrowhead; the window does not show it.
const IS_FIRST: &str = "is_first";
const PROPERTIES_SPEC: DrawingSliceSpec = menu_spec(
    "Drawing.EditSection",
    "Section Properties",
    SECTION_PROPERTIES,
);
const ARROWHEAD_SPEC: DrawingSliceSpec = menu_spec(
    "Drawing.SectionArrowhead",
    "Change Arrowhead",
    SECTION_ARROWHEAD,
);

/// A window that only a menu opens has no ribbon button, no shortcut, and no command word.
pub(super) const fn menu_spec(
    command_id: &'static str,
    label: &'static str,
    sections: &'static [SectionBlueprint],
) -> DrawingSliceSpec {
    DrawingSliceSpec {
        meta: menu_meta(command_id, label),
        sections,
        primary_quantity_id: None,
    }
}

const fn menu_meta(command_id: &'static str, label: &'static str) -> DrawingSliceMeta {
    DrawingSliceMeta {
        command_id,
        label,
        tab: "",
        category: "",
        alias: "",
        primary_word: "",
        aliases: &[],
        syntax: "",
        prompt: label,
        options: &["DONE"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 0,
        wire_endpoints: &[],
    }
}

/// The depth of a section of the active sheet, as the section has it now.
pub(in crate::slices) fn section_tool(
    doc: &DrawingDocument,
    name: &str,
) -> Result<Box<dyn InteractiveTool>, DomainError> {
    let (mode, section) = section_on_sheet(doc, name)?;
    let tool = DrawingInteractiveTool::new(&PROPERTIES_SPEC, mode);
    Ok(Box::new(tool.with_values(cut_field_values(section))))
}

/// The form of the first or of the last arrowhead of a cutting line.
pub(in crate::slices) fn arrowhead_tool(
    doc: &DrawingDocument,
    name: &str,
    is_first: bool,
) -> Result<Box<dyn InteractiveTool>, DomainError> {
    let (mode, section) = section_on_sheet(doc, name)?;
    let style = if is_first {
        section.first_arrowhead
    } else {
        section.second_arrowhead
    };
    let values = BTreeMap::from([
        ("arrowhead".to_owned(), choice(style.label())),
        (IS_FIRST.to_owned(), PanelValue::Toggle(is_first)),
    ]);
    let tool = DrawingInteractiveTool::new(&ARROWHEAD_SPEC, mode);
    Ok(Box::new(tool.with_values(values)))
}

pub(in crate::slices) fn reverse_section(
    doc: &mut DrawingDocument,
    name: &str,
) -> Result<(), DomainError> {
    let (_, section) = section_on_sheet(doc, name)?;
    let edit = DrawingSectionPropertiesEdit {
        reversed: Some(!section.reversed),
        ..DrawingSectionPropertiesEdit::default()
    };
    edit_on_sheet(doc, name, edit)
}

pub(in crate::slices) fn show_section_line(
    doc: &mut DrawingDocument,
    name: &str,
    entire: bool,
) -> Result<(), DomainError> {
    let edit = DrawingSectionPropertiesEdit {
        show_entire_line: Some(entire),
        ..DrawingSectionPropertiesEdit::default()
    };
    edit_on_sheet(doc, name, edit)
}

fn edit_on_sheet(
    doc: &mut DrawingDocument,
    name: &str,
    edit: DrawingSectionPropertiesEdit,
) -> Result<(), DomainError> {
    let changed = doc.edit_section_properties(doc.active_sheet(), name, edit);
    changed
        .map_err(|cause| wire_err("section", cause))
        .map(|_| ())
}

pub(super) fn commit(
    doc: &mut DrawingDocument,
    input: &PanelInput,
    mode: ToolLaunchMode,
) -> Result<String, DomainError> {
    change(doc, mode, cut_values(input)?)
}

pub(super) fn commit_arrowhead(
    doc: &mut DrawingDocument,
    input: &PanelInput,
    mode: ToolLaunchMode,
) -> Result<String, DomainError> {
    let label = input.shown("arrowhead")?;
    let mut styles = SectionArrowheadStyle::ALL.into_iter();
    let style = styles.find(|style| style.label() == label);
    let refusal = || wire_err("arrowhead", format!("a style of the list, got {label:?}"));
    let style = Some(style.ok_or_else(refusal)?);
    let is_first = input.picks.get(IS_FIRST) == Some(&PanelValue::Toggle(true));
    let mut edit = DrawingSectionPropertiesEdit::default();
    if is_first {
        edit.first_arrowhead = style;
    } else {
        edit.second_arrowhead = style;
    }
    change(doc, mode, edit)
}

fn change(
    doc: &mut DrawingDocument,
    mode: ToolLaunchMode,
    edit: DrawingSectionPropertiesEdit,
) -> Result<String, DomainError> {
    let ToolLaunchMode::Edit { target_id } = mode else {
        return Err(wire_err("section", "a section of the drawing, got none"));
    };
    let (sheet, view) = view_at(doc, target_id.raw())?;
    let name = view.name.clone();
    let changed = doc.edit_section_properties(sheet, &name, edit);
    changed.map_err(|cause| wire_err("section", cause))?;
    Ok(format!("Changed section {name}"))
}

/// A section of the active sheet, and the mode that names it.
fn section_on_sheet<'a>(
    doc: &'a DrawingDocument,
    name: &str,
) -> Result<(ToolLaunchMode, &'a DrawingSectionSpec), DomainError> {
    let refusal = || wire_err("section", format!("a section of the sheet, got {name:?}"));
    let (mode, view) = view_on_sheet(doc, name)?;
    Ok((mode, view.section.as_ref().ok_or_else(refusal)?))
}

/// A view of the active sheet, and the mode that names it.
pub(super) fn view_on_sheet<'a>(
    doc: &'a DrawingDocument,
    name: &str,
) -> Result<(ToolLaunchMode, &'a DrawingBaseViewDefinition), DomainError> {
    let view = find_view(doc, doc.active_sheet(), name)?;
    let views = &doc.sheets()[doc.active_sheet()].views;
    let index = views.iter().take_while(|own| own.name != name).count();
    let before = &doc.sheets()[..doc.active_sheet()];
    let before: usize = before.iter().map(|sheet| sheet.views.len()).sum();
    let target_id = FeatureId::new((before + index + 1) as u64)?;
    Ok((ToolLaunchMode::Edit { target_id }, view))
}
