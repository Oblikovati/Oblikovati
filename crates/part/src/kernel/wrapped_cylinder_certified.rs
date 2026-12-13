// SPDX-License-Identifier: GPL-2.0-only
//! Certified fast-path dispatch for full canonical cylindrical wrapped Boss/Pocket
//! preview and commit via `CylinderFaceAttachment::apply_certified_wrapped_profile_with_cancel`
//! (#4187, #4189).

use crate::{
    feature::FeatureId,
    kernel::{
        EvaluationEntity, EvaluationFailure, EvaluationFailureKind, EvaluationPhase,
        PrismMeshOptions, PrismPresentation,
    },
    tolerances::PLANARITY_SEW_TOL,
};
use martensite_tkbo::profile_extrusion::{PlanarProofVersion, ProfileCurve, SketchProfile};
use martensite_tkbrep::{
    brep_adaptor::BRepAdaptorSurface,
    topexp::Explorer,
    topods::{self, Builder, Compound, Face, Shape},
};
use martensite_tkg3d::{adaptor3d::Adaptor3dSurface, top_abs::ShapeEnum};
use martensite_tksketch::surface_sketch::{
    CertifiedCylinderFeatureResult, CylinderFeatureKind, CylinderFeatureSource, CylinderSupport,
    DetachedCylinderFeature, WrappedNormalRequest, WrappedVolumePolicy,
    attachment::{CylinderFaceAttachment, SupportRevision},
};
use std::f64::consts::TAU;

/// Classify whether `face_shape` and `support` satisfy Martensite's direct certified
/// full-cylinder stock preconditions (full 2π turn, single 4-edge wire, no holes, canonical Z axis).
pub(super) fn is_certified_full_cylinder(
    face_shape: &Shape,
    face: &Face,
    support: &CylinderSupport,
) -> bool {
    let canonical_frame = support.axis == [0.0, 0.0, 1.0]
        && support.radial == [1.0, 0.0, 0.0]
        && support.origin.into_iter().all(f64::is_finite);
    canonical_frame && has_single_full_turn_wire(face_shape, face)
}

fn has_single_full_turn_wire(face_shape: &Shape, face: &Face) -> bool {
    let Ok(adaptor) = BRepAdaptorSurface::with_face(face, false) else {
        return false;
    };
    let (Ok(u0), Ok(u1)) = (adaptor.first_u_parameter(), adaptor.last_u_parameter()) else {
        return false;
    };
    if ((u1 - u0).abs() - TAU).abs() > PLANARITY_SEW_TOL {
        return false;
    }
    single_four_edge_wire(face_shape)
}

fn single_four_edge_wire(face_shape: &Shape) -> bool {
    let Ok(mut wires) = Explorer::new(face_shape, ShapeEnum::Wire, ShapeEnum::Shape) else {
        return false;
    };
    if !wires.more() {
        return false;
    }
    let wire = wires.current().clone();
    if wires.next().is_err() || wires.more() {
        return false;
    }
    count_edges(&wire) == Some(4)
}

fn count_edges(wire: &Shape) -> Option<usize> {
    let mut edges = Explorer::new(wire, ShapeEnum::Edge, ShapeEnum::Shape).ok()?;
    let mut count = 0usize;
    while edges.more() {
        count += 1;
        if count > 4 || edges.next().is_err() {
            return None;
        }
    }
    Some(count)
}

/// Preview a certified wrapped cylindrical Boss or Pocket by extracting generated tool faces.
pub(super) fn preview_certified(
    attachment: &CylinderFaceAttachment,
    kind: CylinderFeatureKind,
    request: &WrappedNormalRequest,
    mesh_options: PrismMeshOptions,
    cancelled: impl FnMut() -> bool + Send,
) -> Result<PrismPresentation, EvaluationFailure> {
    let normalized = normalize_certified_request(request);
    let committed = attachment
        .apply_certified_wrapped_profile_with_cancel(
            SupportRevision(1),
            kind,
            &normalized,
            certified_planar_proof(),
            cancelled,
        )
        .map_err(|cause| prism_err(format!("wrapped cylinder preview: {cause}")))?;
    let detached = committed
        .export_native()
        .map_err(|cause| prism_err(format!("wrapped cylinder preview export: {cause}")))?;
    let tool_shape = collect_tool_faces(&committed, &detached)
        .map_err(|cause| prism_err(format!("wrapped cylinder preview faces: {cause}")))?;
    crate::kernel::prism::mesh::derive_shape_presentation(&tool_shape, mesh_options)
        .map_err(|cause| prism_err(format!("wrapped cylinder preview mesh: {cause}")))
}

/// Commit a certified wrapped cylindrical Boss or Pocket and export its detached B-Rep solid.
pub(super) fn commit_certified(
    attachment: &CylinderFaceAttachment,
    kind: CylinderFeatureKind,
    request: &WrappedNormalRequest,
    feature: FeatureId,
    cancelled: impl FnMut() -> bool + Send,
) -> Result<Shape, EvaluationFailure> {
    let normalized = normalize_certified_request(request);
    let committed = attachment
        .apply_certified_wrapped_profile_with_cancel(
            SupportRevision(1),
            kind,
            &normalized,
            certified_planar_proof(),
            cancelled,
        )
        .map_err(|cause| {
            prism_err(format!("wrapped cylinder {kind:?}: {cause}")).for_feature(feature)
        })?;
    let detached = committed.export_native().map_err(|cause| {
        prism_err(format!("wrapped cylinder {kind:?} export: {cause}")).for_feature(feature)
    })?;
    Ok(detached.body)
}

