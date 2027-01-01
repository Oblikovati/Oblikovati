// SPDX-License-Identifier: GPL-2.0-only
//! Dispatch table and definition-to-kind classification for all [`PartFeatureKind`] slices.

use crate::{
    feature::{
        part::PartFeatureDefinition, work_axis::WorkAxisConstruction,
        work_plane::WorkPlaneExtendedDefinition, work_point::WorkPointConstruction,
    },
    features::{
        PartFeatureKind, bend_part, chamfer, circular_pattern, coil, combine, copy_object, decal,
        delete_body, delete_face, direct_edit, draft, emboss, extrude, fillet, finish,
        fit_mesh_face, hole, imate, loft, mark, mirror, move_body, rectangular_pattern,
        repair_body, replace_face, revolve, rib, sculpt, shell, simplify, sketch_driven_pattern,
        slot, source_files,
        spec::PartSliceSpec,
        split,
        surfacing_slices::{
            self, NETWORK_SURFACE_SPEC, attach, break_join, contour,
            curve_edit::{EDIT_CURVE_SPEC, REBUILD_CURVE_SPEC},
            curve_fillet, curve_surface, detach, freeform_bridge, freeform_edits, freeform_face,
            freeform_mirror, freeform_round, freeform_thicken, keypoint_curve,
            object_copy::{OBJECT_COPY_SPEC, OBJECT_MIRROR_SPEC},
            object_scale::{AXIS_SCALE_SPEC, ROTATIONAL_SCALE_SPEC},
            place_tool, planarize, project_curve,
            reverse_uv::REVERSE_UV_SPEC,
            subdiv_revolve, subdiv_tools, surface_curve, surface_primitive, surface_repair,
            symmetric_fillet::SYMMETRIC_FILLET_SPEC,
            symmetry_align::SYMMETRY_ALIGN_SPEC,
            zero_transforms::ZERO_TRANSFORMS_SPEC,
        },
        sweep, thicken_offset, thread, ucs, unwrap, work_axis, work_plane, work_point,
    },
};

pub(super) const fn solid_kind_from_def(def: &PartFeatureDefinition) -> Option<PartFeatureKind> {
    match sketch_solid_kind(def) {
        None => dressup_and_pattern_kind(def),
        found => found,
    }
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
        D::SketchDrivenPattern(_) => Some(PartFeatureKind::SketchDrivenPattern),
        _ => utility_feature_kind(def),
    }
}

const fn utility_feature_kind(def: &PartFeatureDefinition) -> Option<PartFeatureKind> {
    use PartFeatureDefinition as D;
    match def {
        D::Thread(_) => Some(PartFeatureKind::Thread),
        D::Slot(_) => Some(PartFeatureKind::Slot),
        D::Finish(_) => Some(PartFeatureKind::Finish),
        D::Mark(_) => Some(PartFeatureKind::Mark),
        D::BendPart(_) => Some(PartFeatureKind::BendPart),
        D::Ucs(_) => Some(PartFeatureKind::Ucs),
        D::IMate(_) => Some(PartFeatureKind::IMate),
        D::Simplify(_) => Some(PartFeatureKind::Simplify),
        D::RepairBodies(_) => Some(PartFeatureKind::RepairBodies),
        D::ZeroTransforms(_) => Some(PartFeatureKind::ZeroTransforms),
        D::FitMeshFace(_) => Some(PartFeatureKind::FitMeshFace),
        D::CopyObject(_) => Some(PartFeatureKind::CopyObject),
        D::DerivedPart(_) => Some(PartFeatureKind::DerivedPart),
        D::SketchDecal(_) => Some(PartFeatureKind::Decal),
        _ => None,
    }
}

pub(super) fn datum_kind_from_def(def: &PartFeatureDefinition) -> Option<PartFeatureKind> {
    use PartFeatureDefinition as D;
    match def {
        D::Fixed(_) | D::Offset { .. } => Some(PartFeatureKind::WorkPlaneOffset),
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
        D::WorkAxis(axis) => linked_axis_kind(axis),
        D::WorkPoint(point) => linked_point_kind(point.construction()),
        D::WorkPlaneExtended(plane) => linked_plane_kind(plane),
        _ => None,
    }
}

/// An item of a coordinate system has no panel: the coordinate system itself moves it.
fn linked_axis_kind(axis: &WorkAxisConstruction) -> Option<PartFeatureKind> {
    match axis {
        WorkAxisConstruction::OfUcs { .. } => None,
        WorkAxisConstruction::Located { .. } => Some(PartFeatureKind::WorkAxisLine),
        WorkAxisConstruction::TwoPoints(_) => Some(PartFeatureKind::WorkAxisThroughPoints),
        _ => Some(PartFeatureKind::WorkAxisFromGeometry),
    }
}

