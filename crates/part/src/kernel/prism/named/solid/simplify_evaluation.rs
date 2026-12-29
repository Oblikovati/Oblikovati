// SPDX-License-Identifier: GPL-2.0-only
//! Analytic bounding box/cylinder envelope construction and size queries for Part Simplify (#3918).
use super::*;
use crate::feature::simplify::SimplifyEnvelopeType;
use crate::kernel::envelope::envelope_solid;
use martensite_tkbrep::topods::Shape;
use martensite_tkmath::bnd::BoundingBox3;
use martensite_tktopalgo::brep_bnd_lib::BRepBndLib;

impl NamedSolid {
    /// Compute the exact analytic axis-aligned bounding box `[xmin, ymin, zmin, xmax, ymax, zmax]` in model units (cm).
    /// Example: `body.bounding_box(&history, document)?`.
    pub fn bounding_box(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<[f64; 6], String> {
        let shape = self.native_shape(history, document)?;
        shape_bounding_box(shape)
    }

    /// Compute the exact analytic bounding-box diagonal length in model units (cm).
    /// Example: `body.bounding_diagonal(&history, document)?`.
    pub fn bounding_diagonal(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<f64, String> {
        let [xmin, ymin, zmin, xmax, ymax, zmax] = self.bounding_box(history, document)?;
        let dx = xmax - xmin;
        let dy = ymax - ymin;
        let dz = zmax - zmin;
        let diagonal = (dx * dx + dy * dy + dz * dz).sqrt();
        if !diagonal.is_finite() || diagonal <= 0.0 {
            return Err("simplify bounds: expected a nonempty finite solid".into());
        }
        Ok(diagonal)
    }
}

impl CertifiedNamedSolidEvaluator<'_> {
    /// Material hides only solids; a surface stays, because it has no inside.
    pub(crate) fn is_body_hidden_in(
        &self,
        inner: &NamedSolid,
        outer: &NamedSolid,
    ) -> Result<bool, String> {
        if inner.is_surface() || outer.is_surface() {
            return Ok(false);
        }
        let shape = |body: &NamedSolid| body.native_shape(self.history, self.document).cloned();
        crate::kernel::shape_voids::is_hidden_in(&shape(inner)?, &shape(outer)?)
    }

    /// The body without its closed spaces, or `None` when it has none.
    pub(crate) fn fill_body_voids(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
    ) -> Result<Option<NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        let refused = |cause| simplify_failure(feature, cause);
        let filled = body.void_fill_candidate(self.history, self.document);
        let Some(candidate) = filled.map_err(refused)? else {
            return Ok(None);
        };
        self.record_evaluation();
        let named = candidate.name_topology(self.history, self.document, feature);
        let named = NamedSolid::Derived(Box::new(named.map_err(refused)?));
        self.verify_and_return(body, named).map(Some)
    }

    pub(super) fn named_body_bounding_diagonal(&self, body: &NamedSolid) -> Result<f64, String> {
        body.bounding_diagonal(self.history, self.document)
    }

    pub(super) fn evaluate_named_simplify_envelope(
        &mut self,
        feature: FeatureId,
        bodies: &[&NamedSolid],
        output_index: u32,
        envelope_type: SimplifyEnvelopeType,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let shape = self
            .build_envelope_shape(bodies, envelope_type)
            .map_err(|c| simplify_failure(feature, c))?;
        self.name_envelope_solid(feature, output_index, shape)
            .map_err(|c| simplify_failure(feature, c))
    }

    fn name_envelope_solid(
        &self,
        feature: FeatureId,
        output_index: u32,
        shape: Shape,
    ) -> Result<NamedSolid, String> {
        let res = self.source_body_resolution(&shape)?;
        let named = BlendNamedTopology::from_simplify_envelope(
            self.history,
            self.document,
            feature,
            output_index,
            shape,
            res,
        )?;
        Ok(NamedSolid::Derived(Box::new(named)))
    }

    fn build_envelope_shape(
        &self,
        bodies: &[&NamedSolid],
        envelope_type: SimplifyEnvelopeType,
    ) -> Result<Shape, String> {
        if bodies.is_empty() {
            return Err("simplify envelope: expected at least one target solid".into());
        }
        let shapes: Vec<&Shape> = bodies
            .iter()
            .map(|b| b.native_shape(self.history, self.document))
            .collect::<Result<_, _>>()?;
        envelope_solid(&shapes, envelope_type)
    }
}

pub(super) fn shape_bounding_box(shape: &Shape) -> Result<[f64; 6], String> {
    let mut bounds = BoundingBox3::default();
    BRepBndLib::add_optimal(shape, &mut bounds, false, false)
        .map_err(|cause| format!("simplify bounds: {cause}"))?;
    let limits = bounds
        .get()
        .map_err(|cause| format!("simplify bounds extent: {cause}"))?;
    if limits.iter().any(|value| !value.is_finite()) {
        return Err(format!(
            "simplify bounds {limits:?}: expected finite coordinates"
        ));
    }
    Ok(limits)
}

fn simplify_failure(feature: FeatureId, message: String) -> PartFeatureFailure<EvaluationFailure> {
    PartFeatureFailure::Kernel(
        crate::kernel::EvaluationPhase::Prism
            .refused(
                crate::kernel::EvaluationFailureKind::InvalidResult,
                crate::kernel::EvaluationEntity::Body,
                message,
            )
            .for_feature(feature),
    )
}
