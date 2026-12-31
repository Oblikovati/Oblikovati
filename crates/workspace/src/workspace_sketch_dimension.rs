// SPDX-License-Identifier: GPL-2.0-only
//! Dimensions that the user adds to the edited 2D sketch, and the label before the click (#4430).

use crate::workspace_sketch_commit::{PanelValues, decode, sketch_error};
use oblikovati_api::{
    types::OverConstrainedDimensionBehavior,
    wire::{AddDimensionArgs, METHOD_SKETCH_ADD_DIMENSION},
};
use oblikovati_command_core::{PanelValue, SketchDimensionLabel};
use oblikovati_foundation::DomainError;
use oblikovati_part::PartDocument;
use oblikovati_sketch::{DocumentSketchId, SketchConstraintKind, SketchConstraintSlice};

pub(crate) fn add_new_dimension(
    part: &mut PartDocument,
    sketch: DocumentSketchId,
    body: &serde_json::Value,
    values: &PanelValues,
    over_constrained: OverConstrainedDimensionBehavior,
) -> Result<(), DomainError> {
    let mut request: AddDimensionArgs = decode(METHOD_SKETCH_ADD_DIMENSION, body)?;
    if !has_typed_size(values) {
        request.expression = part.measured_dimension_source(sketch, &request)?;
    }
    part.add_tool_sketch_dimension(sketch, &request, over_constrained)?;
    Ok(())
}

/// Without a typed size, the dimension keeps the current one.
fn has_typed_size(values: &PanelValues) -> bool {
    match values.get("value") {
        Some(PanelValue::Expression(typed) | PanelValue::Text(typed)) => !typed.trim().is_empty(),
        _ => false,
    }
}

/// The label of the dimension that a click at `place` would make with `values`.
pub(crate) fn preview_dimension(
    part: &PartDocument,
    sketch: DocumentSketchId,
    (mut values, place): (PanelValues, [f64; 2]),
) -> Result<SketchDimensionLabel, DomainError> {
    SketchConstraintSlice::place_dimension_text(&mut values, place);
    let slice = SketchConstraintSlice::new(SketchConstraintKind::GeneralDimension);
    let placed = part.sketches().get(sketch).map_err(sketch_error)?;
    let (method, body) = slice.contract_request(sketch.0 as i64, &values, placed.geometry())?;
    part.sketch_dimension_preview(sketch, &decode(method, &body)?)
}
