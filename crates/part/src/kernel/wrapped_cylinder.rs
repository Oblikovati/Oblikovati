// SPDX-License-Identifier: GPL-2.0-only
//! Wrapped cylindrical sketch support, preview, and Boss/Pocket evaluation via `martensite-tksketch` (#4187, #4189).

use crate::kernel::{
    BlendNamedTopology, EvaluationEntity, EvaluationFailure, EvaluationFailureKind,
    EvaluationPhase, NamedSolid, PrismMeshOptions, PrismPresentation, PrismResolutionPolicy,
};
use crate::{
    feature::{
        FeatureId,
        sketch_prism::{
            ResolvedWrappedCylinderPrism, SketchDirectedCurve, SketchPrismSelection,
            WrappedCylinderExtrudeKind,
        },
    },
    history::DocumentEditHistory,
    identity::DocumentGuid,
    sketch::SketchPlane,
};
use martensite_tkbo::profile_extrusion::{
    LoopUse, PlanarProofWorkLimit, ProfileCurveId, ProfileLoop, Resolution,
};
use martensite_tkbrep::{
    brep_adaptor::BRepAdaptorSurface,
    topods::{self, Face, Shape},
};
use martensite_tkg3d::{
    adaptor3d::Adaptor3dSurface,
    top_abs::{Orientation, State},
};
use martensite_tkmath::geom_abs::SurfaceType;
use martensite_tksketch::surface_sketch::{
    CylinderFeatureKind, CylinderSupport, SurfaceRegionId, WrappedNormalOptions,
    WrappedNormalRequest, WrappedRegionSelection, WrappedVolumePolicy,
    attachment::{CylinderFaceAttachment, FaceAttachmentId, OutOfSupportPolicy, SupportRevision},
};

#[path = "wrapped_cylinder_certified.rs"]
mod certified;
#[path = "wrapped_cylinder_support.rs"]
mod support;
pub use support::WrappedCylinderSupportInfo;

/// Inspect a named face using a `PrismResolutionPolicy`; returns `Ok(Some(_))` for a cylindrical face.
pub fn inspect_named_cylinder_face_with_policy(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    face_key: &[u8],
    seam_angle: f64,
    policy: PrismResolutionPolicy,
) -> Result<Option<WrappedCylinderSupportInfo>, String> {
    inspect_named_cylinder_face(
        body,
        history,
        document,
        face_key,
        seam_angle,
        wrapped_resolution(policy),
    )
}

/// Inspect a named face on `body`; returns `Ok(Some(_))` for a cylindrical face and `Ok(None)` for non-cylindrical faces.
pub fn inspect_named_cylinder_face(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    face_key: &[u8],
    seam_angle: f64,
    resolution: Resolution,
) -> Result<Option<WrappedCylinderSupportInfo>, String> {
    let shape = body.native_shape(history, document)?;
    let face_shape = body.native_face(history, document, face_key)?;
    let face = topods::face(face_shape)
        .map_err(|cause| format!("wrapped cylinder face: expected a face: {cause}"))?;
    let adaptor = BRepAdaptorSurface::with_face(&face, false)
        .map_err(|cause| format!("wrapped cylinder adaptor: {cause}"))?;
    if !matches!(adaptor.get_type(), Ok(SurfaceType::Cylinder)) {
        return Ok(None);
    }
    let (_, info) = capture_cylinder_attachment(shape, face_shape, seam_angle, 1, resolution)?;
    Ok(Some(info))
}

/// Capture a revision-bound `CylinderFaceAttachment` and its analytic `WrappedCylinderSupportInfo`.
pub fn capture_cylinder_attachment(
    body: &Shape,
    face_shape: &Shape,
    seam_angle: f64,
    revision: u64,
    resolution: Resolution,
) -> Result<(CylinderFaceAttachment, WrappedCylinderSupportInfo), String> {
    if !seam_angle.is_finite() {
        return Err(format!(
            "wrapped cylinder seam angle {seam_angle}: expected a finite radian value"
        ));
    }
    let face = topods::face(face_shape)
        .map_err(|cause| format!("wrapped cylinder face: expected a face: {cause}"))?;
    let info = extract_cylinder_support_info(&face, seam_angle)?;
    let attachment = CylinderFaceAttachment::capture(
        FaceAttachmentId(1),
        SupportRevision(revision),
        body,
        &face,
        resolution,
    )
    .map_err(|cause| format!("wrapped cylinder attachment capture: {cause}"))?;
    Ok((attachment, info))
}

