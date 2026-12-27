// SPDX-License-Identifier: GPL-2.0-only
//! The label of a dimension that the user did not place yet (#4430).

use super::SketchAnnotator;
use crate::{
    document_sketch::{DocumentSketchId, DocumentSketches, PlacedSketch},
    sketch::{SketchConstraintId, SketchPlane},
    slices::SketchConstraintSlice,
};
use oblikovati_api::wire::AddDimensionArgs;
use oblikovati_command_core::{SketchAnnotation, SketchDimensionLabel};
use oblikovati_foundation::DomainError;
use oblikovati_parameters::ParameterSheet;

/// The number of the constraint and of the parameter in the copies; no document uses it.
const PREVIEW_ID: u64 = u64::MAX;

impl DocumentSketches {
    /// The label that the dimension of `request` gets, with the `name` of its new parameter. The
    /// positions are on the sketch plane, with the third coordinate zero. No sketch changes.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_api::wire::AddDimensionArgs;
    /// use oblikovati_sketch::{DocumentSketchId, DocumentSketches};
    /// fn show(all: &DocumentSketches, size: &AddDimensionArgs, sheet: &oblikovati_parameters::ParameterSheet) {
    ///     let label = all.dimension_preview(DocumentSketchId(1), (size, "d0"), sheet);
    ///     println!("{}", label.unwrap().text); // "16.771"
    /// }
    /// ```
    pub fn dimension_preview(
        &self,
        sketch: DocumentSketchId,
        (request, name): (&AddDimensionArgs, &str),
        parameters: &ParameterSheet,
    ) -> Result<SketchDimensionLabel, DomainError> {
        let refused = |cause| refusal(request, cause);
        let placed = self.get(sketch);
        let placed = placed.map_err(|cause| refused(cause.to_string()))?;
        let quantity = SketchConstraintSlice::dimension_quantity(placed.geometry(), request)?;
        let mut sheet = parameters.clone();
        sheet
            .insert_scalar_expression(PREVIEW_ID, name, &request.expression, quantity)
            .map_err(|cause| refused(cause.to_string()))?;
        let mut geometry = placed.geometry().clone();
        SketchConstraintSlice::add_dimension(&mut geometry, request, PREVIEW_ID, PREVIEW_ID)?;
        preview_label(&placed.with_geometry(geometry), &sheet).map_err(refused)
    }
}

/// The label of the dimension that the preview added to its copy of the sketch.
fn preview_label(
    sketch: &PlacedSketch,
    parameters: &ParameterSheet,
) -> Result<SketchDimensionLabel, String> {
    let annotator = SketchAnnotator {
        sketch,
        parameters,
        frame: (SketchPlane::xy(), Vec::new(), None),
    };
    match annotator.dimension(SketchConstraintId(PREVIEW_ID), PREVIEW_ID)? {
        SketchAnnotation::Dimension(label) => Ok(*label),
        other => Err(format!("a dimension label, got {other:?}")),
    }
}

fn refusal(request: &AddDimensionArgs, cause: String) -> DomainError {
    DomainError::Validation {
        subject: format!("preview of the sketch dimension {:?}", request.kind),
        expected: cause,
    }
}
