// SPDX-License-Identifier: GPL-2.0-only
//! The Edit Dimension panel: read a dimension into it, and write its values back.

use super::{PanelInput, ordinate_edit::ordinate_tool};
use crate::{
    model::{
        DrawingDimensionDefinition, DrawingDocument, DrawingInspectionShape,
        DrawingToleranceMethod, hole_deviations_mm,
    },
    models::DrawingModels,
    slices::{
        followed_dimensions::followed_dimension,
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

/// The most decimal places that the panel shows of the value of the model.
const MODEL_PLACES: usize = 8;

/// The panel shows the values that the dimension has now in the model.
pub(in crate::slices) fn dimension_tool(
    doc: &DrawingDocument,
    models: &DrawingModels<'_>,
    name: &str,
) -> Result<Box<dyn InteractiveTool>, DomainError> {
    if let Some(tool) = ordinate_tool(doc, models, name)? {
        return Ok(tool);
    }
    let index = position_of(doc, name)?;
    let sheet = doc.active_sheet();
    let own = doc.dimensions_on_sheet(sheet)[index];
    let target_id = FeatureId::new(index as u64 + 1)?;
    let values = panel_values(doc, &followed_dimension(doc, sheet, models, own));
    let mode = ToolLaunchMode::Edit { target_id };
    let tool = DrawingInteractiveTool::new(&GENERAL_DIMENSION_SPEC, mode);
    Ok(Box::new(tool.with_values(values)))
}

/// The position of a dimension in the list of the active sheet.
pub(super) fn position_of(doc: &DrawingDocument, name: &str) -> Result<usize, DomainError> {
    let dimensions = doc.dimensions_on_sheet(doc.active_sheet());
    let index = dimensions.iter().position(|own| own.name == name);
    let expected = || format!("a dimension of the active sheet, got {name:?}");
    index.ok_or_else(|| wire_err("editDimension", expected()))
}

/// The dimension that the open panel changes.
pub(super) fn edited(
    doc: &DrawingDocument,
    mode: ToolLaunchMode,
) -> Result<DrawingDimensionDefinition, DomainError> {
    let ToolLaunchMode::Edit { target_id } = mode else {
        let expected = "clicks on the sheet that select the geometry and the location";
        return Err(wire_err("generalDimension", expected));
    };
    let dimensions = doc.dimensions_on_sheet(doc.active_sheet());
    let index = usize::try_from(target_id.raw() - 1).ok();
    let found = index.and_then(|index| dimensions.get(index).copied());
    let expected = || format!("dimension {target_id:?} on the sheet");
    found
        .cloned()
        .ok_or_else(|| wire_err("editDimension", expected()))
}

/// The number that a calculation gave, without the digits of its rounding errors.
pub(super) fn model_value(value: f64) -> String {
    let shown = format!("{value:.MODEL_PLACES$}");
    shown.trim_end_matches('0').trim_end_matches('.').to_owned()
}

fn panel_values(
    doc: &DrawingDocument,
    from: &DrawingDimensionDefinition,
) -> BTreeMap<String, PanelValue> {
    let style = doc.resolve_dimension_style(from.style_name.as_deref());
    let places = from.effective_precision(&style).min(PRECISIONS.len() - 1);
    let measured = from.model_value_in_style_units(&style);
    let model = [
        ("model_value", text(&model_value(measured))),
        ("precision", choice(PRECISIONS[places])),
    ];
    let own = text_values(from).into_iter().chain(tolerance_values(from));
    let rest = arrow_values(from)
        .into_iter()
        .chain(inspection_values(from));
    let values = own.chain(rest).chain(model);
    values.map(|(id, value)| (id.to_owned(), value)).collect()
}

type FieldValue = (&'static str, PanelValue);

fn text_values(from: &DrawingDimensionDefinition) -> [FieldValue; 4] {
    let is_overridden = from.override_displayed_value;
    [
        ("text", text(&from.text_template)),
        ("hide_value", PanelValue::Toggle(from.hide_dimension_value)),
        ("overridden", PanelValue::Toggle(is_overridden)),
        ("override", text(&from.displayed_value_override)),
    ]
}

fn tolerance_values(from: &DrawingDimensionDefinition) -> [FieldValue; 5] {
    let number = |value: f64| PanelValue::Expression(value.to_string());
    [
        ("tolerance", choice(from.tolerance_method.label())),
        ("upper", number(from.upper_tolerance)),
        ("lower", number(from.lower_tolerance)),
        ("hole", choice(&from.hole_fit)),
        ("shaft", choice(&from.shaft_fit)),
    ]
}

fn arrow_values(from: &DrawingDimensionDefinition) -> [FieldValue; 3] {
    let [first, second] = [from.first_arrowhead_inside, from.second_arrowhead_inside];
    [
        ("first_inside", PanelValue::Toggle(first)),
        ("second_inside", PanelValue::Toggle(second)),
        ("leader", PanelValue::Toggle(from.leader)),
    ]
}

fn inspection_values(from: &DrawingDimensionDefinition) -> [FieldValue; 4] {
    [
        ("inspected", PanelValue::Toggle(from.inspection_enabled)),
        ("shape", choice(shape_label(from.inspection_shape))),
        ("label", text(&from.inspection_label)),
        ("rate", text(&from.inspection_rate)),
    ]
}

fn text(value: &str) -> PanelValue {
    PanelValue::Text(value.to_owned())
}

fn choice(value: &str) -> PanelValue {
    PanelValue::Choice(value.to_owned())
}

pub(super) fn edit(
    doc: &mut DrawingDocument,
    input: &PanelInput,
    mode: ToolLaunchMode,
) -> Result<String, DomainError> {
    let mut dimension = edited(doc, mode)?;
    apply_text(&mut dimension, input)?;
    apply_tolerance(&mut dimension, input)?;
    apply_inspection(&mut dimension, input)?;
    dimension.first_arrowhead_inside = input.is_checked("first_inside")?;
    dimension.second_arrowhead_inside = input.is_checked("second_inside")?;
    dimension.set_leader(input.is_checked("leader")?);
    let name = dimension.name.clone();
    doc.update_drawing_dimension(doc.active_sheet(), dimension)
        .map_err(|cause| wire_err("editDimension", cause))?;
    Ok(format!("Edited dimension {name}"))
}

/// The text around the value; the value is in it one time.
pub(super) fn template(input: &PanelInput) -> Result<String, DomainError> {
    let text = input.shown("text")?;
    if text.matches(VALUE_MARK).count() != 1 {
        let expected = format!("a text with {VALUE_MARK} one time for the value, got {text:?}");
        return Err(wire_err("dimensionText", expected));
    }
    Ok(text.to_owned())
}

fn apply_text(
    dimension: &mut DrawingDimensionDefinition,
    input: &PanelInput,
) -> Result<(), DomainError> {
    dimension.text_template = template(input)?;
    dimension.hide_dimension_value = input.is_checked("hide_value")?;
    dimension.displayed_value_override = input.shown("override")?.to_owned();
    dimension.override_displayed_value = input.is_checked("overridden")?;
    if dimension.override_displayed_value && dimension.displayed_value_override.trim().is_empty() {
        let expected = "a text for the displayed value, got an empty one";
        return Err(wire_err("displayedValue", expected));
    }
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
    apply_fit(dimension, input)?;
    dimension.upper_tolerance = limit(input, "upper")?;
    dimension.lower_tolerance = limit(input, "lower")?;
    dimension.precision = Some(places_of(input.shown("precision")?)?);
    Ok(())
}

/// The number of decimal places of a label of the list.
pub(in crate::slices) fn places_of(shown: &str) -> Result<u8, DomainError> {
    let places = PRECISIONS.iter().position(|label| *label == shown);
    let expected = || wire_err("precision", format!("one of {PRECISIONS:?}, got {shown:?}"));
    Ok(places.ok_or_else(expected)? as u8)
}

/// Give one field of the editor that the menu of a dimension also has.
pub(in crate::slices) fn apply_display(
    dimension: &mut DrawingDimensionDefinition,
    field: &str,
    value: &PanelValue,
) -> Result<(), DomainError> {
    match (field, value) {
        ("precision", PanelValue::Choice(label)) => dimension.precision = Some(places_of(label)?),
        ("first_inside", PanelValue::Toggle(on)) => dimension.first_arrowhead_inside = *on,
        ("second_inside", PanelValue::Toggle(on)) => dimension.second_arrowhead_inside = *on,
        ("leader", PanelValue::Toggle(on)) => dimension.set_leader(*on),
        _ => {
            let expected = format!("a precision or an arrowhead, got {field:?} = {value:?}");
            return Err(wire_err("dimensionSet", expected));
        }
    }
    Ok(())
}

fn apply_fit(
    dimension: &mut DrawingDimensionDefinition,
    input: &PanelInput,
) -> Result<(), DomainError> {
    dimension.hole_fit = input.shown("hole")?.to_owned();
    dimension.shaft_fit = input.shown("shaft")?.to_owned();
    let (hole, size) = (&dimension.hole_fit, dimension.model_value_mm);
    if dimension.tolerance_method.has_fit() && hole_deviations_mm(hole, size).is_none() {
        let expected = "a hole class for a size above 0 mm and up to 500 mm";
        let cause = format!("{expected}, got {hole:?} at {size} mm");
        return Err(wire_err("fit", cause));
    }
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
        DrawingInspectionShape::Rounded,
        DrawingInspectionShape::Angular,
    ];
    let shape = shapes
        .into_iter()
        .find(|shape| shape_label(*shape) == label);
    let expected = || wire_err("inspection", format!("a shape of the list, got {label:?}"));
    dimension.inspection_shape = shape.ok_or_else(expected)?;
    dimension.inspection_enabled = input.is_checked("inspected")?;
    if !dimension.inspection_enabled {
        dimension.inspection_shape = DrawingInspectionShape::None;
    }
    dimension.inspection_label = input.shown("label")?.to_owned();
    dimension.inspection_rate = input.shown("rate")?.to_owned();
    Ok(())
}

fn shape_label(shape: DrawingInspectionShape) -> &'static str {
    match shape {
        // A dimension without a frame starts with the first shape of the list.
        DrawingInspectionShape::None | DrawingInspectionShape::Rounded => "Rounded",
        DrawingInspectionShape::Angular => "Angular",
    }
}
