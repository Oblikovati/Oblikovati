// SPDX-License-Identifier: GPL-2.0-only
//! Direct in-place single-CV editing for authored `SurfacingOperation::Curve3D` features
//! (`CvCurve`, `EditPointCurve`, `BlendCurve`) via `Edit CVs` (UI-COMPARE §2, #4249, #4250).

use super::tools::PickedSurfacingInput;
use oblikovati_model::feature::FeatureId;
use oblikovati_model::feature::part::PartFeatureDefinition;
use oblikovati_model::feature::surfacing_feature::{
    SurfacingCurveKind, SurfacingFeatureDefinition, SurfacingGeometryRef, SurfacingInputRefs,
    SurfacingOperation,
};
use oblikovati_model::history::DocumentSnapshot;
use oblikovati_model::surfacing::NurbsCurve3D;

/// Resolved authored `Curve3D` feature target for direct single-CV editing.
pub(super) struct CurveCvEditTarget {
    pub feature_id: FeatureId,
    pub feature_name: String,
    pub kind: SurfacingCurveKind,
    pub curve: NurbsCurve3D,
    pub input_refs: SurfacingInputRefs,
}

/// Mutate a single CV `cv_index` of `curve` by `delta` (`[dx, dy, dz]` in cm), preserving
/// degree, CV count, weights, and knots exactly.
pub(super) fn apply_direct_curve_cv_delta(
    curve: &mut NurbsCurve3D,
    cv_index: usize,
    delta: [f64; 3],
) -> Result<(), String> {
    if !delta.iter().all(|v| v.is_finite()) {
        return Err(format!(
            "edit curve CV: displacement {delta:?} must be finite"
        ));
    }
    let Some(cv) = curve.control_points.get_mut(cv_index) else {
        return Err(format!(
            "edit curve CV: index {cv_index} out of range 0..{}",
            curve.control_points.len()
        ));
    };
    cv[0] += delta[0];
    cv[1] += delta[1];
    cv[2] += delta[2];
    Ok(())
}

/// Build an updated `SurfacingFeatureDefinition` for an in-place single-CV curve edit.
pub(super) fn build_edited_curve_definition(
    target: &CurveCvEditTarget,
    cv_index: usize,
    delta: [f64; 3],
) -> Result<SurfacingFeatureDefinition, String> {
    let mut updated = target.curve.clone();
    apply_direct_curve_cv_delta(&mut updated, cv_index, delta)?;
    SurfacingFeatureDefinition::new_with_refs(
        SurfacingOperation::Curve3D {
            kind: target.kind,
            curve: updated,
        },
        target.input_refs.clone(),
    )
}

/// Look up an authored `Curve3D` feature from a `ModelEdge` pick reference.
pub(super) fn resolve_picked_curve3d_target(
    snapshot: &DocumentSnapshot,
    picked: &[PickedSurfacingInput],
) -> Option<CurveCvEditTarget> {
    for input in picked {
        let SurfacingGeometryRef::ModelEdge {
            feature,
            feature_id,
            ..
        } = input
        else {
            continue;
        };
        if let Some(target) = lookup_curve3d_feature(snapshot, *feature_id, Some(feature.as_str()))
        {
            return Some(target);
        }
    }
    None
}

/// Look up an authored `Curve3D` feature by browser selection or fallback when no surface exists.
pub(super) fn find_curve3d_edit_target(
    snapshot: &DocumentSnapshot,
    picked: &[PickedSurfacingInput],
    selected: Option<FeatureId>,
    allow_fallback: bool,
) -> Option<CurveCvEditTarget> {
    if let Some(target) = resolve_picked_curve3d_target(snapshot, picked) {
        return Some(target);
    }
    if let Some(sel_id) = selected
        && let Some(target) = lookup_curve3d_feature(snapshot, Some(sel_id), None)
    {
        return Some(target);
    }
    if !allow_fallback {
        return None;
    }
    snapshot
        .work_geometry
        .features()
        .iter()
        .rev()
        .find_map(|f| {
            if f.suppressed() {
                return None;
            }
            extract_curve3d_target(f)
        })
}

fn lookup_curve3d_feature(
    snapshot: &DocumentSnapshot,
    feature_id: Option<FeatureId>,
    name: Option<&str>,
) -> Option<CurveCvEditTarget> {
    let record = snapshot.work_geometry.features().iter().find(|f| {
        if f.suppressed() {
            return false;
        }
        if let Some(fid) = feature_id {
            f.id() == fid
        } else if let Some(n) = name {
            f.name() == n
        } else {
            false
        }
    })?;
    extract_curve3d_target(record)
}

fn extract_curve3d_target(
    record: &oblikovati_model::feature::AuthoredFeature<PartFeatureDefinition>,
) -> Option<CurveCvEditTarget> {
    let PartFeatureDefinition::Surfacing(def) = record.definition() else {
        return None;
    };
    let SurfacingOperation::Curve3D { kind, curve } = def.operation() else {
        return None;
    };
    Some(CurveCvEditTarget {
        feature_id: record.id(),
        feature_name: record.name().to_string(),
        kind: *kind,
        curve: curve.clone(),
        input_refs: def.input_refs().clone(),
    })
}