fn extract_cylinder_support_info(
    face: &Face,
    seam_angle: f64,
) -> Result<WrappedCylinderSupportInfo, String> {
    let adaptor = cylinder_face_adaptor(face)?;
    let cylinder = adaptor
        .cylinder()
        .map_err(|cause| format!("wrapped cylinder geometry: {cause}"))?;
    let reflected = !cylinder
        .direct()
        .map_err(|cause| format!("wrapped cylinder handedness: {cause}"))?;
    let frame = cylinder.position();
    let raw_axis = *frame.direction().coordinates();
    let axis = if reflected {
        raw_axis.map(|c| -c)
    } else {
        raw_axis
    };
    Ok(WrappedCylinderSupportInfo {
        origin: *frame.location().coordinates(),
        axis,
        radial: *frame.x_direction().coordinates(),
        radius: cylinder.radius(),
        seam_angle,
        v_bounds: cylinder_v_bounds(&adaptor, reflected)?,
        outward_normal_forward: cylinder_outward_normal_forward(face, reflected)?,
    })
}

fn cylinder_face_adaptor(face: &Face) -> Result<BRepAdaptorSurface, String> {
    let adaptor = BRepAdaptorSurface::with_face(face, false)
        .map_err(|cause| format!("wrapped cylinder adaptor: {cause}"))?;
    if !matches!(adaptor.get_type(), Ok(SurfaceType::Cylinder)) {
        return Err("wrapped cylinder face: expected a cylindrical lateral face".into());
    }
    Ok(adaptor)
}

fn cylinder_v_bounds(adaptor: &BRepAdaptorSurface, reflected: bool) -> Result<[f64; 2], String> {
    let v0 = adaptor
        .first_v_parameter()
        .map_err(|cause| format!("wrapped cylinder v0: {cause}"))?;
    let v1 = adaptor
        .last_v_parameter()
        .map_err(|cause| format!("wrapped cylinder v1: {cause}"))?;
    Ok(if reflected {
        [(-v1).min(-v0), (-v1).max(-v0)]
    } else {
        [v0.min(v1), v0.max(v1)]
    })
}

fn cylinder_outward_normal_forward(face: &Face, reflected: bool) -> Result<bool, String> {
    let chart_orient = match (face.orientation(), reflected) {
        (Orientation::Forward, true) => Orientation::Reversed,
        (Orientation::Reversed, true) => Orientation::Forward,
        (other, _) => other,
    };
    match chart_orient {
        Orientation::Forward => Ok(true),
        Orientation::Reversed => Ok(false),
        other => Err(format!(
            "wrapped cylinder face orientation {other:?}: expected Forward or Reversed"
        )),
    }
}

/// Map native `(u, v)` on a captured `CylinderFaceAttachment` into developed `(s, z)` with revision checks.
pub fn develop_cylinder_uv(
    attachment: &CylinderFaceAttachment,
    revision: u64,
    seam_angle: f64,
    uv: [f64; 2],
    refuse_outside: bool,
) -> Result<([f64; 2], bool), String> {
    let policy = if refuse_outside {
        OutOfSupportPolicy::Refuse
    } else {
        OutOfSupportPolicy::Report
    };
    let chart = attachment
        .authoring_chart(SupportRevision(revision), seam_angle)
        .map_err(|cause| format!("wrapped cylinder chart: {cause}"))?;
    let hit = chart
        .develop_parameters(SupportRevision(revision), uv, policy)
        .map_err(|cause| format!("wrapped cylinder develop_parameters: {cause}"))?;
    let inside = hit.trim_state != State::Out;
    Ok(([hit.coordinates[0].value, hit.coordinates[1].value], inside))
}

/// Build a preview mesh for a wrapped cylindrical Boss or Pocket without modifying the document.
#[allow(clippy::too_many_arguments)]
pub fn preview_wrapped_cylinder_extrusion(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    input: ResolvedWrappedCylinderPrism<'_>,
    policy: PrismResolutionPolicy,
    mesh_options: PrismMeshOptions,
    cancelled: impl FnMut() -> bool + Send,
) -> Result<PrismPresentation, EvaluationFailure> {
    let shape = body.native_shape(history, document).map_err(invalid_ref)?;
    let face_shape = body
        .native_face(history, document, input.support.face().key())
        .map_err(invalid_ref)?;
    let (face, attachment, request) = prepare_wrapped_input(shape, face_shape, &input, policy)?;
    if certified::is_certified_full_cylinder(face_shape, &face, &request.support) {
        return certified::preview_certified(
            &attachment,
            feature_kind(input.kind),
            &request,
            mesh_options,
            cancelled,
        );
    }
    preview_general_cylinder(&attachment, &request, mesh_options, cancelled)
}

