// SPDX-License-Identifier: GPL-2.0-only
//! Compile-time exhaustive dispatch table and definition-to-kind classification for all 60
//! [`PartFeatureKind`] vertical slices.

use crate::{
    feature::part::PartFeatureDefinition,
    features::{
        PartFeatureKind, chamfer, circular_pattern, coil, combine, delete_body, delete_face,
        direct_edit, draft, emboss, extrude, fillet, hole, loft, mirror, move_body,
        rectangular_pattern, replace_face, revolve, rib, sculpt, shell, spec::PartSliceSpec, split,
        surfacing_slices, sweep, thicken_offset, unwrap, work_axis, work_plane, work_point,
    },
};
use oblikovati_api::wire::featureargs;

pub(super) const fn solid_kind_from_def(def: &PartFeatureDefinition) -> Option<PartFeatureKind> {
    if let Some(k) = sketch_solid_kind(def) {
        return Some(k);
    }
    dressup_and_pattern_kind(def)
}

const fn sketch_solid_kind(def: &PartFeatureDefinition) -> Option<PartFeatureKind> {
    use PartFeatureDefinition as D;
    match def {
        D::SketchPrism(_) => Some(PartFeatureKind::Extrude),
        D::SketchRevolve(_) => Some(PartFeatureKind::Revolve),
        D::SketchSweep(_) => Some(PartFeatureKind::Sweep),
        D::SketchLoft(_) => Some(PartFeatureKind::Loft),
        D::SketchCoil(_) => Some(PartFeatureKind::Coil),
        D::SketchEmboss(_) => Some(PartFeatureKind::Emboss),
        D::SketchRib(_) => Some(PartFeatureKind::Rib),
        D::Unwrap(_) => Some(PartFeatureKind::Unwrap),
        D::Fillet(_) => Some(PartFeatureKind::Fillet),
        D::Chamfer(_) => Some(PartFeatureKind::Chamfer),
        D::Draft(_) => Some(PartFeatureKind::Draft),
        D::Hole(_) => Some(PartFeatureKind::Hole),
        D::Shell(_) => Some(PartFeatureKind::Shell),
        D::ThickenOffset(_) => Some(PartFeatureKind::ThickenOffset),
        _ => None,
    }
}

const fn dressup_and_pattern_kind(def: &PartFeatureDefinition) -> Option<PartFeatureKind> {
    use PartFeatureDefinition as D;
    match def {
        D::Combine(_) => Some(PartFeatureKind::Combine),
        D::Split(_) => Some(PartFeatureKind::Split),
        D::DirectEdit(_) => Some(PartFeatureKind::DirectEdit),
        D::DeleteFace(_) => Some(PartFeatureKind::DeleteFace),
        D::ReplaceFace(_) => Some(PartFeatureKind::ReplaceFace),
        D::Sculpt(_) => Some(PartFeatureKind::Sculpt),
        D::MoveBody(_) => Some(PartFeatureKind::MoveBody),
        D::DeleteBody(_) => Some(PartFeatureKind::DeleteBody),
        D::RectangularPattern(_) => Some(PartFeatureKind::RectangularPattern),
        D::CircularPattern(_) => Some(PartFeatureKind::CircularPattern),
        D::Mirror(_) => Some(PartFeatureKind::Mirror),
        _ => None,
    }
}

pub(super) const fn datum_kind_from_def(def: &PartFeatureDefinition) -> Option<PartFeatureKind> {
    use PartFeatureDefinition as D;
    match def {
        D::Offset { .. } => Some(PartFeatureKind::WorkPlaneOffset),
        D::ParallelThroughPoint(_) => Some(PartFeatureKind::WorkPlaneParallelThroughPoint),
        D::ThroughThreePoints(_) => Some(PartFeatureKind::WorkPlaneThroughThreePoints),
        D::LineThroughPoint(_) => Some(PartFeatureKind::WorkPlaneLineThroughPoint),
        D::NormalToAxis(_) => Some(PartFeatureKind::WorkPlaneNormalToAxis),
        D::AtAngleAboutAxis(_) => Some(PartFeatureKind::WorkPlaneAtAngleAboutAxis),
        D::ThroughTwoAxes(_) => Some(PartFeatureKind::WorkPlaneThroughTwoAxes),
        D::Axis(_) => Some(PartFeatureKind::WorkAxisLine),
        D::AxisThroughPoints(_) => Some(PartFeatureKind::WorkAxisThroughPoints),
        D::Point(_) => Some(PartFeatureKind::WorkPointCoordinates),
        D::PointAtReference(_) => Some(PartFeatureKind::WorkPointAtReference),
        _ => None,
    }
}

