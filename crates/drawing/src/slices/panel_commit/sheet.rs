// SPDX-License-Identifier: GPL-2.0-only
//! The panel of a sheet: OK makes a new sheet, or changes the paper of the sheet (#4427).

use super::PanelInput;
use crate::{
    model::{DrawingDocument, DrawingSheetEdit, DrawingSheetRecipe},
    slices::{
        DrawingCommandKind,
        sheet_paper::{self, PAPER_SIZES},
        spec_table::spec_for,
        tool::DrawingInteractiveTool,
        wire::wire_err,
    },
};
use oblikovati_command_core::{InteractiveTool, PanelValue, ToolLaunchMode};
use oblikovati_foundation::{DomainError, FeatureId};

/// The corners of the title block, in the order of the paper: the upper row and the lower row.
const CORNER_NAMES: [(&str, &str); 4] = [
    ("Upper Left", "topLeft"),
    ("Upper Right", "topRight"),
    ("Lower Left", "bottomLeft"),
    ("Lower Right", "bottomRight"),
];
pub(in crate::slices) const CORNERS: &[&str] = &[
    CORNER_NAMES[0].0,
    CORNER_NAMES[1].0,
    CORNER_NAMES[2].0,
    CORNER_NAMES[3].0,
];

/// The panel of a sheet with its values. `ordinal` is the one-based position of the sheet.
pub(in crate::slices) fn sheet_tool(
    doc: &DrawingDocument,
    ordinal: u64,
) -> Result<Box<dyn InteractiveTool>, DomainError> {
    let sheet = &doc.sheets()[sheet_at(doc, ordinal)?];
    let own = [
        ("name", PanelValue::Text(sheet.name.clone())),
        ("revision", PanelValue::Text(sheet.revision.clone())),
        ("no_count", PanelValue::Toggle(sheet.exclude_from_count)),
        ("no_print", PanelValue::Toggle(sheet.exclude_from_printing)),
    ];
    let values = own.into_iter().chain(paper_values(sheet)?);
    let values = values.map(|(id, value)| (id.to_owned(), value)).collect();
    let target_id = FeatureId::new(ordinal)?;
    let spec = spec_for(DrawingCommandKind::AddSheet);
    let tool = DrawingInteractiveTool::new(spec, ToolLaunchMode::Edit { target_id });
    Ok(Box::new(tool.with_values(values)))
}

/// The paper of a sheet and the corner of its title block.
fn paper_values(
    sheet: &DrawingSheetRecipe,
) -> Result<[(&'static str, PanelValue); 5], DomainError> {
    let paper = sheet.paper_spelling().map_err(|e| wire_err("sheet", e))?;
    let choice = |label: &str| PanelValue::Choice(label.to_owned());
    let shown = sheet.display_size_label();
    let size = PAPER_SIZES.iter().find(|size| **size == shown);
    let size = size.copied().unwrap_or(sheet_paper::CUSTOM_MM);
    let [wide, high] = sheet.dimensions_mm().map_err(|e| wire_err("sheet", e))?;
    let length = |side| PanelValue::Expression(sheet_paper::shown_length(size, side));
    Ok([
        ("size", choice(size)),
        ("width", length(wide)),
        ("height", length(high)),
        ("orientation", choice(sheet_paper::orientation_label(sheet))),
        ("corner", choice(corner_label(paper[2]))),
    ])
}

/// A sheet without a title block gets it at the usual corner.
fn corner_label(stored: &str) -> &'static str {
    let corner = CORNER_NAMES.iter().find(|(_, name)| *name == stored);
    corner.map_or(CORNERS[3], |(label, _)| label)
}

fn sheet_at(doc: &DrawingDocument, ordinal: u64) -> Result<usize, DomainError> {
    let count = doc.sheets().len();
    let index = usize::try_from(ordinal).ok().and_then(|n| n.checked_sub(1));
    let index = index.filter(|index| *index < count);
    index.ok_or_else(|| wire_err("editSheet", format!("one of {count} sheets, got {ordinal}")))
}