fn prepare_wrapped_input(
    shape: &Shape,
    face_shape: &Shape,
    input: &ResolvedWrappedCylinderPrism<'_>,
    policy: PrismResolutionPolicy,
) -> Result<(Face, CylinderFaceAttachment, WrappedNormalRequest), EvaluationFailure> {
    let face = topods::face(face_shape)
        .map_err(|cause| invalid_ref(format!("wrapped cylinder face: {cause}")))?;
    let resolution = wrapped_resolution(policy);
    let (attachment, info) =
        capture_cylinder_attachment(shape, face_shape, input.support.seam_angle(), 1, resolution)
            .map_err(invalid_ref)?;
    let request = build_wrapped_request(&info, input, policy)?;
    Ok((face, attachment, request))
}

fn preview_general_cylinder(
    attachment: &CylinderFaceAttachment,
    request: &WrappedNormalRequest,
    mesh_options: PrismMeshOptions,
    cancelled: impl FnMut() -> bool + Send,
) -> Result<PrismPresentation, EvaluationFailure> {
    let trimmed = attachment
        .extrude_within_trim_band_with_cancel(SupportRevision(1), request, cancelled)
        .map_err(|cause| prism_err(format!("wrapped cylinder preview: {cause}")))?;
    let native = trimmed
        .extrusion()
        .export_native()
        .map_err(|cause| prism_err(format!("wrapped cylinder preview export: {cause}")))?;
    crate::kernel::prism::mesh::derive_shape_presentation(&native.bodies, mesh_options)
        .map_err(|cause| prism_err(format!("wrapped cylinder preview mesh: {cause}")))
}

/// Commit a validated wrapped cylindrical Boss or Pocket on a cylindrical face attachment.
#[allow(clippy::too_many_arguments)]
pub fn evaluate_wrapped_cylinder_extrusion(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    feature: FeatureId,
    input: ResolvedWrappedCylinderPrism<'_>,
    policy: PrismResolutionPolicy,
    cancelled: impl FnMut() -> bool + Send,
) -> Result<NamedSolid, EvaluationFailure> {
    let shape = body
        .native_shape(history, document)
        .map_err(|cause| invalid_ref(cause).for_feature(feature))?;
    let face_shape = body
        .native_face(history, document, input.support.face().key())
        .map_err(|cause| invalid_ref(cause).for_feature(feature))?;
    let primary_body = body
        .body_reference_key(history, document)
        .map_err(|cause| invalid_ref(cause).for_feature(feature))?
        .to_vec();
    let committed_body = run_wrapped_commit(shape, face_shape, feature, &input, policy, cancelled)?;
    wrap_committed_solid(history, document, feature, primary_body, committed_body)
}

fn run_wrapped_commit(
    shape: &Shape,
    face_shape: &Shape,
    feature: FeatureId,
    input: &ResolvedWrappedCylinderPrism<'_>,
    policy: PrismResolutionPolicy,
    cancelled: impl FnMut() -> bool + Send,
) -> Result<Shape, EvaluationFailure> {
    let (face, attachment, request) = prepare_wrapped_input(shape, face_shape, input, policy)
        .map_err(|cause| cause.for_feature(feature))?;
    let kind = feature_kind(input.kind);
    if certified::is_certified_full_cylinder(face_shape, &face, &request.support) {
        return certified::commit_certified(&attachment, kind, &request, feature, cancelled);
    }
    commit_general_cylinder(&attachment, kind, &request, feature, cancelled)
}

fn commit_general_cylinder(
    attachment: &CylinderFaceAttachment,
    kind: CylinderFeatureKind,
    request: &WrappedNormalRequest,
    feature: FeatureId,
    cancelled: impl FnMut() -> bool + Send,
) -> Result<Shape, EvaluationFailure> {
    let committed = attachment
        .apply_wrapped_profile_with_cancel(SupportRevision(1), kind, request, cancelled)
        .map_err(|cause| {
            prism_err(format!("wrapped cylinder {kind:?}: {cause}")).for_feature(feature)
        })?;
    let detached = committed.export_native().map_err(|cause| {
        prism_err(format!("wrapped cylinder {kind:?} export: {cause}")).for_feature(feature)
    })?;
    Ok(detached.body)
}

fn wrap_committed_solid(
    history: &DocumentEditHistory,
    document: DocumentGuid,
    feature: FeatureId,
    primary_body: Vec<u8>,
    committed_body: Shape,
) -> Result<NamedSolid, EvaluationFailure> {
    let topology = BlendNamedTopology::from_wrapped_cylinder_preserving_body(
        history,
        document,
        feature,
        primary_body,
        Vec::new(),
        committed_body,
        None,
    )
    .map_err(|cause| {
        EvaluationPhase::Naming
            .refused(
                EvaluationFailureKind::InvalidReference,
                EvaluationEntity::Body,
                format!("wrapped cylinder naming: {cause}"),
            )
            .for_feature(feature)
    })?;
    Ok(NamedSolid::Derived(Box::new(topology)))
}

