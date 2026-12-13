// SPDX-License-Identifier: GPL-2.0-only
//! Request-building, resolution-policy, and diagnostic error helpers for wrapped cylindrical
//! sketch extrusions (#4187, #4189).

use crate::{
    feature::sketch_prism::{
        ResolvedWrappedCylinderPrism, SketchDirectedCurve, SketchPrismSelection,
        WrappedCylinderExtrudeKind,
    },
    kernel::{
        EvaluationEntity, EvaluationFailure, EvaluationFailureKind, EvaluationPhase,
        PrismResolution, PrismResolutionPolicy, WrappedCylinderSupportInfo,
    },
    sketch::SketchPlane,
};
use martensite_tkbo::profile_extrusion::{
    LoopUse, PlanarProofWorkLimit, ProfileCurveId, ProfileLoop, Resolution,
};
use martensite_tksketch::surface_sketch::{
    CylinderFeatureKind, CylinderSupport, SurfaceRegionId, WrappedNormalOptions,
    WrappedNormalRequest, WrappedRegionSelection, WrappedVolumePolicy,
};

pub(super) fn build_wrapped_request(
    info: &WrappedCylinderSupportInfo,
    input: &ResolvedWrappedCylinderPrism<'_>,
    policy: PrismResolutionPolicy,
) -> Result<WrappedNormalRequest, EvaluationFailure> {
    let (profile, _) = crate::kernel::sketch_prism::regions::input::profile(
        input.sketch.geometry(),
        SketchPlane::xy(),
    )?;
    Ok(WrappedNormalRequest {
        profile,
        selections: collect_wrapped_selections(input),
        support: cylinder_support_for(info, input.kind),
        depths: [0.0, input.depth],
        options: wrapped_normal_options(policy),
    })
}

fn cylinder_support_for(
    info: &WrappedCylinderSupportInfo,
    kind: WrappedCylinderExtrudeKind,
) -> CylinderSupport {
    CylinderSupport {
        origin: info.origin,
        axis: info.axis,
        radial: info.radial,
        radius: info.radius,
        chart_origin: info.seam_angle,
        normal: info.normal_sense(kind),
    }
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
        crate::tolerances::WRAPPED_SPATIAL_ERROR_CAP_CM,
    );
    WrappedNormalOptions {
        spatial_error,
        planar_work: PlanarProofWorkLimit::CurrentDefault,
        maximum_fit_level: 8,
        volume: WrappedVolumePolicy::Refuse(crate::tolerances::WRAPPED_VOLUME_RATIO_TOL),
    }
}

pub(super) fn feature_kind(kind: WrappedCylinderExtrudeKind) -> CylinderFeatureKind {
    match kind {
        WrappedCylinderExtrudeKind::Boss => CylinderFeatureKind::Boss,
        WrappedCylinderExtrudeKind::Pocket => CylinderFeatureKind::Pocket,
    }
}

fn convert_selection(region_id: u64, selection: &SketchPrismSelection) -> WrappedRegionSelection {
    WrappedRegionSelection {
        region: SurfaceRegionId(region_id),
        outer: convert_loop(&selection.outer),
        holes: selection.holes.iter().map(|h| convert_loop(h)).collect(),
    }
}

fn convert_loop(curves: &[SketchDirectedCurve]) -> ProfileLoop {
    let uses = curves
        .iter()
        .map(|u| LoopUse {
            curve: ProfileCurveId(u.curve.0),
            reversed: u.reversed,
        })
        .collect();
    ProfileLoop { uses }
}

fn policy_reference(policy: PrismResolutionPolicy) -> PrismResolution {
    match policy {
        PrismResolutionPolicy::Fixed(resolution) => resolution,
        PrismResolutionPolicy::ModelRelative { reference, .. } => reference,
    }
}

pub(super) fn wrapped_resolution(policy: PrismResolutionPolicy) -> Resolution {
    policy_reference(policy).kernel()
}

pub(super) fn invalid_ref(msg: String) -> EvaluationFailure {
    EvaluationPhase::Input.refused(
        EvaluationFailureKind::InvalidReference,
        EvaluationEntity::Body,
        msg,
    )
}

pub(super) fn prism_err(msg: String) -> EvaluationFailure {
    EvaluationPhase::Prism.refused(EvaluationFailureKind::Kernel, EvaluationEntity::Body, msg)
}
