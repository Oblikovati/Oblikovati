// SPDX-License-Identifier: GPL-2.0-only
//! The name that `features.add` and `features.list` have for each kind of feature.
use crate::features::{
    PartFeatureKind, copy_object, decal, finish, fit_mesh_face, imate, mark, repair_body, slot,
    source_files,
    surfacing_slices::{
        attach, curve_edit, curve_fillet, curve_surface, detach, freeform_bridge, freeform_edits,
        freeform_face, freeform_mirror, freeform_round, freeform_thicken, keypoint_curve,
        object_copy, object_scale, planarize, project_curve, subdiv_revolve, subdiv_tools,
        surface_primitive, surface_repair,
    },
    ucs,
};
use oblikovati_api::wire::featureargs;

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
    (PartFeatureKind::WorkPlaneMidplane, "workPlaneMidplane"),
    (PartFeatureKind::WorkPlaneTangent, "workPlaneTangent"),
    (PartFeatureKind::WorkPlaneTwoEdges, "workPlaneTwoEdges"),
    (
        PartFeatureKind::WorkPlaneNormalToEdge,
        "workPlaneNormalToEdge",
    ),
    (
        PartFeatureKind::WorkAxisFromGeometry,
        "workAxisFromGeometry",
    ),
    (
        PartFeatureKind::WorkPointIntersection,
        "workPointIntersection",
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
    (PartFeatureKind::Thread, featureargs::KIND_THREAD),
    (PartFeatureKind::Slot, slot::KIND_SLOT),
    (PartFeatureKind::Finish, finish::KIND_FINISH),
    (PartFeatureKind::Mark, mark::KIND_MARK),
    (PartFeatureKind::BendPart, featureargs::KIND_BEND_PART),
    (
        PartFeatureKind::SketchDrivenPattern,
        featureargs::KIND_PATTERN_SKETCH_DRIVEN,
    ),
    (PartFeatureKind::Ucs, ucs::KIND_UCS),
    (PartFeatureKind::IMate, imate::KIND_IMATE),
    (PartFeatureKind::Simplify, featureargs::KIND_SIMPLIFY),
    (
        PartFeatureKind::RepairBodies,
        repair_body::KIND_REPAIR_BODIES,
    ),
    (
        PartFeatureKind::FitMeshFace,
        fit_mesh_face::KIND_FIT_MESH_FACE,
    ),
    (PartFeatureKind::CopyObject, copy_object::KIND_COPY_OBJECT),
    (PartFeatureKind::DerivedPart, source_files::KIND_DERIVE),
    (
        PartFeatureKind::FreeformCylinder,
        freeform_round::KIND_CYLINDER,
    ),
    (PartFeatureKind::FreeformSphere, freeform_round::KIND_SPHERE),
    (PartFeatureKind::FreeformTorus, freeform_round::KIND_TORUS),
    (PartFeatureKind::RailSurface, curve_surface::KIND_RAIL),
    (PartFeatureKind::SquareSurface, curve_surface::KIND_SQUARE),
    (
        PartFeatureKind::RevolvedSurface,
        curve_surface::KIND_REVOLVE,
    ),
    (
        PartFeatureKind::SurfacePrimitive,
        surface_primitive::KIND_PRIMITIVE,
    ),
    (PartFeatureKind::EditCurve, curve_edit::KIND_EDIT_CURVE),
    (
        PartFeatureKind::KeypointCurve,
        keypoint_curve::KIND_KEYPOINT_CURVE,
    ),
    (PartFeatureKind::UntrimSurface, surface_repair::KIND_UNTRIM),
    (PartFeatureKind::EditMesh, surface_repair::KIND_EDIT_MESH),
    (PartFeatureKind::FreeformFace, freeform_face::KIND_FACE),
    (
        PartFeatureKind::FreeformConvert,
        freeform_face::KIND_CONVERT,
    ),
    (PartFeatureKind::Decal, decal::KIND_DECAL),
    (PartFeatureKind::PlanarizeCurve, planarize::KIND_PLANARIZE),
    (
        PartFeatureKind::ProjectCurve,
        project_curve::KIND_PROJECT_CURVE,
    ),
    (
        PartFeatureKind::CurveFillet,
        curve_fillet::KIND_CURVE_FILLET,
    ),
    (
        PartFeatureKind::SubdivRevolve,
        subdiv_revolve::KIND_SUBDIV_REVOLVE,
    ),
    (PartFeatureKind::Detach, detach::KIND_DETACH),
    (
        PartFeatureKind::FreeformThicken,
        freeform_thicken::KIND_FREEFORM_THICKEN,
    ),
    (
        PartFeatureKind::FreeformBridge,
        freeform_bridge::KIND_FREEFORM_BRIDGE,
    ),
    (
        PartFeatureKind::FreeformMirror,
        freeform_mirror::KIND_FREEFORM_MIRROR,
    ),
    (
        PartFeatureKind::FreeformInsertEdge,
        freeform_edits::insert_edge::KIND,
    ),
    (
        PartFeatureKind::FreeformSubdivide,
        freeform_edits::divide_faces::KIND,
    ),
    (
        PartFeatureKind::FreeformWeldVertices,
        freeform_edits::weld_vertices::KIND,
    ),
    (
        PartFeatureKind::FreeformMakeUniform,
        freeform_edits::make_uniform::KIND,
    ),
    (PartFeatureKind::Attach, attach::KIND_ATTACH),
    (
        PartFeatureKind::WorkPlaneFromGeometry,
        "workPlaneFromGeometry",
    ),
    (
        PartFeatureKind::WorkPointFromGeometry,
        "workPointFromGeometry",
    ),
    (
        PartFeatureKind::ContourSections,
        featureargs::KIND_CONTOUR_SECTIONS,
    ),
    (
        PartFeatureKind::CurveOnSurface,
        featureargs::KIND_CURVE_ON_SURFACE,
    ),
    (
        PartFeatureKind::SymmetricFillet,
        featureargs::KIND_SYMMETRIC_FILLET,
    ),
    (
        PartFeatureKind::ReverseSurfaceUv,
        featureargs::KIND_REVERSE_SURFACE_UV,
    ),
    (
        PartFeatureKind::SymmetryPlaneAlign,
        featureargs::KIND_SYMMETRY_PLANE_ALIGN,
    ),
    (
        PartFeatureKind::ZeroTransforms,
        featureargs::KIND_ZERO_TRANSFORMS,
    ),
    (PartFeatureKind::ObjectCopy, object_copy::KIND_OBJECT_COPY),
    (
        PartFeatureKind::ObjectMirror,
        object_copy::KIND_OBJECT_MIRROR,
    ),
    (PartFeatureKind::RebuildCurve, curve_edit::KIND_EDIT_CURVE),
    (PartFeatureKind::AxisScale, object_scale::KIND_AXIS_SCALE),
    (
        PartFeatureKind::RotationalScale,
        object_scale::KIND_ROTATIONAL_SCALE,
    ),
    (PartFeatureKind::BreakJoin, detach::KIND_DETACH),
    (PartFeatureKind::EditSubdiv, subdiv_tools::KIND),
    (PartFeatureKind::MeshCurves, featureargs::KIND_MESH_CURVES),
    (PartFeatureKind::PlaceTool, featureargs::KIND_MOVE_BODY),
    (
        PartFeatureKind::FilletFlange,
        featureargs::KIND_FILLET_FLANGE,
    ),
    (PartFeatureKind::TubeFlange, featureargs::KIND_TUBE_FLANGE),
    (PartFeatureKind::PanelGap, featureargs::KIND_PANEL_GAP),
    (
        PartFeatureKind::VariableSurfaceOffset,
        featureargs::KIND_SURFACE_OFFSET,
    ),
    (PartFeatureKind::ShellStitch, featureargs::KIND_STITCH),
    (PartFeatureKind::SetPlanar, featureargs::KIND_BOUNDARY_PATCH),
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
