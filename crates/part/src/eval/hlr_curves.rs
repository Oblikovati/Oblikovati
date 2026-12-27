// SPDX-License-Identifier: GPL-2.0-only
//! Exact curves of a drawing view from the B-rep of one part or of placed parts (#4397).

use super::evaluated::{EvaluatedPart, collect_transformed_shapes, eval_err};
use crate::kernel::{
    DrawingProjectionFrame, NamedSolid,
    prism::named::assembly_projection::{HlrCurves, hlr_curves},
};
use martensite_tkbrep::topods::Shape;
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;
use oblikovati_foundation::DomainError;

impl EvaluatedPart {
    /// Project all live bodies with exact HLR to the visible and the hidden curves of a view, in
    /// model units. `deflection` applies only to a curve that is not a line and not a conic.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{DrawingProjectionFrame, PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// let (normal, x_direction) = ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    /// let frame = DrawingProjectionFrame { origin: [0.0; 3], normal, x_direction };
    /// assert!(evaluated.hlr_curves(frame, 0.01).is_err(), "the part has no body");
    /// ```
    pub fn hlr_curves(
        &self,
        frame: DrawingProjectionFrame,
        deflection: f64,
    ) -> Result<HlrCurves, DomainError> {
        let shapes = self
            .copied_shapes()
            .map_err(|e| eval_err("hlr_curves", e))?;
        hlr_curves(&shapes, frame, true, deflection).map_err(|e| eval_err("hlr_curves", e))
    }

    /// HLR can change the tolerances of its input, thus it gets copies.
    fn copied_shapes(&self) -> Result<Vec<Shape>, String> {
        let copy = |body: &NamedSolid| {
            let native = body.native_shape(self.scope(), self.document_guid())?;
            let mut copier = crate::kernel::checked_shape::copy_shape(native, "drawing projection")
                .map_err(|cause| cause.to_string())?;
            copier.shape().cloned().map_err(|cause| cause.to_string())
        };
        self.evaluation().ordered_bodies().map(copy).collect()
    }

    /// Project all transformed part instances through one shared OCCT HLR engine with occlusion.
    /// `tangent_edges` adds the edges between tangent faces.
    ///
    /// # Example
    /// ```
    /// use oblikovati_part::{DrawingProjectionFrame, EvaluatedPart};
    /// let (normal, x_direction) = ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    /// let frame = DrawingProjectionFrame { origin: [0.0; 3], normal, x_direction };
    /// assert!(EvaluatedPart::transformed_hlr_curves(&[], frame, true, 0.01).is_err());
    /// ```
    pub fn transformed_hlr_curves(
        instances: &[(&Self, [f64; 16])],
        frame: DrawingProjectionFrame,
        tangent_edges: bool,
        deflection: f64,
    ) -> Result<HlrCurves, DomainError> {
        let shapes = collect_transformed_shapes(instances)?;
        hlr_curves(&shapes, frame, tangent_edges, deflection)
            .map_err(|e| eval_err("transformed_hlr_curves", e))
    }
}
