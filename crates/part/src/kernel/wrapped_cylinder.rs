// SPDX-License-Identifier: GPL-2.0-only
//! Wrapped cylindrical sketch support, preview, and Boss/Pocket evaluation via `martensite-tksketch` (#4187, #4189).

use crate::kernel::{
    BlendNamedTopology, EvaluationEntity, EvaluationFailure, EvaluationFailureKind,
    EvaluationPhase, NamedSolid, PrismMeshOptions, PrismPresentation, PrismResolutionPolicy,
};
use crate::{
    feature::{FeatureId, sketch_prism::ResolvedWrappedCylinderPrism},
    history::DocumentEditHistory,
    identity::DocumentGuid,
};
use helpers::{build_wrapped_request, feature_kind, invalid_ref, prism_err, wrapped_resolution};
use martensite_tkbo::profile_extrusion::Resolution;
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
    CylinderFeatureKind, WrappedNormalRequest,
    attachment::{CylinderFaceAttachment, FaceAttachmentId, OutOfSupportPolicy, SupportRevision},
};

#[path = "wrapped_cylinder_certified.rs"]
mod certified;
#[path = "wrapped_cylinder_helpers.rs"]
mod helpers;
#[path = "wrapped_cylinder_support.rs"]
mod support;
pub use support::WrappedCylinderSupportInfo;

/// Inspect a named face using a `PrismResolutionPolicy`; returns `Ok(Some(_))` for a cylindrical face.
///
/// # Example
/// ```no_run
/// # use oblikovati_foundation::{DocumentGuid, HasEvaluationScope};
/// # use oblikovati_part::legacy::kernel::{
/// #     NamedSolid, PrismResolutionPolicy, WrappedCylinderSupportInfo,
/// #     inspect_named_cylinder_face_with_policy,
/// # };
/// # fn demo(b: &NamedSolid, h: &(dyn HasEvaluationScope + 'static), d: DocumentGuid, k: &[u8], p: PrismResolutionPolicy) -> Result<Option<WrappedCylinderSupportInfo>, String> {
/// inspect_named_cylinder_face_with_policy(b, h, d, k, 0.0, p)
/// # }
/// ```
pub fn inspect_named_cylinder_face_with_policy(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    face_key: &[u8],
    seam_angle: f64,
    policy: PrismResolutionPolicy,
) -> Result<Option<WrappedCylinderSupportInfo>, String> {
    let res = wrapped_resolution(policy);
    inspect_named_cylinder_face(body, history, document, face_key, seam_angle, res)
}

/// Inspect a named face on `body`; returns `Ok(Some(_))` for a cylindrical face and `Ok(None)` for non-cylindrical faces.
///
/// # Example
/// ```no_run
/// # use martensite_tkbo::profile_extrusion::Resolution;
/// # use oblikovati_foundation::{DocumentGuid, HasEvaluationScope};
/// # use oblikovati_part::legacy::kernel::{
/// #     NamedSolid, WrappedCylinderSupportInfo, inspect_named_cylinder_face,
/// # };
/// # fn demo(b: &NamedSolid, h: &(dyn HasEvaluationScope + 'static), d: DocumentGuid, k: &[u8], r: Resolution) -> Result<Option<WrappedCylinderSupportInfo>, String> {
/// inspect_named_cylinder_face(b, h, d, k, 0.0, r)
/// # }
/// ```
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
///
/// # Example
/// ```no_run
/// # use martensite_tkbo::profile_extrusion::Resolution;
/// # use martensite_tkbrep::topods::Shape;
/// # use oblikovati_part::legacy::kernel::capture_cylinder_attachment;
/// # fn demo(body: &Shape, face: &Shape, res: Resolution) -> Result<(), String> {
/// let (_attachment, _info) = capture_cylinder_attachment(body, face, 0.0, 1, res)?;
/// # Ok(()) }
/// ```
pub fn capture_cylinder_attachment(
    body: &Shape,
    face_shape: &Shape,
    seam_angle: f64,
    revision: u64,
    resolution: Resolution,
) -> Result<(CylinderFaceAttachment, WrappedCylinderSupportInfo), String> {
    if !seam_angle.is_finite() {
        return Err(format!(
            "wrapped cylinder seam angle {seam_angle}: expected finite radians"
        ));
    }
    let face = topods::face(face_shape).map_err(|c| format!("wrapped cylinder face: {c}"))?;
    let info = extract_cylinder_support_info(&face, seam_angle)?;
    let rev = SupportRevision(revision);
    let att = CylinderFaceAttachment::capture(FaceAttachmentId(1), rev, body, &face, resolution)
        .map_err(|cause| format!("wrapped cylinder attachment capture: {cause}"))?;
    Ok((att, info))
}

