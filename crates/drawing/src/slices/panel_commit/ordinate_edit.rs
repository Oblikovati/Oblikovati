// SPDX-License-Identifier: GPL-2.0-only
//! The editor of an ordinate dimension: the text around its value and its precision (#4434).

use super::{
    PanelInput, Values,
    dimension::{model_value, places_of, template},
    section_edit::menu_spec,
    view_values::choice,
};
use crate::{
    model::{DrawingDocument, DrawingOrdinateDimension},
    models::DrawingModels,
    slices::{
        followed_ordinates::shown_ordinates,
        spec::{DrawingSliceSpec, FieldBlueprint, SectionBlueprint},
        spec_table_annotations::PRECISIONS,
        tool::DrawingInteractiveTool,
        wire::wire_err,
    },
};
use oblikovati_command_core::{InteractiveTool, PanelValue, ToolLaunchMode};
use oblikovati_foundation::{DomainError, FeatureId};

pub(super) const COMMAND: &str = "Drawing.OrdinateEditor";
const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint::new(
    "text",
    "Text",
    &[
        FieldBlueprint::text("text", "Dimension Text"),
        FieldBlueprint::text("model_value", "Model Value"),
        FieldBlueprint::choice("precision", "Primary Unit", PRECISIONS, "0.12"),
    ],
)];
const SPEC: DrawingSliceSpec = menu_spec(COMMAND, "Dimension", SECTIONS);

/// The editor with the values that the ordinate has now in the model; `None` for another name.
pub(super) fn ordinate_tool(
    doc: &DrawingDocument,
    models: &DrawingModels<'_>,
    name: &str,
) -> Result<Option<Box<dyn InteractiveTool>>, DomainError> {
    let sheet = doc.active_sheet();
    let (doc, _) = shown_ordinates(doc, sheet, models);
    let ordinates = doc.ordinate_dimensions_on_sheet(sheet);
    let Some(index) = ordinates.iter().position(|own| own.name == name) else {
        return Ok(None);
    };
    let target_id = FeatureId::new(index as u64 + 1)?;
    let tool = DrawingInteractiveTool::new(&SPEC, ToolLaunchMode::Edit { target_id });
    let values = panel_values(&doc, ordinates[index]);
    Ok(Some(Box::new(tool.with_values(values))))
}

fn panel_values(doc: &DrawingDocument, own: &DrawingOrdinateDimension) -> Values {
    let style = doc.resolve_dimension_style(own.style_name.as_deref());
    let value = style.linear_unit.from_mm(own.display_value_mm());
    let places = own.effective_precision(&style).min(PRECISIONS.len() - 1);
    let text = |value: &str| PanelValue::Text(value.to_owned());
    let fields = [
        ("text", text(&own.text_template)),
        ("model_value", text(&model_value(value))),
        ("precision", choice(PRECISIONS[places])),
    ];
    fields
        .into_iter()
        .map(|(id, value)| (id.to_owned(), value))
        .collect()
}

pub(super) fn commit(
    doc: &mut DrawingDocument,
    input: &PanelInput,
    mode: ToolLaunchMode,
) -> Result<String, DomainError> {
    let sheet = doc.active_sheet();
    let mut own = find_edited_ordinate(doc, sheet, mode)?;
    own.text_template = template(input)?;
    own.precision = Some(places_of(input.shown("precision")?)?);
    let name = own.name.clone();
    doc.update_ordinate_dimension(sheet, own)
        .map_err(|cause| wire_err("editDimension", cause))?;
    Ok(format!("Changed dimension {name}"))
}

fn find_edited_ordinate(
    doc: &DrawingDocument,
    sheet: usize,
    mode: ToolLaunchMode,
) -> Result<crate::model::DrawingOrdinateDimension, DomainError> {
    let ToolLaunchMode::Edit { target_id } = mode else {
        return Err(missing_ordinate(mode));
    };
    let index = usize::try_from(target_id.raw() - 1).ok();
    let ordinates = doc.ordinate_dimensions_on_sheet(sheet);
    index
        .and_then(|i| ordinates.get(i).copied())
        .cloned()
        .ok_or_else(|| missing_ordinate(mode))
}

fn missing_ordinate(mode: ToolLaunchMode) -> DomainError {
    wire_err(
        "editDimension",
        format!("an ordinate of the sheet, got {mode:?}"),
    )
}

#[cfg(test)]
#[path = "ordinate_edit_tests.rs"]
mod tests;