const ALL_SPECS: [(PartFeatureKind, &PartSliceSpec); PartFeatureKind::ALL.len()] = [
    (PartFeatureKind::Extrude, &extrude::SPEC),
    (PartFeatureKind::Revolve, &revolve::SPEC),
    (PartFeatureKind::Sweep, &sweep::SPEC),
    (PartFeatureKind::Loft, &loft::SPEC),
    (PartFeatureKind::Fillet, &fillet::SPEC),
    (PartFeatureKind::Chamfer, &chamfer::SPEC),
    (PartFeatureKind::Draft, &draft::SPEC),
    (PartFeatureKind::Hole, &hole::SPEC),
    (PartFeatureKind::Shell, &shell::SPEC),
    (PartFeatureKind::ThickenOffset, &thicken_offset::SPEC),
    (PartFeatureKind::Combine, &combine::SPEC),
    (PartFeatureKind::Split, &split::SPEC),
    (PartFeatureKind::DirectEdit, &direct_edit::SPEC),
    (PartFeatureKind::DeleteFace, &delete_face::SPEC),
    (PartFeatureKind::ReplaceFace, &replace_face::SPEC),
    (PartFeatureKind::Sculpt, &sculpt::SPEC),
    (PartFeatureKind::MoveBody, &move_body::SPEC),
    (PartFeatureKind::DeleteBody, &delete_body::SPEC),
    (
        PartFeatureKind::RectangularPattern,
        &rectangular_pattern::SPEC,
    ),
    (PartFeatureKind::CircularPattern, &circular_pattern::SPEC),
    (PartFeatureKind::Mirror, &mirror::SPEC),
    (PartFeatureKind::WorkPlaneOffset, &work_plane::OFFSET_SPEC),
    (
        PartFeatureKind::WorkPlaneParallelThroughPoint,
        &work_plane::PARALLEL_SPEC,
    ),
    (
        PartFeatureKind::WorkPlaneThroughThreePoints,
        &work_plane::THREE_POINTS_SPEC,
    ),
    (
        PartFeatureKind::WorkPlaneLineThroughPoint,
        &work_plane::LINE_POINT_SPEC,
    ),
    (
        PartFeatureKind::WorkPlaneNormalToAxis,
        &work_plane::NORMAL_AXIS_SPEC,
    ),
    (
        PartFeatureKind::WorkPlaneAtAngleAboutAxis,
        &work_plane::ANGLE_AXIS_SPEC,
    ),
    (
        PartFeatureKind::WorkPlaneThroughTwoAxes,
        &work_plane::TWO_AXES_SPEC,
    ),
    (PartFeatureKind::WorkAxisLine, &work_axis::LINE_SPEC),
    (
        PartFeatureKind::WorkAxisThroughPoints,
        &work_axis::THROUGH_POINTS_SPEC,
    ),
    (
        PartFeatureKind::WorkPointCoordinates,
        &work_point::COORDINATES_SPEC,
    ),
    (
        PartFeatureKind::WorkPointAtReference,
        &work_point::AT_REFERENCE_SPEC,
    ),
    (
        PartFeatureKind::BoundaryPatch,
        &surfacing_slices::BOUNDARY_PATCH_SPEC,
    ),
    (
        PartFeatureKind::RuledSurface,
        &surfacing_slices::RULED_SURFACE_SPEC,
    ),
    (
        PartFeatureKind::NetworkSurface,
        &surfacing_slices::NETWORK_SURFACE_SPEC,
    ),
    (
        PartFeatureKind::FillSurface,
        &surfacing_slices::FILL_SURFACE_SPEC,
    ),
    (
        PartFeatureKind::FitSurface,
        &surfacing_slices::FIT_SURFACE_SPEC,
    ),
    (
        PartFeatureKind::BridgeSurface,
        &surfacing_slices::BRIDGE_SURFACE_SPEC,
    ),
    (
        PartFeatureKind::SurfaceOffset,
        &surfacing_slices::SURFACE_OFFSET_SPEC,
    ),
    (
        PartFeatureKind::SurfaceFillet,
        &surfacing_slices::SURFACE_FILLET_SPEC,
    ),
    (PartFeatureKind::Trim, &surfacing_slices::TRIM_SPEC),
    (PartFeatureKind::Extend, &surfacing_slices::EXTEND_SPEC),
    (
        PartFeatureKind::AlignSurface,
        &surfacing_slices::ALIGN_SURFACE_SPEC,
    ),
    (
        PartFeatureKind::RebuildSurface,
        &surfacing_slices::REBUILD_SURFACE_SPEC,
    ),
    (
        PartFeatureKind::FairSurface,
        &surfacing_slices::FAIR_SURFACE_SPEC,
    ),
    (PartFeatureKind::CvCurve, &surfacing_slices::CV_CURVE_SPEC),
    (
        PartFeatureKind::EditPointCurve,
        &surfacing_slices::EDIT_POINT_CURVE_SPEC,
    ),
    (
        PartFeatureKind::BlendCurve,
        &surfacing_slices::BLEND_CURVE_SPEC,
    ),
    (PartFeatureKind::CvSculpt, &surfacing_slices::CV_SCULPT_SPEC),
    (PartFeatureKind::Deform, &surfacing_slices::DEFORM_SPEC),
    (
        PartFeatureKind::FreeformBox,
        &surfacing_slices::FREEFORM_BOX_SPEC,
    ),
    (
        PartFeatureKind::FreeformPlane,
        &surfacing_slices::FREEFORM_PLANE_SPEC,
    ),
    (
        PartFeatureKind::FreeformQuadBall,
        &surfacing_slices::FREEFORM_QUAD_BALL_SPEC,
    ),
    (
        PartFeatureKind::ConvertToBaseFeature,
        &surfacing_slices::CONVERT_TO_BASE_SPEC,
    ),
    (PartFeatureKind::Mesh, &surfacing_slices::MESH_SPEC),
    (PartFeatureKind::Stitch, &surfacing_slices::STITCH_SPEC),
    (PartFeatureKind::Coil, &coil::SPEC),
    (PartFeatureKind::Emboss, &emboss::SPEC),
    (PartFeatureKind::Rib, &rib::SPEC),
    (PartFeatureKind::Unwrap, &unwrap::SPEC),
];