struct CylinderSupportFrame {
    origin: [f64; 3],
    axis: [f64; 3],
    radial: [f64; 3],
    radius: f64,
    reflected: bool,
}

fn extract_cylinder_support_info(
    face: &Face,
    seam_angle: f64,
) -> Result<WrappedCylinderSupportInfo, String> {
    let adaptor = cylinder_face_adaptor(face)?;
    let f = cylinder_support_frame(&adaptor)?;
    Ok(WrappedCylinderSupportInfo {
        origin: f.origin,
        axis: f.axis,
        radial: f.radial,
        radius: f.radius,
        seam_angle,
        v_bounds: cylinder_v_bounds(&adaptor, f.reflected)?,
        outward_normal_forward: cylinder_outward_normal_forward(face, f.reflected)?,
    })
}

fn cylinder_support_frame(adaptor: &BRepAdaptorSurface) -> Result<CylinderSupportFrame, String> {
    let cyl = adaptor
        .cylinder()
        .map_err(|c| format!("wrapped cylinder geometry: {c}"))?;
    let reflected = !cyl
        .direct()
        .map_err(|c| format!("wrapped cylinder handedness: {c}"))?;
    let frame = cyl.position();
    let raw = *frame.direction().coordinates();
    let axis = if reflected { raw.map(|c| -c) } else { raw };
    Ok(CylinderSupportFrame {
        origin: *frame.location().coordinates(),
        axis,
        radial: *frame.x_direction().coordinates(),
        radius: cyl.radius(),
        reflected,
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
///
/// # Example
/// ```no_run
/// # use martensite_tksketch::surface_sketch::attachment::CylinderFaceAttachment;
/// # use oblikovati_part::legacy::kernel::develop_cylinder_uv;
/// # fn demo(att: &CylinderFaceAttachment) -> Result<([f64; 2], bool), String> {
/// let (_sz, _inside) = develop_cylinder_uv(att, 1, 0.0, [0.5, 1.0], false)?;
/// # Ok((_sz, _inside)) }
/// ```
pub fn develop_cylinder_uv(
    att: &CylinderFaceAttachment,
    revision: u64,
    seam_angle: f64,
    uv: [f64; 2],
    refuse_outside: bool,
) -> Result<([f64; 2], bool), String> {
    let pol = [OutOfSupportPolicy::Report, OutOfSupportPolicy::Refuse][usize::from(refuse_outside)];
    let rev = SupportRevision(revision);
    let chart = att
        .authoring_chart(rev, seam_angle)
        .map_err(|c| format!("chart: {c}"))?;
    let hit = chart
        .develop_parameters(rev, uv, pol)
        .map_err(|c| format!("develop: {c}"))?;
    let [s, z] = [hit.coordinates[0].value, hit.coordinates[1].value];
    Ok(([s, z], hit.trim_state != State::Out))
}

/// Build a preview mesh for a wrapped cylindrical Boss or Pocket without modifying the document.
///
/// # Example
/// ```no_run
/// # use oblikovati_foundation::{DocumentGuid, HasEvaluationScope};
/// # use oblikovati_part::legacy::{feature::sketch_prism::ResolvedWrappedCylinderPrism, kernel::*};
/// # fn demo(b: &NamedSolid, h: &(dyn HasEvaluationScope + 'static), d: DocumentGuid, i: ResolvedWrappedCylinderPrism<'_>, p: PrismResolutionPolicy, m: PrismMeshOptions) -> Result<PrismPresentation, EvaluationFailure> {
/// preview_wrapped_cylinder_extrusion(b, h, d, i, p, m, || false)
/// # }
/// ```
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
    let (face, att, req) = prepare_wrapped_input(shape, face_shape, &input, policy)?;
    if certified::is_certified_full_cylinder(face_shape, &face, &req.support) {
        let kind = feature_kind(input.kind);
        return certified::preview_certified(&att, kind, &req, mesh_options, cancelled);
    }
    preview_general_cylinder(&att, &req, mesh_options, cancelled)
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
///
/// # Example
/// ```no_run
/// # use oblikovati_foundation::{DocumentGuid, HasEvaluationScope};
/// # use oblikovati_part::legacy::{feature::{FeatureId, sketch_prism::ResolvedWrappedCylinderPrism}, kernel::*};
/// # fn demo(b: &NamedSolid, h: &(dyn HasEvaluationScope + 'static), d: DocumentGuid, f: FeatureId, i: ResolvedWrappedCylinderPrism<'_>, p: PrismResolutionPolicy) -> Result<NamedSolid, EvaluationFailure> {
/// evaluate_wrapped_cylinder_extrusion(b, h, d, f, i, p, || false)
/// # }
/// ```
#[allow(clippy::too_many_arguments)]
pub fn evaluate_wrapped_cylinder_extrusion(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    doc: DocumentGuid,
    feature: FeatureId,
    input: ResolvedWrappedCylinderPrism<'_>,
    policy: PrismResolutionPolicy,
    cancelled: impl FnMut() -> bool + Send,
) -> Result<NamedSolid, EvaluationFailure> {
    let map_ref = |cause| invalid_ref(cause).for_feature(feature);
    let shape = body.native_shape(history, doc).map_err(map_ref)?;
    let key = input.support.face().key();
    let face = body.native_face(history, doc, key).map_err(map_ref)?;
    let primary = body.body_reference_key(history, doc).map_err(map_ref)?;
    let committed = run_wrapped_commit(shape, face, feature, &input, policy, cancelled)?;
    wrap_committed_solid(history, doc, feature, primary.to_vec(), committed)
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
        crate::kernel::PreservedDerivedBody {
            history,
            document,
            feature,
            primary_body,
            deleted: Vec::new(),
            shape: committed_body,
            resolution: None,
        },
    )
    .map_err(|cause| naming_err(feature, cause))?;
    Ok(NamedSolid::Derived(Box::new(topology)))
}

fn naming_err(feature: FeatureId, cause: impl std::fmt::Display) -> EvaluationFailure {
    EvaluationPhase::Naming
        .refused(
            EvaluationFailureKind::InvalidReference,
            EvaluationEntity::Body,
            format!("wrapped cylinder naming: {cause}"),
        )
        .for_feature(feature)
}

impl crate::kernel::CertifiedNamedSolidEvaluator<'_> {
    pub(crate) fn evaluate_named_wrapped_cylinder(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: ResolvedWrappedCylinderPrism<'_>,
    ) -> Result<NamedSolid, crate::feature::part::PartFeatureFailure<EvaluationFailure>> {
        let Some(policy) = self.resolution_policy() else {
            let msg = "wrapped cylinder extrusion: expected an explicit model resolution policy";
            return Err(crate::feature::part::PartFeatureFailure::Unsupported(
                msg.into(),
            ));
        };
        let (h, doc) = (self.history, self.document);
        evaluate_wrapped_cylinder_extrusion(body, h, doc, feature, input, policy, || false)
            .map_err(crate::feature::part::PartFeatureFailure::Kernel)
    }
}
