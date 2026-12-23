// SPDX-License-Identifier: GPL-2.0-only
//! The Edit Dimension panel: read a dimension into it, and write its values back.

use super::PanelInput;
use crate::{
    model::{
        DrawingDimensionDefinition, DrawingDocument, DrawingInspectionShape, DrawingToleranceMethod,
    },
    slices::{
        spec_table_annotations::{GENERAL_DIMENSION_SPEC, PRECISIONS},
        tool::DrawingInteractiveTool,
        wire::wire_err,
    },
};
use oblikovati_command_core::{InteractiveTool, PanelValue, ToolLaunchMode};
use oblikovati_foundation::{DomainError, FeatureId};
use std::collections::BTreeMap;

/// The place of the measured value in the text of a dimension.
const VALUE_MARK: &str = "<<>>";

pub(in crate::slices) fn dimension_tool(
    doc: &DrawingDocument,
    name: &str,
) -> Result<Box<dyn InteractiveTool>, DomainError> {
    let dimensions = doc.dimensions_on_sheet(doc.active_sheet());
    let index = dimensions.iter().position(|own| own.name == name);
    let missing = || {
        wire_err(
            "editDimension",
            format!("a dimension of the active sheet, got {name:?}"),
        )
    };
    let index = index.ok_or_else(missing)?;
    let target_id = FeatureId::new(index as u64 + 1)?;
    let values = panel_values(doc, dimensions[index]);
    let mode = ToolLaunchMode::Edit { target_id };
    let tool = DrawingInteractiveTool::new(&GENERAL_DIMENSION_SPEC, mode);
    Ok(Box::new(tool.with_values(values)))
}

fn panel_values(
    doc: &DrawingDocument,
    from: &DrawingDimensionDefinition,
) -> BTreeMap<String, PanelValue> {
    let style = doc.resolve_dimension_style(from.style_name.as_deref());
    let places = from.effective_precision(&style).min(PRECISIONS.len() - 1);
    let text = |value: &str| PanelValue::Text(value.to_owned());
    let choice = |value: &str| PanelValue::Choice(value.to_owned());
    let values = [
        ("text", text(&from.text_template)),
        ("hide_value", PanelValue::Toggle(from.hide_dimension_value)),
        ("override", text(&from.displayed_value_override)),
        ("tolerance", choice(from.tolerance_method.label())),
        (
            "upper",
            PanelValue::Expression(from.upper_tolerance.to_string()),
        ),
        (
            "lower",
            PanelValue::Expression(from.lower_tolerance.to_string()),
        ),
        ("precision", choice(PRECISIONS[places])),
        ("shape", choice(shape_label(from.inspection_shape))),
        ("label", text(&from.inspection_label)),
        ("rate", text(&from.inspection_rate)),
    ];
    values.map(|(id, value)| (id.to_owned(), value)).into()
}

pub(super) fn edit(
    doc: &mut DrawingDocument,
    input: &PanelInput,
    mode: ToolLaunchMode,
) -> Result<String, DomainError> {
    let ToolLaunchMode::Edit { target_id } = mode else {
        let expected = "clicks on the sheet that select the geometry and the location";
        return Err(wire_err("generalDimension", expected));
    };
    let sheet = doc.active_sheet();
    let dimensions = doc.dimensions_on_sheet(sheet);
    let index = target_id.raw() as usize - 1;
    let missing = || {
        wire_err(
            "editDimension",
            format!("dimension {target_id:?} on the sheet"),
        )
    };
    let mut dimension = (*dimensions.get(index).ok_or_else(missing)?).clone();
    apply_text(&mut dimension, input)?;
    apply_tolerance(&mut dimension, input)?;
    apply_inspection(&mut dimension, input)?;
    let name = dimension.name.clone();
    doc.update_drawing_dimension(sheet, dimension)
        .map_err(|cause| wire_err("editDimension", cause))?;
    Ok(format!("Edited dimension {name}"))
}

fn apply_text(
    dimension: &mut DrawingDimensionDefinition,
    input: &PanelInput,
) -> Result<(), DomainError> {
    let text = input.shown("text")?;
    if text.matches(VALUE_MARK).count() != 1 {
        let expected = format!("a text with {VALUE_MARK} one time for the value, got {text:?}");
        return Err(wire_err("dimensionText", expected));
    }
    dimension.text_template = text.to_owned();
    dimension.hide_dimension_value = input.is_checked("hide_value")?;
    dimension.displayed_value_override = input.shown("override")?.to_owned();
    dimension.override_displayed_value = !dimension.displayed_value_override.is_empty();
    Ok(())
}

fn apply_tolerance(
    dimension: &mut DrawingDimensionDefinition,
    input: &PanelInput,
) -> Result<(), DomainError> {
    let label = input.shown("tolerance")?;
    let mut methods = DrawingToleranceMethod::ALL.into_iter();
    let method = methods.find(|method| method.label() == label);
    dimension.tolerance_method = method
        .ok_or_else(|| wire_err("tolerance", format!("a method of the list, got {label:?}")))?;
    dimension.upper_tolerance = limit(input, "upper")?;
    dimension.lower_tolerance = limit(input, "lower")?;
    let shown = input.shown("precision")?;
    let places = PRECISIONS.iter().position(|label| *label == shown);
    let expected = || wire_err("precision", format!("one of {PRECISIONS:?}, got {shown:?}"));
    dimension.precision = Some(places.ok_or_else(expected)? as u8);
    Ok(())
}

fn limit(input: &PanelInput, id: &str) -> Result<f64, DomainError> {
    let expected = "a finite number";
    let value: f64 = input.number(id, expected)?;
    if value.is_finite() {
        return Ok(value);
    }
    Err(wire_err(id, format!("{expected}, got {value}")))
}

fn apply_inspection(
    dimension: &mut DrawingDimensionDefinition,
    input: &PanelInput,
) -> Result<(), DomainError> {
    let label = input.shown("shape")?;
    let shapes = [
        DrawingInspectionShape::None,
        DrawingInspectionShape::Rounded,
        DrawingInspectionShape::Angular,
    ];
    let shape = shapes
        .into_iter()
        .find(|shape| shape_label(*shape) == label);
    let expected = || wire_err("inspection", format!("a shape of the list, got {label:?}"));
    dimension.inspection_shape = shape.ok_or_else(expected)?;
    dimension.inspection_enabled = dimension.inspection_shape != DrawingInspectionShape::None;
    dimension.inspection_label = input.shown("label")?.to_owned();
    dimension.inspection_rate = input.shown("rate")?.to_owned();
    Ok(())
}

fn shape_label(shape: DrawingInspectionShape) -> &'static str {
    match shape {
        DrawingInspectionShape::None => "None",
        DrawingInspectionShape::Rounded => "Rounded",
        DrawingInspectionShape::Angular => "Angular",
    }
}
