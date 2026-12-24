// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Derived Part features against external source Part snapshots.
use crate::kernel::body_queries::hex_key;
use crate::kernel::{
    BlendNamedTopology, CertifiedNamedSolidEvaluator, EvaluationFailure, EvaluationFailureKind,
    NamedSolid, PrismResolution,
};
use crate::{
    document::DerivedSource,
    feature::{
        FeatureEvaluationStatus, FeatureHealthRecord, FeatureId,
        derived_part::{DeriveMirrorPlane, ResolvedDerivedPart},
        part::PartFeatureFailure,
    },
    history::SnapshotReplay,
    kernel::prism::named::solid::fuse_shapes,
};
use martensite_tkbrep::topods::Shape;
use martensite_tkmath::gp::{Axis2, Direction3, Point3, Transform3};
use martensite_tktopalgo::brep_builder_api::{BRepBuilderAPIMakeShape, BRepBuilderAPITransform};
use oblikovati_foundation::HasEvaluationScope;

const SCALE_EPSILON: f64 = 1e-12;

/// The one body of a source, and the resolution that made it.
type SourceShape = (Shape, Option<PrismResolution>);

impl CertifiedNamedSolidEvaluator<'_> {
    pub(crate) fn evaluate_named_derived_part(
        &mut self,
        feature: FeatureId,
        input: ResolvedDerivedPart,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let failure = |kind| {
            move |msg| {
                crate::kernel::prism::named::solid::eval_helpers::prism_failure_kind(
                    feature, kind, msg,
                )
            }
        };
        let source = self.derive_source(&input);
        let source = source.map_err(failure(EvaluationFailureKind::InvalidReference))?;
        let shape = self.source_shape(source, &input.source_name);
        let (shape, resolution) = shape.map_err(failure(EvaluationFailureKind::InvalidResult))?;
        let shape = transform_derived_shape(&shape, input.scale, input.mirror)
            .map_err(|cause| format!("derive transform: {cause}"))
            .map_err(failure(EvaluationFailureKind::InvalidResult))?;
        let topology = BlendNamedTopology::from_derived(
            self.history,
            self.document,
            feature,
            shape,
            resolution,
        );
        let topology = topology
            .map_err(|cause| format!("derive topology: {cause}"))
            .map_err(failure(EvaluationFailureKind::InvalidReference))?;
        Ok(NamedSolid::Derived(Box::new(topology)))
    }

    fn derive_source(&self, input: &ResolvedDerivedPart) -> Result<&DerivedSource, String> {
        if !input.include_bodies {
            return Err("derive: expected at least one included solid body".into());
        }
        let path = &input.source_path;
        let source = self.derived_sources.get(path);
        source.ok_or_else(|| format!("derive source {path:?}: source part was not loaded"))
    }

    /// Evaluate the source as its own document, and join its solids.
    fn source_shape(&self, source: &DerivedSource, name: &str) -> Result<SourceShape, String> {
        let replay = SnapshotReplay::new(&source.snapshot)?;
        let (history, policy) = (replay.history(), self.resolution_policy());
        let mut nested =
            CertifiedNamedSolidEvaluator::with_optional_policy(history, source.document, policy)
                .with_derived_sources(&source.sources);
        let evaluation = nested
            .evaluate_private_candidate(history.snapshot())
            .map_err(|cause| format!("derive source {name:?}: {cause}"))?;
        require_healthy(source, evaluation.health(), name)?;
        let scope = history.evaluation_scope();
        let mut solids = Vec::new();
        for body in evaluation.ordered_bodies().filter(|it| !it.is_surface()) {
            let key = body.body_reference_key(&scope, source.document)?;
            if !source.withheld.contains(&hex_key(key)) {
                solids.push(body);
            }
        }
        let shapes = solids
            .iter()
            .map(|body| body.native_shape(history, source.document));
        let shapes = shapes.collect::<Result<Vec<_>, _>>()?;
        let resolution = solids.first().and_then(|body| match body {
            NamedSolid::Prism(prism) => prism.certification().map(|item| item.resolution),
            NamedSolid::Derived(derived) => derived.resolution(),
        });
        Ok((join_solids(&shapes, name)?, resolution))
    }
}

/// The body of a source with a sick feature is not the body that its author wants.
fn require_healthy(
    source: &DerivedSource,
    health: &[FeatureHealthRecord<PartFeatureFailure<EvaluationFailure>>],
    name: &str,
) -> Result<(), String> {
    use FeatureEvaluationStatus::{Healthy, Suppressed};
    let is_sick = |status: &_| !matches!(status, Healthy | Suppressed);
    let Some(sick) = health.iter().find(|record| is_sick(&record.status)) else {
        return Ok(());
    };
    let feature = source.snapshot.work_geometry.get(sick.feature);
    let feature = feature.map_or_else(|_| "?".into(), |feature| feature.name().to_owned());
    Err(format!(
        "derive source {name:?}: feature {feature:?} has an error: {:?}",
        sick.status
    ))
}

/// The style `SingleSolid`: solids that touch become one, and others stay parts of one body.
fn join_solids(shapes: &[&Shape], name: &str) -> Result<Shape, String> {
    let Some((first, others)) = shapes.split_first() else {
        return Err(format!(
            "derive source {name:?} has 0 exported solid bodies: expected at least one"
        ));
    };
    let join = |joined: Shape, other: &&Shape| fuse_shapes(&joined, other);
    others.iter().try_fold((*first).clone(), join)
}

fn transform_derived_shape(
    source: &Shape,
    scale: f64,
    mirror: Option<DeriveMirrorPlane>,
) -> Result<Shape, String> {
    let mut copier = crate::kernel::checked_shape::copy_shape(source, "derived source")
        .map_err(|cause| cause.to_string())?;
    let mut shape = copier.shape().map_err(|cause| cause.to_string())?.clone();
    if (scale - 1.0).abs() > SCALE_EPSILON {
        let mut scale_trsf = Transform3::default();
        scale_trsf
            .set_scale(Point3::default(), scale)
            .map_err(|cause| cause.to_string())?;
        let mut scaled = BRepBuilderAPITransform::with_shape(&shape, scale_trsf, true, false)
            .map_err(|cause| cause.to_string())?;
        shape = scaled.shape().map_err(|cause| cause.to_string())?.clone();
    }
    if let Some(plane) = mirror {
        let [nx, ny, nz] = match plane {
            DeriveMirrorPlane::XY => [0.0, 0.0, 1.0],
            DeriveMirrorPlane::YZ => [1.0, 0.0, 0.0],
            DeriveMirrorPlane::XZ => [0.0, 1.0, 0.0],
        };
        let direction = Direction3::new(nx, ny, nz).map_err(|cause| cause.to_string())?;
        let frame = Axis2::new(Point3::default(), direction).map_err(|cause| cause.to_string())?;
        let mirror_trsf = Transform3::mirror_plane(frame);
        let mut mirrored = BRepBuilderAPITransform::with_shape(&shape, mirror_trsf, true, false)
            .map_err(|cause| cause.to_string())?;
        shape = mirrored.shape().map_err(|cause| cause.to_string())?.clone();
    }
    crate::kernel::checked_shape::require_geometry(&shape, "derived result")
        .map_err(|cause| cause.to_string())?;
    crate::kernel::checked_shape::analytic_properties(&shape, "derived result")
        .map_err(|cause| cause.to_string())?;
    Ok(shape)
}
