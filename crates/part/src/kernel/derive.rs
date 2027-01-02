// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Derived Part features against external source Part snapshots.
use crate::kernel::body_queries::hex_key;
use crate::kernel::{
    BlendNamedTopology, CertifiedNamedSolidEvaluator, EvaluationFailure, EvaluationFailureKind,
    NamedSolid, PrismResolution,
};
use crate::{
    document::DerivedSource,
    eval_source::PartEvalSnapshot,
    feature::{
        FeatureEvaluationStatus, FeatureHealthRecord, FeatureId,
        derived_part::{DerivedComponent, ResolvedDerivedPart, without_details},
        mirror::ResolvedMirrorPlane,
        part::PartFeatureFailure,
    },
    history::{DocumentEditHistory, SnapshotReplay},
    kernel::{
        checked_shape::{analytic_properties, copy_shape, require_geometry},
        prism::named::{assembly_projection::transform_shape_mat4, solid::fuse_shapes},
        shape_voids::fill_voids,
    },
};
use martensite_tkbrep::topods::Shape;
use martensite_tkmath::gp::{Axis2, Direction3, Point3, Transform3};
use martensite_tktopalgo::brep_builder_api::{BRepBuilderAPIMakeShape, BRepBuilderAPITransform};
use std::borrow::Cow;
use std::collections::BTreeSet;

const SCALE_EPSILON: f64 = 1e-12;

/// One derived solid paired with its optional persistent source body key (`MaintainSolids`).
type DerivedShape = (Option<Vec<u8>>, Shape);

/// The solids of a source and the resolution of the first one.
type SourceShapes = (Vec<DerivedShape>, Option<PrismResolution>);

/// Exported source solids with their persistent body keys and optional resolution.
type ExportedSolids<'a> = (Vec<(Vec<u8>, &'a Shape)>, Option<PrismResolution>);

impl CertifiedNamedSolidEvaluator<'_> {
    pub(crate) fn evaluate_named_derived_part(
        &mut self,
        feature: FeatureId,
        input: ResolvedDerivedPart,
    ) -> Result<Vec<NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        let (inv_ref, inv_res) = (
            EvaluationFailureKind::InvalidReference,
            EvaluationFailureKind::InvalidResult,
        );
        let source = self
            .derive_source(&input)
            .map_err(|m| derive_err(feature, inv_ref, m))?;
        let (shapes, res) = self
            .source_shapes(source, &input)
            .map_err(|m| derive_err(feature, inv_res, m))?;
        self.build_derived_bodies(feature, shapes, res, &input)
    }

    fn build_derived_bodies(
        &mut self,
        feature: FeatureId,
        shapes: Vec<DerivedShape>,
        res: Option<PrismResolution>,
        input: &ResolvedDerivedPart,
    ) -> Result<Vec<NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        let inv_res = EvaluationFailureKind::InvalidResult;
        let mut bodies = Vec::with_capacity(shapes.len());
        let mut used = BTreeSet::new();
        for (source_key, shape) in &shapes {
            let moved = transform_derived_shape(shape, input)
                .map_err(|c| derive_err(feature, inv_res, format!("derive transform: {c}")))?;
            let ordinal = stable_body_ordinal(source_key.as_deref(), &mut used);
            bodies.push(self.build_derived_topology(feature, ordinal, moved, res)?);
        }
        Ok(bodies)
    }

    fn build_derived_topology(
        &mut self,
        feature: FeatureId,
        ordinal: u64,
        shape: Shape,
        res: Option<PrismResolution>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let inv_ref = EvaluationFailureKind::InvalidReference;
        let topo = BlendNamedTopology::from_derived_with_ordinal(
            self.history,
            (self.document, feature, ordinal),
            shape,
            res,
        )
        .map_err(|c| derive_err(feature, inv_ref, format!("derive topology: {c}")))?;
        Ok(NamedSolid::Derived(Box::new(topo)))
    }

    fn derive_source(&self, input: &ResolvedDerivedPart) -> Result<&DerivedSource, String> {
        if !input.include_bodies {
            return Err("derive: expected at least one included solid body".into());
        }
        let path = &input.source_path;
        let source = self.derived_sources.get(path);
        source.ok_or_else(|| format!("derive source {path:?}: source part was not loaded"))
    }
}

fn derive_err(
    feature: FeatureId,
    kind: EvaluationFailureKind,
    msg: String,
) -> PartFeatureFailure<EvaluationFailure> {
    crate::kernel::prism::named::solid::eval_helpers::prism_failure_kind(feature, kind, msg)
}

impl CertifiedNamedSolidEvaluator<'_> {
    /// Evaluate the source as its own document and collect its solids according to `input.style`.
    fn source_shapes(
        &self,
        source: &DerivedSource,
        input: &ResolvedDerivedPart,
    ) -> Result<SourceShapes, String> {
        let name = &input.source_name;
        let snapshot = simplified(&source.snapshot, input.component.as_ref())
            .map_err(|cause| format!("derive source {name:?}: {cause}"))?;
        let replay = SnapshotReplay::new(&snapshot)?;
        let (history, policy) = (replay.history(), self.resolution_policy());
        let mut nested =
            CertifiedNamedSolidEvaluator::with_optional_policy(history, source.document, policy)
                .with_derived_sources(&source.sources);
        let evaluation = nested
            .evaluate_private_candidate(history.snapshot())
            .map_err(|cause| format!("derive source {name:?}: {cause}"))?;
        require_healthy(source, evaluation.health(), name)?;
        let (shapes, resolution) = exported_solids(source, evaluation.ordered_bodies(), history)?;
        Ok((collect_by_style(&shapes, input.style, name)?, resolution))
    }
}

