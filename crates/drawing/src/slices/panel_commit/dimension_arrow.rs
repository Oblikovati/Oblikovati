// SPDX-License-Identifier: GPL-2.0-only
//! The window for the form of one arrowhead of a dimension, which the menu of the dimension opens
//! (#4434).

use super::{PanelInput, dimension::position_of, section_edit::menu_spec, view_values::choice};
use crate::{
    model::{DrawingArrowheadStyle, DrawingDocument},
    slices::{
        spec::{DrawingSliceSpec, FieldBlueprint, SectionBlueprint},
        tool::DrawingInteractiveTool,
        wire::wire_err,
    },
};
use oblikovati_command_core::{InteractiveTool, PanelValue, ToolLaunchMode};
use oblikovati_foundation::{DomainError, FeatureId};
use std::collections::BTreeMap;

pub(super) const COMMAND: &str = "Drawing.DimensionArrowhead";
/// Tells which end of the line has the arrowhead; the window does not show it.
const IS_FIRST: &str = "is_first";

/// The labels of the arrowheads, in the order of the model.
const STYLES: &[&str] = &{
    let mut labels = [""; DrawingArrowheadStyle::ALL.len()];
    let mut at = 0;
    while at < labels.len() {
        labels[at] = DrawingArrowheadStyle::ALL[at].label();
        at += 1;
    }
    labels
};

const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint::new(
    "arrowhead",
    "Arrowhead",
    &[FieldBlueprint::choice(
        "arrowhead",
        "Style",
        STYLES,
        "By Style",
    )],
)];
const SPEC: DrawingSliceSpec = menu_spec(COMMAND, "Change Arrowhead", SECTIONS);

/// The form that the first or the second arrowhead of a dimension has now.
pub(in crate::slices) fn dimension_arrowhead_tool(
    doc: &DrawingDocument,
    name: &str,
    is_first: bool,
) -> Result<Box<dyn InteractiveTool>, DomainError> {
    let index = position_of(doc, name)?;
    let dimension = doc.dimensions_on_sheet(doc.active_sheet())[index];
    let style = if is_first {
        dimension.first_arrowhead_style
    } else {
        dimension.second_arrowhead_style
    };
    let values = BTreeMap::from([
        ("arrowhead".to_owned(), choice(style.label())),
        (IS_FIRST.to_owned(), PanelValue::Toggle(is_first)),
    ]);
    let target_id = FeatureId::new(index as u64 + 1)?;
    let tool = DrawingInteractiveTool::new(&SPEC, ToolLaunchMode::Edit { target_id });
    Ok(Box::new(tool.with_values(values)))
}

pub(super) fn commit(
    doc: &mut DrawingDocument,
    input: &PanelInput,
    mode: ToolLaunchMode,
) -> Result<String, DomainError> {
    let label = input.shown("arrowhead")?;
    let mut styles = DrawingArrowheadStyle::ALL.into_iter();
    let style = styles.find(|style| style.label() == label);
    let refusal = || wire_err("arrowhead", format!("a style of the list, got {label:?}"));
    let style = style.ok_or_else(refusal)?;
    let mut dimension = super::dimension::edited(doc, mode)?;
    if input.picks.get(IS_FIRST) == Some(&PanelValue::Toggle(true)) {
        dimension.first_arrowhead_style = style;
    } else {
        dimension.second_arrowhead_style = style;
    }
    let name = dimension.name.clone();
    let changed = doc.update_drawing_dimension(doc.active_sheet(), dimension);
    changed.map_err(|cause| wire_err("arrowhead", cause))?;
    Ok(format!("Changed an arrowhead of dimension {name}"))
}
