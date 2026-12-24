// SPDX-License-Identifier: GPL-2.0-only
//! Analytic bounding box/cylinder envelope construction and size queries for Part Simplify (#3918).
use super::*;
use crate::feature::simplify::SimplifyEnvelopeType;
use martensite_tkbrep::topods::Shape;
use martensite_tkmath::{
    bnd::BoundingBox3,
    gp::{Axis2, Direction3, Point3, Transform3, Vector3},
};
use martensite_tkprim::brep_prim_api::{
    BRepPrimAPIMakeBox, BRepPrimAPIMakeCylinder, BRepPrimAPIMakeOneAxis,
};
use martensite_tktopalgo::{
    brep_bnd_lib::BRepBndLib,
    brep_builder_api::{BRepBuilderAPIMakeShape, BRepBuilderAPITransform},
};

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
        if bodies.is_empty() {
            return Err(simplify_failure(
                feature,
                "simplify envelope: expected at least one target solid".into(),
            ));
        }
        let bounds = combined_bounding_box(bodies, self.history, self.document)
            .map_err(|cause| simplify_failure(feature, cause))?;
        let shape = match envelope_type {
            SimplifyEnvelopeType::OrthogonalBoundingBox
            | SimplifyEnvelopeType::OrientedMinimumBoundingBox => build_bounding_box_solid(bounds),
            SimplifyEnvelopeType::OrientedMinimumBoundingCylinder => {
                build_bounding_cylinder_solid(bounds)
            }
        }
        .map_err(|cause| simplify_failure(feature, cause))?;
        let resolution = self
            .source_body_resolution(&shape)
            .map_err(|cause| simplify_failure(feature, cause))?;
        let named = BlendNamedTopology::from_simplify_envelope(
            self.history,
            self.document,
            feature,
            output_index,
            shape,
            resolution,
        )
        .map_err(|cause| simplify_failure(feature, cause))?;
        Ok(NamedSolid::Derived(Box::new(named)))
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

fn combined_bounding_box(
    bodies: &[&NamedSolid],
    history: &DocumentEditHistory,
    document: DocumentGuid,
) -> Result<[f64; 6], String> {
    let mut acc = [
        f64::INFINITY,
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    ];
    for body in bodies {
        let b = body.bounding_box(history, document)?;
        acc[0] = acc[0].min(b[0]);
        acc[1] = acc[1].min(b[1]);
        acc[2] = acc[2].min(b[2]);
        acc[3] = acc[3].max(b[3]);
        acc[4] = acc[4].max(b[4]);
        acc[5] = acc[5].max(b[5]);
    }
    if acc[3] <= acc[0] || acc[4] <= acc[1] || acc[5] <= acc[2] {
        return Err(format!(
            "simplify envelope bounds {acc:?}: expected positive extents along all axes"
        ));
    }
    Ok(acc)
}

fn build_bounding_box_solid(bounds: [f64; 6]) -> Result<Shape, String> {
    let [xmin, ymin, zmin, xmax, ymax, zmax] = bounds;
    let (dx, dy, dz) = (xmax - xmin, ymax - ymin, zmax - zmin);
    let mut maker = BRepPrimAPIMakeBox::from_sizes(dx, dy, dz)
        .map_err(|cause| format!("simplify box envelope: {cause}"))?;
    let solid: Shape = maker
        .solid()
        .map_err(|cause| format!("simplify box solid: {cause}"))?
        .into();
    let mut shift = Transform3::default();
    shift.set_translation(Vector3::new(xmin, ymin, zmin));
    let mut moved = BRepBuilderAPITransform::with_shape(&solid, shift, true, false)
        .map_err(|cause| format!("simplify box transform: {cause}"))?;
    moved
        .shape()
        .cloned()
        .map_err(|cause| format!("simplify box transform result: {cause}"))
}

fn build_bounding_cylinder_solid(bounds: [f64; 6]) -> Result<Shape, String> {
    let [xmin, ymin, zmin, xmax, ymax, zmax] = bounds;
    let (dx, dy, dz) = (xmax - xmin, ymax - ymin, zmax - zmin);
    let cx = 0.5 * (xmin + xmax);
    let cy = 0.5 * (ymin + ymax);
    let cz = 0.5 * (zmin + zmax);
    let candidates = [
        ([xmin, cy, cz], [1.0, 0.0, 0.0], dx, 0.5 * dy.hypot(dz)),
        ([cx, ymin, cz], [0.0, 1.0, 0.0], dy, 0.5 * dx.hypot(dz)),
        ([cx, cy, zmin], [0.0, 0.0, 1.0], dz, 0.5 * dx.hypot(dy)),
    ];
    let mut best = candidates[2];
    let mut best_volume = std::f64::consts::PI * best.3 * best.3 * best.2;
    for candidate in candidates {
        let volume = std::f64::consts::PI * candidate.3 * candidate.3 * candidate.2;
        if volume < best_volume {
            best = candidate;
            best_volume = volume;
        }
    }
    let (origin, dir, height, radius) = best;
    let axis_dir = Direction3::new(dir[0], dir[1], dir[2]).map_err(|cause| cause.to_string())?;
    let axes = Axis2::new(Point3::new(origin[0], origin[1], origin[2]), axis_dir)
        .map_err(|cause| cause.to_string())?;
    let mut maker = BRepPrimAPIMakeCylinder::with_axes(axes, radius, height);
    maker
        .solid()
        .map(Into::into)
        .map_err(|cause| format!("simplify cylinder envelope: {cause}"))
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