fn stable_body_ordinal(source_key: Option<&[u8]>, used: &mut BTreeSet<u64>) -> u64 {
    let mut ordinal = match source_key {
        None => 1,
        Some(bytes) => fnv1a_64(bytes).max(2),
    };
    while !used.insert(ordinal) {
        ordinal = ordinal.wrapping_add(1).max(2);
    }
    ordinal
}

fn fnv1a_64(bytes: &[u8]) -> u64 {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    bytes
        .iter()
        .fold(OFFSET, |h, &b| (h ^ u64::from(b)).wrapping_mul(PRIME))
}

fn collect_by_style(
    solids: &[(Vec<u8>, &Shape)],
    style: crate::feature::derived_part::DeriveStyle,
    name: &str,
) -> Result<Vec<DerivedShape>, String> {
    if solids.is_empty() {
        return Err(format!(
            "derive source {name:?} has 0 exported solid bodies: expected at least one"
        ));
    }
    if style == crate::feature::derived_part::DeriveStyle::MaintainSolids {
        return Ok(solids
            .iter()
            .map(|(k, s)| (Some(k.clone()), (*s).clone()))
            .collect());
    }
    let shapes: Vec<&Shape> = solids.iter().map(|(_, s)| *s).collect();
    Ok(vec![(None, join_solids(&shapes, name)?)])
}

/// The solids that the source gives to other parts (with persistent body keys),
/// and the resolution of the first one.
fn exported_solids<'a>(
    source: &DerivedSource,
    bodies: impl Iterator<Item = &'a NamedSolid>,
    history: &'a DocumentEditHistory,
) -> Result<ExportedSolids<'a>, String> {
    let scope = history.evaluation_scope();
    let (mut solids, mut resolution) = (Vec::new(), None);
    for body in bodies.filter(|body| !body.is_surface()) {
        let key = body.body_reference_key(&scope, source.document)?;
        if source.withheld.contains(&hex_key(key)) {
            continue;
        }
        if solids.is_empty() {
            resolution = resolution_of(body);
        }
        solids.push((key.to_vec(), body.native_shape(history, source.document)?));
    }
    Ok((solids, resolution))
}

fn resolution_of(body: &NamedSolid) -> Option<PrismResolution> {
    match body {
        NamedSolid::Prism(prism) => prism.certification().map(|item| item.resolution),
        NamedSolid::Derived(derived) => derived.resolution(),
    }
}

fn simplified<'a>(
    source: &'a PartEvalSnapshot,
    component: Option<&DerivedComponent>,
) -> Result<Cow<'a, PartEvalSnapshot>, String> {
    match component.map(|it| it.removed.as_slice()) {
        None | Some([]) => Ok(Cow::Borrowed(source)),
        Some(removed) => without_details(source, removed).map(Cow::Owned),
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

fn transform_derived_shape(source: &Shape, input: &ResolvedDerivedPart) -> Result<Shape, String> {
    let mut copier = copy_shape(source, "derived source").map_err(|cause| cause.to_string())?;
    let mut shape = copier.shape().map_err(|cause| cause.to_string())?.clone();
    if (input.scale - 1.0).abs() > SCALE_EPSILON {
        shape = moved(&shape, scaling(input.scale)?)?;
    }
    if let Some(plane) = input.mirror {
        shape = moved(&shape, reflection(plane)?)?;
    }
    if let Some(component) = &input.component {
        shape = placed(&shape, component)?;
    }
    let result = "derived result";
    require_geometry(&shape, result).map_err(|cause| cause.to_string())?;
    analytic_properties(&shape, result).map_err(|cause| cause.to_string())?;
    Ok(shape)
}

fn scaling(factor: f64) -> Result<Transform3, String> {
    let mut scaling = Transform3::default();
    let set = scaling.set_scale(Point3::default(), factor);
    set.map_err(|cause| cause.to_string())?;
    Ok(scaling)
}

fn reflection(plane: ResolvedMirrorPlane) -> Result<Transform3, String> {
    let ([x, y, z], [nx, ny, nz]) = (plane.origin, plane.normal);
    let normal = Direction3::new(nx, ny, nz).map_err(|cause| cause.to_string())?;
    let frame = Axis2::new(Point3::new(x, y, z), normal).map_err(|cause| cause.to_string())?;
    Ok(Transform3::mirror_plane(frame))
}

fn moved(shape: &Shape, transform: Transform3) -> Result<Shape, String> {
    let mut moved = BRepBuilderAPITransform::with_shape(shape, transform, true, false)
        .map_err(|cause| cause.to_string())?;
    let shape = moved.shape().map_err(|cause| cause.to_string())?;
    Ok(shape.clone())
}

/// The body in the frame of its assembly (#4433).
fn placed(shape: &Shape, component: &DerivedComponent) -> Result<Shape, String> {
    let shape = match component.fill_voids {
        true => fill_voids(shape)?,
        false => shape.clone(),
    };
    transform_shape_mat4(&shape, &component.placement)
}