fn certified_planar_proof() -> PlanarProofVersion {
    PlanarProofVersion::GeometricCompositeV6 {
        max_components: 64,
        max_total_subintervals: 65_536,
    }
}

/// Shift developed arc-length coordinates by `+R * seam_angle` when `chart_origin != 0.0` so
/// `0 + s'/R == seam_angle + s/R`, reproducing `chart_origin == 0.0` bit-for-bit without shifting.
fn normalize_certified_request(request: &WrappedNormalRequest) -> WrappedNormalRequest {
    let mut normalized = request.clone();
    normalized.options.volume = WrappedVolumePolicy::Report;
    if normalized.support.chart_origin != 0.0 {
        let delta_s = normalized.support.radius * normalized.support.chart_origin;
        shift_profile_arc_length(&mut normalized.profile, delta_s);
        normalized.support.chart_origin = 0.0;
    }
    normalized
}

fn shift_profile_arc_length(profile: &mut SketchProfile, delta_s: f64) {
    for vertex in &mut profile.vertices {
        vertex.point[0] += delta_s;
    }
    for curve in &mut profile.curves {
        shift_curve_arc_length(curve, delta_s);
    }
}

fn shift_curve_arc_length(curve: &mut ProfileCurve, delta_s: f64) {
    match curve {
        ProfileCurve::Line { .. } => {}
        ProfileCurve::Arc { center, .. }
        | ProfileCurve::Circle { center, .. }
        | ProfileCurve::Ellipse { center, .. }
        | ProfileCurve::EllipticArc { center, .. } => center[0] += delta_s,
        ProfileCurve::Spline { poles, .. } => {
            for pole in poles {
                pole[0] += delta_s;
            }
        }
    }
}

fn collect_tool_faces(
    committed: &CertifiedCylinderFeatureResult,
    detached: &DetachedCylinderFeature,
) -> Result<Shape, String> {
    let builder = Builder;
    let mut compound = Compound::default();
    builder.make_compound(&mut compound);
    let mut result = compound.to_shape().clone();
    let mut added = 0usize;
    for (body_ref, parents) in &committed.history().images {
        let Some(shape) = tool_face_shape(detached, body_ref, parents) else {
            continue;
        };
        builder
            .add(&mut result, shape)
            .map_err(|cause| format!("compound add: {cause}"))?;
        added += 1;
    }
    Ok(if added == 0 {
        detached.body.clone()
    } else {
        result
    })
}

fn tool_face_shape<'a>(
    detached: &'a DetachedCylinderFeature,
    body_ref: &martensite_tksketch::surface_sketch::CylinderBodyRef,
    parents: &[martensite_tksketch::surface_sketch::CylinderFeatureParent],
) -> Option<&'a Shape> {
    let from_tool = parents
        .iter()
        .any(|p| matches!(p.source, CylinderFeatureSource::Tool(_)));
    if !from_tool {
        return None;
    }
    detached
        .entities
        .get(body_ref)
        .filter(|shape| topods::face(shape).is_ok())
}

fn prism_err(message: String) -> EvaluationFailure {
    EvaluationPhase::Prism.refused(
        EvaluationFailureKind::Kernel,
        EvaluationEntity::Body,
        message,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use martensite_tkbo::profile_extrusion::{
        PlanarProofWorkLimit, ProfileCurveId, ProfilePlane, ProfileVertex, ProfileVertexId,
    };
    use martensite_tksketch::surface_sketch::{NormalSense, WrappedNormalOptions};

    fn sample_request(chart_origin: f64) -> WrappedNormalRequest {
        WrappedNormalRequest {
            profile: SketchProfile {
                plane: ProfilePlane::world_xy(),
                vertices: vec![ProfileVertex {
                    id: ProfileVertexId(1),
                    point: [1.5, 5.0],
                }],
                curves: vec![ProfileCurve::Circle {
                    id: ProfileCurveId(1),
                    center: [2.0, 6.0],
                    radius: 0.5,
                }],
            },
            selections: Vec::new(),
            support: CylinderSupport {
                origin: [0.0, 0.0, 0.0],
                axis: [0.0, 0.0, 1.0],
                radial: [1.0, 0.0, 0.0],
                radius: 10.0,
                chart_origin,
                normal: NormalSense::Outward,
            },
            depths: [0.0, 2.0],
            options: WrappedNormalOptions {
                spatial_error: crate::tolerances::PLANARITY_SEW_TOL,
                planar_work: PlanarProofWorkLimit::CurrentDefault,
                maximum_fit_level: 8,
                volume: WrappedVolumePolicy::Refuse(crate::tolerances::SWEEP_ANGULAR_TOL),
            },
        }
    }

    #[test]
    fn normalize_preserves_zero_seam_bit_for_bit_and_shifts_nonzero_seam() {
        let zero = sample_request(0.0);
        let norm_zero = normalize_certified_request(&zero);
        assert_eq!(
            norm_zero.profile.vertices[0].point[0].to_bits(),
            1.5_f64.to_bits()
        );
        assert_eq!(norm_zero.support.chart_origin, 0.0);

        let shifted = normalize_certified_request(&sample_request(0.25));
        assert_eq!(shifted.support.chart_origin, 0.0);
        assert!(
            (shifted.profile.vertices[0].point[0] - 4.0).abs()
                < crate::tolerances::STRICT_GEOMETRIC_TOL
        );
    }
}
