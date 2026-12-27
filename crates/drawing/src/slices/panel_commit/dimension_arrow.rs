// SPDX-License-Identifier: GPL-2.0-only
//! The window for the form of one arrowhead of a dimension or of a leader text, which the menu of the
//! item opens (#4434, #4399).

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
/// The name of the leader text that has the arrowhead; a dimension has no such value.
const LEADER: &str = "leader";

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

/// The form that the arrowhead of a leader text has now.
pub(in crate::slices) fn leader_arrowhead_tool(
    doc: &DrawingDocument,
    name: &str,
) -> Result<Box<dyn InteractiveTool>, DomainError> {
    let leaders = doc.leader_texts_on_sheet(doc.active_sheet());
    let index = leaders.iter().position(|leader| leader.name == name);
    let missing = || wire_err("arrowhead", format!("a leader text, got {name:?}"));
    let index = index.ok_or_else(missing)?;
    let values = BTreeMap::from([
        (
            "arrowhead".to_owned(),
            choice(leaders[index].arrowhead_style.label()),
        ),
        (LEADER.to_owned(), PanelValue::Text(name.to_owned())),
    ]);
    let target_id = FeatureId::new(index as u64 + 1)?;
    let tool = DrawingInteractiveTool::new(&SPEC, ToolLaunchMode::Edit { target_id });
    Ok(Box::new(tool.with_values(values)))
}

fn change_leader(
    doc: &mut DrawingDocument,
    name: &str,
    style: DrawingArrowheadStyle,
) -> Result<String, DomainError> {
    let sheet = doc.active_sheet();
    let mut leaders = doc.leader_texts_on_sheet(sheet).into_iter();
    let leader = leaders.find(|leader| leader.name == name);
    let missing = || wire_err("arrowhead", format!("a leader text, got {name:?}"));
    let mut leader = leader.cloned().ok_or_else(missing)?;
    leader.arrowhead_style = style;
    let changed = doc.update_leader_text(sheet, leader);
    changed.map_err(|cause| wire_err("arrowhead", cause))?;
    Ok(format!("Changed the arrowhead of {name}"))
}

pub(super) fn commit(
    doc: &mut DrawingDocument,
    input: &PanelInput,
    mode: ToolLaunchMode,
) -> Result<String, DomainError> {
    let style = parse_arrowhead_style(input.shown("arrowhead")?)?;
    if let Some(PanelValue::Text(name)) = input.picks.get(LEADER) {
        return change_leader(doc, name, style);
    }
    let mut dimension = super::dimension::edited(doc, mode)?;
    if input.picks.get(IS_FIRST) == Some(&PanelValue::Toggle(true)) {
        dimension.first_arrowhead_style = style;
    } else {
        dimension.second_arrowhead_style = style;
    }
    let name = dimension.name.clone();
    doc.update_drawing_dimension(doc.active_sheet(), dimension)
        .map_err(|cause| wire_err("arrowhead", cause))?;
    Ok(format!("Changed an arrowhead of dimension {name}"))
}

fn parse_arrowhead_style(label: &str) -> Result<DrawingArrowheadStyle, DomainError> {
    DrawingArrowheadStyle::ALL
        .into_iter()
        .find(|style| style.label() == label)
        .ok_or_else(|| wire_err("arrowhead", format!("a style of the list, got {label:?}")))
}