const _: () = {
    let mut i = 0;
    while i < ALL_SPECS.len() {
        assert!(ALL_SPECS[i].0 as usize == i);
        i += 1;
    }
};

/// Exhaustive compile-time dispatch covering 100% of `PartFeatureKind` variants (zero wildcards).
pub(crate) const fn spec_for(kind: PartFeatureKind) -> &'static PartSliceSpec {
    ALL_SPECS[kind as usize].1
}

const ALL_WIRE_KINDS: [(PartFeatureKind, &str); PartFeatureKind::ALL.len()] = [
    (PartFeatureKind::Extrude, featureargs::KIND_EXTRUDE),
    (PartFeatureKind::Revolve, featureargs::KIND_REVOLVE),
    (PartFeatureKind::Sweep, featureargs::KIND_SWEEP),
    (PartFeatureKind::Loft, featureargs::KIND_LOFT),
    (PartFeatureKind::Fillet, featureargs::KIND_FILLET),
    (PartFeatureKind::Chamfer, featureargs::KIND_CHAMFER),
    (PartFeatureKind::Draft, featureargs::KIND_DRAFT),
    (PartFeatureKind::Hole, featureargs::KIND_HOLE),
    (PartFeatureKind::Shell, featureargs::KIND_SHELL),
    (PartFeatureKind::ThickenOffset, featureargs::KIND_THICKEN),
    (PartFeatureKind::Combine, featureargs::KIND_COMBINE),
    (PartFeatureKind::Split, featureargs::KIND_SPLIT),
    (PartFeatureKind::DirectEdit, featureargs::KIND_DIRECT_EDIT),
    (PartFeatureKind::DeleteFace, featureargs::KIND_DELETE_FACE),
    (PartFeatureKind::ReplaceFace, featureargs::KIND_REPLACE_FACE),
    (PartFeatureKind::Sculpt, featureargs::KIND_SCULPT),
    (PartFeatureKind::MoveBody, featureargs::KIND_MOVE_BODY),
    (PartFeatureKind::DeleteBody, "deleteBody"),
    (
        PartFeatureKind::RectangularPattern,
        featureargs::KIND_PATTERN_RECTANGULAR,
    ),
    (
        PartFeatureKind::CircularPattern,
        featureargs::KIND_PATTERN_CIRCULAR,
    ),
    (PartFeatureKind::Mirror, featureargs::KIND_MIRROR),
    (PartFeatureKind::WorkPlaneOffset, "workPlaneOffset"),
    (
        PartFeatureKind::WorkPlaneParallelThroughPoint,
        "workPlaneParallelThroughPoint",
    ),
    (
        PartFeatureKind::WorkPlaneThroughThreePoints,
        "workPlaneThroughThreePoints",
    ),
    (
        PartFeatureKind::WorkPlaneLineThroughPoint,
        "workPlaneLineThroughPoint",
    ),
    (
        PartFeatureKind::WorkPlaneNormalToAxis,
        "workPlaneNormalToAxis",
    ),
    (
        PartFeatureKind::WorkPlaneAtAngleAboutAxis,
        "workPlaneAtAngleAboutAxis",
    ),
    (
        PartFeatureKind::WorkPlaneThroughTwoAxes,
        "workPlaneThroughTwoAxes",
    ),
    (PartFeatureKind::WorkAxisLine, "workAxisLine"),
    (
        PartFeatureKind::WorkAxisThroughPoints,
        "workAxisThroughPoints",
    ),
    (
        PartFeatureKind::WorkPointCoordinates,
        "workPointCoordinates",
    ),
    (
        PartFeatureKind::WorkPointAtReference,
        "workPointAtReference",
    ),
    (
        PartFeatureKind::BoundaryPatch,
        featureargs::KIND_BOUNDARY_PATCH,
    ),
    (
        PartFeatureKind::RuledSurface,
        featureargs::KIND_RULED_SURFACE,
    ),
    (
        PartFeatureKind::NetworkSurface,
        featureargs::KIND_NETWORK_SURFACE,
    ),
    (PartFeatureKind::FillSurface, featureargs::KIND_FILL_SURFACE),
    (PartFeatureKind::FitSurface, featureargs::KIND_FIT_SURFACE),
    (
        PartFeatureKind::BridgeSurface,
        featureargs::KIND_BRIDGE_SURFACE,
    ),
    (
        PartFeatureKind::SurfaceOffset,
        featureargs::KIND_SURFACE_OFFSET,
    ),
    (
        PartFeatureKind::SurfaceFillet,
        featureargs::KIND_SURFACE_FILLET,
    ),
    (PartFeatureKind::Trim, featureargs::KIND_TRIM),
    (PartFeatureKind::Extend, featureargs::KIND_EXTEND),
    (
        PartFeatureKind::AlignSurface,
        featureargs::KIND_ALIGN_SURFACE,
    ),
    (
        PartFeatureKind::RebuildSurface,
        featureargs::KIND_REBUILD_SURFACE,
    ),
    (PartFeatureKind::FairSurface, featureargs::KIND_FAIR_SURFACE),
    (PartFeatureKind::CvCurve, featureargs::KIND_CV_CURVE),
    (
        PartFeatureKind::EditPointCurve,
        featureargs::KIND_EDIT_POINT_CURVE,
    ),
    (PartFeatureKind::BlendCurve, featureargs::KIND_BLEND_CURVE),
    (PartFeatureKind::CvSculpt, featureargs::KIND_CV_SCULPT),
    (PartFeatureKind::Deform, featureargs::KIND_DEFORM),
    (PartFeatureKind::FreeformBox, featureargs::KIND_FREEFORM_BOX),
    (
        PartFeatureKind::FreeformPlane,
        featureargs::KIND_FREEFORM_PLANE,
    ),
    (
        PartFeatureKind::FreeformQuadBall,
        featureargs::KIND_FREEFORM_QUAD_BALL,
    ),
    (
        PartFeatureKind::ConvertToBaseFeature,
        featureargs::KIND_CONVERT_TO_BASE_FEATURE,
    ),
    (PartFeatureKind::Mesh, featureargs::KIND_MESH),
    (PartFeatureKind::Stitch, featureargs::KIND_STITCH),
    (PartFeatureKind::Coil, featureargs::KIND_COIL),
    (PartFeatureKind::Emboss, featureargs::KIND_EMBOSS),
    (PartFeatureKind::Rib, featureargs::KIND_RIB),
    (PartFeatureKind::Unwrap, featureargs::KIND_UNWRAP),
];

