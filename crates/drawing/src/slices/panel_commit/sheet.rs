// SPDX-License-Identifier: GPL-2.0-only
//! The panel of a sheet: OK makes a new sheet, or changes the paper of the sheet (#4427).

use super::PanelInput;
use crate::{
    model::{DrawingDocument, DrawingSheetEdit, DrawingSheetRecipe},
    slices::{
        DrawingCommandKind, spec_table::spec_for, tool::DrawingInteractiveTool, wire::wire_err,
    },
};
use oblikovati_api::types::{SHEET_LANDSCAPE, SHEET_SIZE_CUSTOM};
use oblikovati_command_core::{InteractiveTool, PanelValue, ToolLaunchMode};
use oblikovati_foundation::{DomainError, FeatureId};

pub(in crate::slices) const PAPER_SIZES: &[&str] = &[
    "A4", "A3", "A2", "A1", "A0", "ANSI A", "ANSI B", "ANSI C", "ANSI D", "ANSI E", "Custom",
];
pub(in crate::slices) const CORNERS: &[&str] =
    &["Bottom Right", "Bottom Left", "Top Left", "Top Right"];

/// The API spells a label without spaces and with a small first word: `ansiA`, `bottomRight`.
fn api_name(label: &str) -> String {
    let (first, rest) = label.split_once(' ').unwrap_or((label, ""));
    first.to_ascii_lowercase() + rest
}

/// The panel of a sheet with its values. `ordinal` is the one-based position of the sheet.
pub(in crate::slices) fn sheet_tool(
    doc: &DrawingDocument,
    ordinal: u64,
) -> Result<Box<dyn InteractiveTool>, DomainError> {
    let sheet = &doc.sheets()[sheet_at(doc, ordinal)?];
    let paper = sheet.paper_spelling().map_err(|e| wire_err("sheet", e))?;
    let label = |labels: &[&str], name: &str| {
        let found = labels.iter().find(|label| api_name(label) == name);
        PanelValue::Choice(found.copied().unwrap_or(labels[0]).to_owned())
    };
    let [wide, high] = sheet.dimensions_mm().map_err(|e| wire_err("sheet", e))?;
    let values = [
        ("name", PanelValue::Text(sheet.name.clone())),
        ("size", label(PAPER_SIZES, paper[0])),
        ("width", PanelValue::Expression(wide.to_string())),
        ("height", PanelValue::Expression(high.to_string())),
        ("orientation", label(&["Landscape", "Portrait"], paper[1])),
        ("corner", label(CORNERS, paper[2])),
        ("revision", PanelValue::Text(sheet.revision.clone())),
        ("no_count", PanelValue::Toggle(sheet.exclude_from_count)),
        ("no_print", PanelValue::Toggle(sheet.exclude_from_printing)),
    ];
    let target_id = FeatureId::new(ordinal)?;
    let spec = spec_for(DrawingCommandKind::AddSheet);
    let tool = DrawingInteractiveTool::new(spec, ToolLaunchMode::Edit { target_id });
    let values = values.map(|(id, value)| (id.to_owned(), value));
    Ok(Box::new(tool.with_values(values.into())))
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
    let (index, name, done) = match mode {
        ToolLaunchMode::Create => {
            let typed = input.shown("name")?.trim();
            let name = if typed.is_empty() {
                doc.next_sheet_name()
            } else {
                typed.to_owned()
            };
            let sheet = DrawingSheetRecipe::a3_landscape(&name);
            doc.add_sheet(sheet).map_err(refusal)?;
            (doc.active_sheet(), name, "Added drawing sheet".to_owned())
        }
        ToolLaunchMode::Edit { target_id } => {
            let index = sheet_at(doc, target_id.raw())?;
            let name = input.shown("name")?.trim().to_owned();
            let done = format!("Changed sheet {name}");
            (index, name, done)
        }
    };
    let edit = sheet_edit(input, name, &doc.sheets()[index])?;
    doc.edit_sheet(index, edit).map_err(refusal)?;
    Ok(done)
}

fn sheet_edit(
    input: &PanelInput,
    name: String,
    now: &DrawingSheetRecipe,
) -> Result<DrawingSheetEdit, DomainError> {
    let size = api_name(input.shown("size")?);
    let orientation = api_name(input.shown("orientation")?);
    let own_size = if size == "custom" {
        [input.length("width")?, input.length("height")?]
    } else {
        [0.0; 2]
    };
    let paper = DrawingSheetRecipe::with_paper(&name, &size, &orientation, own_size);
    let paper = paper.map_err(|cause| wire_err("sheet", cause))?;
    let [width_mm, height_mm] = oriented(&paper);
    let corner = input.shown("corner")?;
    let corner = DrawingSheetRecipe::title_corner(&api_name(corner))
        .ok_or_else(|| wire_err("corner", format!("one of {CORNERS:?}, got {corner:?}")))?;
    Ok(DrawingSheetEdit {
        name,
        size: paper.size,
        size_preset: now.size_preset.clone(),
        orientation: paper.orientation,
        width_mm,
        height_mm,
        revision: input.shown("revision")?.trim().to_owned(),
        title_block_at: corner,
        exclude_from_count: input.is_checked("no_count")?,
        exclude_from_printing: input.is_checked("no_print")?,
    })
}

/// The sides of a custom sheet have the order that its orientation gives.
fn oriented(paper: &DrawingSheetRecipe) -> [f64; 2] {
    let [width, height] = [paper.width_mm, paper.height_mm];
    let is_wide = paper.orientation == SHEET_LANDSCAPE;
    if paper.size == SHEET_SIZE_CUSTOM && is_wide != (width >= height) {
        return [height, width];
    }
    [width, height]
}