fn linked_point_kind(point: &WorkPointConstruction) -> Option<PartFeatureKind> {
    use WorkPointConstruction as P;
    match point {
        P::OnVertex(_)
        | P::LoopCenter(_)
        | P::MidpointOfEdge(_)
        | P::FaceCenter(_)
        | P::Centroid(_)
        | P::OnCloud(_) => Some(PartFeatureKind::WorkPointAtReference),
        P::TwoLines { .. }
        | P::PlaneAndLine { .. }
        | P::ThreePlanes(_)
        | P::CurveAndEntity { .. } => Some(PartFeatureKind::WorkPointIntersection),
        P::Grounded(_) | P::OfUcs(_) => None,
    }
}

fn linked_plane_kind(plane: &WorkPlaneExtendedDefinition) -> Option<PartFeatureKind> {
    use WorkPlaneExtendedDefinition as P;
    match plane {
        P::MidplaneTwoPlanes { .. } | P::MidplaneOfTorus { .. } => {
            Some(PartFeatureKind::WorkPlaneMidplane)
        }
        P::OfUcs { .. } => None,
        P::ThreePoints { .. } => Some(PartFeatureKind::WorkPlaneThroughThreePoints),
        P::ParallelThroughPoint { .. } => Some(PartFeatureKind::WorkPlaneParallelThroughPoint),
        P::LineAndPoint { .. } => Some(PartFeatureKind::WorkPlaneLineThroughPoint),
        P::AngleToPlaneAroundEdge { .. } => Some(PartFeatureKind::WorkPlaneAtAngleAboutAxis),
        P::TangentThroughEdge { .. }
        | P::TangentThroughPoint { .. }
        | P::TangentParallelToPlane { .. } => Some(PartFeatureKind::WorkPlaneTangent),
        P::TwoCoplanarEdges { .. } => Some(PartFeatureKind::WorkPlaneTwoEdges),
        P::NormalToEdgeAtPoint { .. }
        | P::NormalToAxisThroughPoint { .. }
        | P::NormalToCurveAtPoint { .. } => Some(PartFeatureKind::WorkPlaneNormalToEdge),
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
        PartFeatureKind::WorkPlaneMidplane,
        &work_plane::linked::MIDPLANE_SPEC,
    ),
    (
        PartFeatureKind::WorkPlaneTangent,
        &work_plane::linked::TANGENT_SPEC,
    ),
    (
        PartFeatureKind::WorkPlaneTwoEdges,
        &work_plane::edges::TWO_EDGES_SPEC,
    ),
    (
        PartFeatureKind::WorkPlaneNormalToEdge,
        &work_plane::edges::NORMAL_SPEC,
    ),
    (
        PartFeatureKind::WorkAxisFromGeometry,
        &work_axis::linked::SPEC,
    ),
    (
        PartFeatureKind::WorkPointIntersection,
        &work_point::linked::INTERSECTION_SPEC,
    ),
    (
        PartFeatureKind::BoundaryPatch,
        &surfacing_slices::BOUNDARY_PATCH_SPEC,
    ),
    (
        PartFeatureKind::RuledSurface,
        &surfacing_slices::RULED_SURFACE_SPEC,
    ),
    (PartFeatureKind::NetworkSurface, &NETWORK_SURFACE_SPEC),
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
    (PartFeatureKind::Thread, &thread::SPEC),
    (PartFeatureKind::Slot, &slot::SPEC),
    (PartFeatureKind::Finish, &finish::SPEC),
    (PartFeatureKind::Mark, &mark::SPEC),
    (PartFeatureKind::BendPart, &bend_part::SPEC),
    (
        PartFeatureKind::SketchDrivenPattern,
        &sketch_driven_pattern::SPEC,
    ),
    (PartFeatureKind::Ucs, &ucs::SPEC),
    (PartFeatureKind::IMate, &imate::SPEC),
    (PartFeatureKind::Simplify, &simplify::SPEC),
    (PartFeatureKind::RepairBodies, &repair_body::SPEC),
    (PartFeatureKind::FitMeshFace, &fit_mesh_face::SPEC),
    (PartFeatureKind::CopyObject, &copy_object::SPEC),
    (
        PartFeatureKind::DerivedPart,
        &source_files::derive_panel::SPEC,
    ),
    (
        PartFeatureKind::FreeformCylinder,
        &freeform_round::CYLINDER_SPEC,
    ),
    (
        PartFeatureKind::FreeformSphere,
        &freeform_round::SPHERE_SPEC,
    ),
    (PartFeatureKind::FreeformTorus, &freeform_round::TORUS_SPEC),
    (PartFeatureKind::RailSurface, &curve_surface::RAIL_SPEC),
    (PartFeatureKind::SquareSurface, &curve_surface::SQUARE_SPEC),
    (
        PartFeatureKind::RevolvedSurface,
        &curve_surface::REVOLVE_SPEC,
    ),
    (
        PartFeatureKind::SurfacePrimitive,
        &surface_primitive::PRIMITIVE_SPEC,
    ),
    (PartFeatureKind::EditCurve, &EDIT_CURVE_SPEC),
    (
        PartFeatureKind::KeypointCurve,
        &keypoint_curve::KEYPOINT_CURVE_SPEC,
    ),
    (PartFeatureKind::UntrimSurface, &surface_repair::UNTRIM_SPEC),
    (PartFeatureKind::EditMesh, &surface_repair::EDIT_MESH_SPEC),
    (PartFeatureKind::FreeformFace, &freeform_face::FACE_SPEC),
    (
        PartFeatureKind::FreeformConvert,
        &freeform_face::CONVERT_SPEC,
    ),
    (PartFeatureKind::Decal, &decal::SPEC),
    (PartFeatureKind::PlanarizeCurve, &planarize::PLANARIZE_SPEC),
    (
        PartFeatureKind::ProjectCurve,
        &project_curve::PROJECT_CURVE_SPEC,
    ),
    (
        PartFeatureKind::CurveFillet,
        &curve_fillet::CURVE_FILLET_SPEC,
    ),
    (
        PartFeatureKind::SubdivRevolve,
        &subdiv_revolve::SUBDIV_REVOLVE_SPEC,
    ),
    (PartFeatureKind::Detach, &detach::DETACH_SPEC),
    (
        PartFeatureKind::FreeformThicken,
        &freeform_thicken::FREEFORM_THICKEN_SPEC,
    ),
    (
        PartFeatureKind::FreeformBridge,
        &freeform_bridge::FREEFORM_BRIDGE_SPEC,
    ),
    (
        PartFeatureKind::FreeformMirror,
        &freeform_mirror::FREEFORM_MIRROR_SPEC,
    ),
    (
        PartFeatureKind::FreeformInsertEdge,
        &freeform_edits::insert_edge::SPEC,
    ),
    (
        PartFeatureKind::FreeformSubdivide,
        &freeform_edits::divide_faces::SPEC,
    ),
    (
        PartFeatureKind::FreeformWeldVertices,
        &freeform_edits::weld_vertices::SPEC,
    ),
    (
        PartFeatureKind::FreeformMakeUniform,
        &freeform_edits::make_uniform::SPEC,
    ),
    (PartFeatureKind::Attach, &attach::ATTACH_SPEC),
    (
        PartFeatureKind::WorkPlaneFromGeometry,
        &work_plane::general::SPEC,
    ),
    (
        PartFeatureKind::WorkPointFromGeometry,
        &work_point::general::SPEC,
    ),
    (PartFeatureKind::ContourSections, &contour::CONTOUR_SPEC),
    (
        PartFeatureKind::CurveOnSurface,
        &surface_curve::SURFACE_CURVE_SPEC,
    ),
    (PartFeatureKind::SymmetricFillet, &SYMMETRIC_FILLET_SPEC),
    (PartFeatureKind::ReverseSurfaceUv, &REVERSE_UV_SPEC),
    (PartFeatureKind::SymmetryPlaneAlign, &SYMMETRY_ALIGN_SPEC),
    (PartFeatureKind::ZeroTransforms, &ZERO_TRANSFORMS_SPEC),
    (PartFeatureKind::ObjectCopy, &OBJECT_COPY_SPEC),
    (PartFeatureKind::ObjectMirror, &OBJECT_MIRROR_SPEC),
    (PartFeatureKind::RebuildCurve, &REBUILD_CURVE_SPEC),
    (PartFeatureKind::AxisScale, &AXIS_SCALE_SPEC),
    (PartFeatureKind::RotationalScale, &ROTATIONAL_SCALE_SPEC),
    (PartFeatureKind::BreakJoin, &break_join::BREAK_JOIN_SPEC),
    (PartFeatureKind::EditSubdiv, &subdiv_tools::SPEC),
    (PartFeatureKind::PlaceTool, &place_tool::SPEC),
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
        return doc.replace_feature(id, recipe.clone()).map(|_| ());
    }
    let name = format!("{} {}", kind.label(), doc.features().features().len() + 1);
    doc.append_feature(&name, recipe.clone()).map(|_| ())
}