const _: () = {
    let mut i = 0;
    while i < ALL_WIRE_KINDS.len() {
        assert!(ALL_WIRE_KINDS[i].0 as usize == i);
        i += 1;
    }
};

/// Return the canonical `features.add` / `features.list` wire kind string for `kind`.
pub(crate) const fn wire_kind_for(kind: PartFeatureKind) -> &'static str {
    ALL_WIRE_KINDS[kind as usize].1
}

pub(crate) fn evaluate_part_slice(
    expected_kind: PartFeatureKind,
    feature_id: oblikovati_foundation::FeatureId,
    recipe: &PartFeatureDefinition,
    ctx: &mut (&mut crate::PartDocument, &mut crate::PartEvaluationService),
) -> Result<crate::EvaluatedPart, oblikovati_foundation::DomainError> {
    let actual_kind = PartFeatureKind::from_definition(recipe);
    if actual_kind != Some(expected_kind) {
        let detail = format!("got {actual_kind:?}; expected {expected_kind:?}");
        return Err(super::wire_helpers::wire_err("partFeature.kind", detail));
    }
    let (doc, eval) = ctx;
    let id = crate::feature::FeatureId(feature_id.raw());
    upsert_feature(doc, expected_kind, id, recipe)?;
    eval.evaluate(doc)
}

fn upsert_feature(
    doc: &mut crate::PartDocument,
    kind: PartFeatureKind,
    id: crate::feature::FeatureId,
    recipe: &PartFeatureDefinition,
) -> Result<(), oblikovati_foundation::DomainError> {
    if doc.features().get(id).is_ok() {
        doc.replace_feature(id, recipe.clone())?;
        return Ok(());
    }
    let name = format!("{} {}", kind.label(), doc.features().features().len() + 1);
    doc.append_feature(&name, recipe.clone())?;
    Ok(())
}
