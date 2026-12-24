// SPDX-License-Identifier: GPL-2.0-only
//! The label of a dimension that the user did not place yet (#4430).

use super::SketchAnnotator;
use crate::{
    document_sketch::{DocumentSketchId, DocumentSketches},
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
        let refused = |cause: String| DomainError::Validation {
            subject: format!("preview of the sketch dimension {:?}", request.kind),
            expected: cause,
        };
        let placed = self
            .get(sketch)
            .map_err(|cause| refused(cause.to_string()))?;
        let quantity = SketchConstraintSlice::dimension_quantity(placed.geometry(), request)?;
        let mut sheet = parameters.clone();
        sheet
            .insert_scalar_expression(PREVIEW_ID, name, &request.expression, quantity)
            .map_err(|cause| refused(cause.to_string()))?;
        let mut geometry = placed.geometry().clone();
        SketchConstraintSlice::add_dimension(&mut geometry, request, PREVIEW_ID, PREVIEW_ID)?;
        let annotator = SketchAnnotator {
            sketch: &placed.with_geometry(geometry),
            parameters: &sheet,
            frame: (SketchPlane::xy(), Vec::new(), None),
        };
        match annotator.dimension(SketchConstraintId(PREVIEW_ID), PREVIEW_ID) {
            Ok(SketchAnnotation::Dimension(label)) => Ok(*label),
            Ok(other) => Err(refused(format!("a dimension label, got {other:?}"))),
            Err(cause) => Err(refused(cause)),
        }
    }
}