impl crate::kernel::CertifiedNamedSolidEvaluator<'_> {
    pub(crate) fn evaluate_named_wrapped_cylinder(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: ResolvedWrappedCylinderPrism<'_>,
    ) -> Result<NamedSolid, crate::feature::part::PartFeatureFailure<EvaluationFailure>> {
        let Some(policy) = self.resolution_policy() else {
            return Err(crate::feature::part::PartFeatureFailure::Unsupported(
                "wrapped cylinder extrusion: expected an explicit model resolution policy".into(),
            ));
        };
        evaluate_wrapped_cylinder_extrusion(
            body,
            self.history,
            self.document,
            feature,
            input,
            policy,
            || false,
        )
        .map_err(crate::feature::part::PartFeatureFailure::Kernel)
    }
}

fn build_wrapped_request(
    info: &WrappedCylinderSupportInfo,
    input: &ResolvedWrappedCylinderPrism<'_>,
    policy: PrismResolutionPolicy,
) -> Result<WrappedNormalRequest, EvaluationFailure> {
    let (profile, _) = crate::kernel::sketch_prism::regions::input::profile(
        input.sketch.geometry(),
        SketchPlane::xy(),
    )?;
    let support = CylinderSupport {
        origin: info.origin,
        axis: info.axis,
        radial: info.radial,
        radius: info.radius,
        chart_origin: info.seam_angle,
        normal: info.normal_sense(input.kind),
    };
    Ok(WrappedNormalRequest {
        profile,
        selections: collect_wrapped_selections(input),
        support,
        depths: [0.0, input.depth],
        options: wrapped_normal_options(policy),
    })
}

fn collect_wrapped_selections(
    input: &ResolvedWrappedCylinderPrism<'_>,
) -> Vec<WrappedRegionSelection> {
    let mut selections = Vec::with_capacity(1 + input.additional_outputs.len());
    selections.push(convert_selection(1, input.selection));
    for (idx, extra) in input.additional_outputs.iter().enumerate() {
        selections.push(convert_selection((idx + 2) as u64, &extra.selection));
    }
    selections
}

fn wrapped_normal_options(policy: PrismResolutionPolicy) -> WrappedNormalOptions {
    let base = policy_reference(policy);
    let spatial_error = (base.weld * 10.0).clamp(
        crate::tolerances::COARSE_SOLVER_TOL,
        crate::tolerances::SWEEP_ANGULAR_TOL,
    );
    WrappedNormalOptions {
        spatial_error,
        planar_work: PlanarProofWorkLimit::CurrentDefault,
        maximum_fit_level: 8,
        volume: WrappedVolumePolicy::Refuse(crate::tolerances::SWEEP_ANGULAR_TOL),
    }
}

fn feature_kind(kind: WrappedCylinderExtrudeKind) -> CylinderFeatureKind {
    match kind {
        WrappedCylinderExtrudeKind::Boss => CylinderFeatureKind::Boss,
        WrappedCylinderExtrudeKind::Pocket => CylinderFeatureKind::Pocket,
    }
}

fn convert_selection(region_id: u64, selection: &SketchPrismSelection) -> WrappedRegionSelection {
    WrappedRegionSelection {
        region: SurfaceRegionId(region_id),
        outer: convert_loop(&selection.outer),
        holes: selection
            .holes
            .iter()
            .map(|hole| convert_loop(hole))
            .collect(),
    }
}

fn convert_loop(curves: &[SketchDirectedCurve]) -> ProfileLoop {
    ProfileLoop {
        uses: curves
            .iter()
            .map(|use_item| LoopUse {
                curve: ProfileCurveId(use_item.curve.0),
                reversed: use_item.reversed,
            })
            .collect(),
    }
}

fn policy_reference(policy: PrismResolutionPolicy) -> crate::kernel::PrismResolution {
    match policy {
        PrismResolutionPolicy::Fixed(resolution) => resolution,
        PrismResolutionPolicy::ModelRelative { reference, .. } => reference,
    }
}

fn wrapped_resolution(policy: PrismResolutionPolicy) -> Resolution {
    policy_reference(policy).kernel()
}

fn invalid_ref(message: String) -> EvaluationFailure {
    EvaluationPhase::Input.refused(
        EvaluationFailureKind::InvalidReference,
        EvaluationEntity::Body,
        message,
    )
}

fn prism_err(message: String) -> EvaluationFailure {
    EvaluationPhase::Prism.refused(
        EvaluationFailureKind::Kernel,
        EvaluationEntity::Body,
        message,
    )
}