pub(super) fn commit(
    doc: &mut DrawingDocument,
    input: &PanelInput,
    mode: ToolLaunchMode,
) -> Result<String, DomainError> {
    let refusal = |cause| wire_err("sheet", cause);
    let (index, name, done) = resolve_sheet_target(doc, input, mode)?;
    let edit = sheet_edit(input, name, &doc.sheets()[index])?;
    doc.edit_sheet(index, edit).map_err(refusal)?;
    Ok(done)
}

fn resolve_sheet_target(
    doc: &mut DrawingDocument,
    input: &PanelInput,
    mode: ToolLaunchMode,
) -> Result<(usize, String, String), DomainError> {
    let typed = input.shown("name")?.trim();
    match mode {
        ToolLaunchMode::Create => create_sheet_target(doc, typed),
        ToolLaunchMode::Edit { target_id } => {
            let index = sheet_at(doc, target_id.raw())?;
            let name = typed.to_owned();
            Ok((index, name.clone(), format!("Changed sheet {name}")))
        }
    }
}

fn create_sheet_target(
    doc: &mut DrawingDocument,
    typed: &str,
) -> Result<(usize, String, String), DomainError> {
    let name = if typed.is_empty() {
        doc.next_sheet_name()
    } else {
        typed.to_owned()
    };
    let sheet = DrawingSheetRecipe::a3_landscape(&name);
    doc.add_sheet(sheet).map_err(|e| wire_err("sheet", e))?;
    Ok((doc.active_sheet(), name, "Added drawing sheet".to_owned()))
}

fn sheet_edit(
    input: &PanelInput,
    name: String,
    now: &DrawingSheetRecipe,
) -> Result<DrawingSheetEdit, DomainError> {
    let mut edit = DrawingSheetEdit {
        name,
        size: now.size,
        size_preset: String::new(),
        orientation: now.orientation,
        width_mm: 0.0,
        height_mm: 0.0,
        revision: input.shown("revision")?.trim().to_owned(),
        title_block_at: parse_corner(input.shown("corner")?)?,
        exclude_from_count: input.is_checked("no_count")?,
        exclude_from_printing: input.is_checked("no_print")?,
    };
    apply_sheet_paper(&mut edit, input)?;
    Ok(edit)
}

fn apply_sheet_paper(edit: &mut DrawingSheetEdit, input: &PanelInput) -> Result<(), DomainError> {
    let size = input.shown("size")?;
    let typed = [
        sheet_paper::length_mm("width", size, input.shown("width")?)?,
        sheet_paper::length_mm("height", size, input.shown("height")?)?,
    ];
    sheet_paper::set_paper(edit, size, input.shown("orientation")?, typed)
}

fn parse_corner(corner: &str) -> Result<oblikovati_api::types::TitleBlockLocation, DomainError> {
    CORNER_NAMES
        .iter()
        .find(|(label, _)| *label == corner)
        .and_then(|(_, name)| DrawingSheetRecipe::title_corner(name))
        .ok_or_else(|| wire_err("corner", format!("one of {CORNERS:?}, got {corner:?}")))
}

/// The panel that keeps the paper of a sheet as a format. The user must type its name.
pub(in crate::slices) fn format_tool(
    doc: &DrawingDocument,
    ordinal: u64,
) -> Result<Box<dyn InteractiveTool>, DomainError> {
    sheet_at(doc, ordinal)?;
    let target_id = FeatureId::new(ordinal)?;
    let spec = spec_for(DrawingCommandKind::CreateSheetFormat);
    let tool = DrawingInteractiveTool::new(spec, ToolLaunchMode::Edit { target_id });
    Ok(Box::new(tool))
}

pub(super) fn commit_format(
    doc: &mut DrawingDocument,
    input: &PanelInput,
    mode: ToolLaunchMode,
) -> Result<String, DomainError> {
    let index = match mode {
        ToolLaunchMode::Create => doc.active_sheet(),
        ToolLaunchMode::Edit { target_id } => sheet_at(doc, target_id.raw())?,
    };
    let name = input.shown("name")?.trim();
    if doc.recipe().sheet_formats.iter().any(|f| f.name() == name) {
        return Err(wire_err("sheetFormat", format!("a new name, got {name:?}")));
    }
    doc.create_sheet_format_from_sheet(index, name)
        .map_err(|cause| wire_err("sheetFormat", cause))?;
    Ok(format!("Created sheet format {name}"))
}
