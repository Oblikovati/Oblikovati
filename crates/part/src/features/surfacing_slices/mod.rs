// SPDX-License-Identifier: GPL-2.0-only
//! Exhaustive vertical `FeatureSlice` specifications for all 23 contracted Advanced Surfacing
//! `PartFeatureKind` operations (#4248-#4261, ADR-0048).

pub(crate) mod achieved;
mod achieved_curve;
mod achieved_report;
#[cfg(test)]
mod achieved_report_tests;
#[cfg(test)]
mod achieved_tests;
#[cfg(test)]
mod align_both_tests;
mod align_direction_panel;
pub(crate) mod align_handles;
pub(crate) mod align_panel;
#[cfg(test)]
mod align_panel_tests;
mod align_spread_panel;
mod align_structure_panel;
#[cfg(test)]
mod align_trims_tests;
pub(crate) mod attach;
mod base_panels;
mod between_panels;
mod blend_points;
pub(crate) mod boundary_panel;
pub(crate) mod break_join;
pub(crate) mod contour;
mod curve_direction;
mod curve_divisions;
pub(crate) mod curve_edit;
mod curve_extension;
pub(crate) mod curve_fillet;
mod curve_input;
pub(crate) mod curve_kept;
#[cfg(test)]
mod curve_key_tests;
pub(crate) mod curve_line;
pub(crate) mod curve_options;
pub(crate) mod curve_panels;
mod curve_sections;
pub(crate) mod curve_surface;
mod curves;
mod cut_panels;
pub(crate) mod detach;
pub(crate) mod dynamic_section;
mod edge_loops;
mod edits;
#[cfg(test)]
mod edits_boundary_tests;
mod edits_ext;
mod edits_modify;
#[cfg(test)]
mod edits_modify_tests;
mod edits_network;
#[cfg(test)]
mod edits_network_tests;
mod edits_stitch;
mod face_ranges;
pub(crate) mod fill_panel;
pub(crate) mod fillet_panel;
mod fillet_shape_panel;
pub(crate) mod freeform_bridge;
pub(crate) mod freeform_edits;
pub(crate) mod freeform_face;
mod freeform_mesh;
pub(crate) mod freeform_mirror;
mod freeform_panels;
pub(crate) mod freeform_round;
pub(crate) mod freeform_thicken;
#[cfg(test)]
mod in_place_edits_tests;
mod keep_source;
pub(crate) mod keypoint_curve;
pub(crate) mod linked_sizes;
pub(crate) mod mesh_curves;
mod modify;
pub(crate) mod object_copy;
pub(crate) mod object_pivots;
pub(crate) mod object_scale;
mod panel_parts;
pub(crate) mod piece_names;
pub(crate) mod place_tool;
pub(crate) mod planarize;
mod primary;
mod primary_panels;
mod primary_values;
pub(crate) mod project_curve;
pub(crate) mod refine_panels;
pub(crate) mod reverse_uv;
pub(crate) mod rolled_edge;
pub(crate) mod set_planar;
#[cfg(test)]
mod several_bodies_tests;
pub(crate) mod shape_panels;
mod sketch_loop;
pub(crate) mod skin;
mod source_args;
pub(crate) mod stitch_options;
pub(crate) mod stitch_panels;
mod stroke_curve;
pub(crate) mod subdiv_revolve;
pub(crate) mod subdiv_tools;
pub(crate) mod surface_curve;
pub(crate) mod surface_offset;
pub(crate) mod surface_primitive;
pub(crate) mod surface_repair;
mod surface_source;
pub(crate) mod symmetric_fillet;
pub(crate) mod symmetry_align;
mod trim_edits;
mod trim_panel;
mod view_vector;
pub(crate) mod zero_transforms;

use oblikovati_api::wire::featureargs::{
    KIND_BOUNDARY_PATCH, KIND_FILLET_FLANGE, KIND_MESH_CURVES, KIND_PANEL_GAP,
    KIND_SYMMETRIC_FILLET, KIND_TUBE_FLANGE,
};

pub(crate) use curves::{
    BLEND_CURVE_SPEC, CV_CURVE_SPEC, CV_SCULPT_SPEC, DEFORM_SPEC, EDIT_POINT_CURVE_SPEC,
};
pub(crate) use edits::{network_edit, network_scalars};
pub(crate) use freeform_mesh::{
    CONVERT_TO_BASE_SPEC, FREEFORM_BOX_SPEC, FREEFORM_PLANE_SPEC, FREEFORM_QUAD_BALL_SPEC,
    MESH_SPEC,
};
pub(crate) use modify::{
    ALIGN_SURFACE_SPEC, EXTEND_SPEC, FAIR_SURFACE_SPEC, REBUILD_SURFACE_SPEC, SURFACE_FILLET_SPEC,
    TRIM_SPEC,
};
pub(crate) use primary::{
    BOUNDARY_PATCH_SPEC, BRIDGE_SURFACE_SPEC, FILL_SURFACE_SPEC, FIT_SURFACE_SPEC,
    NETWORK_SURFACE_SPEC, RULED_SURFACE_SPEC, SURFACE_OFFSET_SPEC,
};

use crate::{
    feature::{
        freeform::FreeformPrimitive,
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingCurveKind, SurfacingMeshKind, SurfacingOperation},
    },
    features::{
        PartFeatureKind,
        spec::{
            ApplyEditFn, FEATURE_WIRE, FeatureScalarsFn, HydrateEditFn, InitialPanelValues,
            PartSliceMeta, PartSliceSpec, SectionBlueprint,
        },
    },
    surfacing::advanced_ops::OffsetRecipe,
};
use oblikovati_api::types::ButtonStyle;
use oblikovati_parameters::ParameterSheet;

/// The changes of other fields that the edit of `field` causes in a panel. Each edit removes the
/// measured results, because they are those of the accepted inputs (#4405).
pub(crate) fn follow_edit(
    command: &str,
    field: &str,
    values: &mut InitialPanelValues,
    parameters: &ParameterSheet,
) {
    achieved::forget(values);
    match command {
        align_panel::COMMAND => align_panel::follow_edit(field, values),
        curve_edit::REBUILD_COMMAND => curve_edit::fit::follow_edit(field, values),
        curve_surface::REVOLVE_COMMAND => curve_surface::follow_turn(field, values, parameters),
        place_tool::COMMAND => place_tool::follow_edit(values, parameters),
        surface_repair::EDIT_MESH_COMMAND => surface_repair::follow_edit(field, values),
        _ => face_ranges::follow_edit(command, field, values, parameters),
    }
}

/// The name of a tool that shares its panel with a different tool.
pub(crate) fn tool_title(command: &str, values: &InitialPanelValues) -> Option<&'static str> {
    match command {
        curve_edit::REBUILD_COMMAND => curve_edit::rebuild_title(values),
        curve_edit::COMMAND => curve_edit::title(values),
        _ => None,
    }
}

/// The fields of a tool whose curves must be on a surface.
pub(crate) const fn surface_lines(kind: PartFeatureKind) -> &'static [&'static str] {
    match kind {
        PartFeatureKind::SymmetricFillet
        | PartFeatureKind::FilletFlange
        | PartFeatureKind::TubeFlange => &[curve_line::CONTACT_CURVES],
        PartFeatureKind::PanelGap => &[
            rolled_edge::panel_gap::PRIMARY_CURVES,
            rolled_edge::panel_gap::SECONDARY_CURVES,
        ],
        _ => &[],
    }
}

/// The prompt of a panel in which the chosen operation gives the prompt.
pub(crate) fn tool_prompt(command: &str, values: &InitialPanelValues) -> Option<&'static str> {
    match command {
        surface_repair::EDIT_MESH_COMMAND => Some(surface_repair::prompt(values)),
        subdiv_tools::COMMAND => Some(subdiv_tools::prompt(values)),
        mesh_curves::COMMAND => Some(mesh_curves::prompt(values)),
        curve_edit::REBUILD_COMMAND => curve_edit::rebuild_prompt(values),
        curve_edit::COMMAND => curve_edit::prompt(values),
        place_tool::COMMAND => Some(place_tool::prompt(values)),
        rolled_edge::panel_gap::COMMAND => Some(rolled_edge::panel_gap::prompt(values)),
        _ => None,
    }
}

/// The field that the next typed number changes, for a command that gives its numbers a sequence.
pub(crate) fn typed_number(command: &str, values: &mut InitialPanelValues) -> Option<&'static str> {
    (command == keypoint_curve::COMMAND).then(|| keypoint_curve::number_field(values))?
}

/// True when the command took a typed word that is no option of the command line.
pub(crate) fn typed_word(command: &str, word: &str, values: &mut InitialPanelValues) -> bool {
    command == keypoint_curve::COMMAND && keypoint_curve::take_word(word, values)
}

/// The field of a panel with an explanation below it, and its text.
pub(super) fn help_note(
    command: &str,
    values: &InitialPanelValues,
) -> Option<(&'static str, String)> {
    match command {
        attach::COMMAND => attach::smoothness_note(values),
        keypoint_curve::COMMAND => keypoint_curve::modes_note(values),
        _ => None,
    }
}

/// Declarative configuration for a `Surface` / `Freeform` vertical `PartSliceSpec`.
pub(super) struct SurfacingSliceConfig {
    pub(super) command_id: &'static str,
    pub(super) label: &'static str,
    pub(super) tab: &'static str,
    pub(super) category: &'static str,
    pub(super) alias: &'static str,
    pub(super) primary_word: &'static str,
    pub(super) aliases: &'static [&'static str],
    pub(super) syntax: &'static str,
    pub(super) prompt: &'static str,
    pub(super) options: &'static [&'static str],
    pub(super) button_style: ButtonStyle,
    pub(super) min_picks: usize,
    pub(super) sections: &'static [SectionBlueprint],
    pub(super) primary_quantity_id: Option<&'static str>,
    pub(super) require_positive_primary: bool,
    pub(super) hydrate_edit: HydrateEditFn,
    pub(super) scalars: FeatureScalarsFn,
    pub(super) apply_edit: ApplyEditFn,
    pub(super) panel_request: crate::features::panel_input::PanelRequestFn,
}

/// Compact `PartSliceSpec` constructor for Surfacing and Freeform vertical slices.
pub(super) const fn surfacing_slice_spec(cfg: SurfacingSliceConfig) -> PartSliceSpec {
    PartSliceSpec {
        meta: surfacing_slice_meta(&cfg),
        sections: cfg.sections,
        primary_quantity_id: cfg.primary_quantity_id,
        require_positive_primary: cfg.require_positive_primary,
        hydrate_edit: cfg.hydrate_edit,
        scalars: cfg.scalars,
        apply_edit: cfg.apply_edit,
        panel_request: cfg.panel_request,
        selects_result: false,
    }
}

const fn surfacing_slice_meta(cfg: &SurfacingSliceConfig) -> PartSliceMeta {
    PartSliceMeta {
        command_id: cfg.command_id,
        label: cfg.label,
        tab: cfg.tab,
        category: cfg.category,
        alias: cfg.alias,
        primary_word: cfg.primary_word,
        aliases: cfg.aliases,
        syntax: cfg.syntax,
        prompt: cfg.prompt,
        options: cfg.options,
        default_chord: None,
        button_style: cfg.button_style,
        min_picks: cfg.min_picks,
        supports_dim_input: cfg.primary_quantity_id.is_some(),
        wire_endpoints: FEATURE_WIRE,
    }
}

/// Map any surfacing, freeform, or base-feature [`PartFeatureDefinition`] to its owning
/// [`PartFeatureKind`].
pub(crate) fn surfacing_kind_from_def(def: &PartFeatureDefinition) -> Option<PartFeatureKind> {
    match def {
        PartFeatureDefinition::BoundaryPatch(_) => Some(PartFeatureKind::BoundaryPatch),
        PartFeatureDefinition::RuledSurface(_) => Some(PartFeatureKind::RuledSurface),
        PartFeatureDefinition::SurfaceTrim(_) => Some(PartFeatureKind::Trim),
        PartFeatureDefinition::ExtendSurface(_) => Some(PartFeatureKind::Extend),
        PartFeatureDefinition::Stitch(_) => Some(PartFeatureKind::Stitch),
        PartFeatureDefinition::NonParametricBase(_) => Some(PartFeatureKind::ConvertToBaseFeature),
        PartFeatureDefinition::Freeform(ff) => freeform_kind_from_def(ff),
        // A boundary patch and a fill surface make the same operation.
        PartFeatureDefinition::Surfacing(s) if s.tool() == KIND_BOUNDARY_PATCH => {
            Some(PartFeatureKind::BoundaryPatch)
        }
        PartFeatureDefinition::Surfacing(s) => Some(surface_tool_kind(s.tool(), s.operation())),
        _ => None,
    }
}

fn surface_tool_kind(tool: &str, operation: &SurfacingOperation) -> PartFeatureKind {
    // Edit Curve made flat curves and rounds before they had their own panels (#4405).
    if tool == curve_edit::KIND_EDIT_CURVE {
        return edited_curve_kind(operation);
    }
    tool_kind(tool).unwrap_or(surfacing_op_kind(operation))
}

/// Two tools can make the same operation; the tool of the feature then selects the panel.
fn tool_kind(tool: &str) -> Option<PartFeatureKind> {
    let found = TOOL_KINDS.iter().find(|(name, _)| *name == tool);
    found.map(|(_, kind)| *kind)
}

const TOOL_KINDS: &[(&str, PartFeatureKind)] = {
    use PartFeatureKind as Kind;
    &[
        (curve_surface::KIND_RAIL, Kind::RailSurface),
        (curve_surface::KIND_SQUARE, Kind::SquareSurface),
        (curve_surface::KIND_REVOLVE, Kind::RevolvedSurface),
        (surface_primitive::KIND_PRIMITIVE, Kind::SurfacePrimitive),
        (planarize::KIND_PLANARIZE, Kind::PlanarizeCurve),
        (project_curve::KIND_PROJECT_CURVE, Kind::ProjectCurve),
        (curve_fillet::KIND_CURVE_FILLET, Kind::CurveFillet),
        (KIND_SYMMETRIC_FILLET, Kind::SymmetricFillet),
        (KIND_FILLET_FLANGE, Kind::FilletFlange),
        (KIND_TUBE_FLANGE, Kind::TubeFlange),
        (KIND_PANEL_GAP, Kind::PanelGap),
        (object_copy::KIND_OBJECT_MIRROR, Kind::ObjectMirror),
        (object_scale::KIND_ROTATIONAL_SCALE, Kind::RotationalScale),
        (detach::KIND_DETACH, Kind::Detach),
        (attach::KIND_ATTACH, Kind::Attach),
        (subdiv_revolve::KIND_SUBDIV_REVOLVE, Kind::SubdivRevolve),
        (
            freeform_thicken::KIND_FREEFORM_THICKEN,
            Kind::FreeformThicken,
        ),
        (freeform_bridge::KIND_FREEFORM_BRIDGE, Kind::FreeformBridge),
        (freeform_mirror::KIND_FREEFORM_MIRROR, Kind::FreeformMirror),
        (freeform_edits::insert_edge::KIND, Kind::FreeformInsertEdge),
        (freeform_edits::divide_faces::KIND, Kind::FreeformSubdivide),
        (
            freeform_edits::weld_vertices::KIND,
            Kind::FreeformWeldVertices,
        ),
        (
            freeform_edits::make_uniform::KIND,
            Kind::FreeformMakeUniform,
        ),
        (keypoint_curve::KIND_KEYPOINT_CURVE, Kind::KeypointCurve),
        (freeform_face::KIND_FACE, Kind::FreeformFace),
        (freeform_face::KIND_CONVERT, Kind::FreeformConvert),
        (surface_repair::KIND_UNTRIM, Kind::UntrimSurface),
        (surface_repair::KIND_EDIT_MESH, Kind::EditMesh),
        (subdiv_tools::KIND, Kind::EditSubdiv),
        (KIND_MESH_CURVES, Kind::MeshCurves),
    ]
};

fn edited_curve_kind(op: &SurfacingOperation) -> PartFeatureKind {
    match op {
        SurfacingOperation::Curve3D {
            kind: SurfacingCurveKind::PlanarizeCurve,
            ..
        } => PartFeatureKind::PlanarizeCurve,
        SurfacingOperation::Curve3D {
            kind: SurfacingCurveKind::CurveFillet,
            ..
        } => PartFeatureKind::CurveFillet,
        SurfacingOperation::Curve3D {
            kind: SurfacingCurveKind::RebuildCurve,
            ..
        } => PartFeatureKind::RebuildCurve,
        _ => PartFeatureKind::EditCurve,
    }
}

fn freeform_kind_from_def(
    ff: &crate::feature::freeform::FreeformDefinition,
) -> Option<PartFeatureKind> {
    match ff.primitives().first()? {
        FreeformPrimitive::Box(_) => Some(PartFeatureKind::FreeformBox),
        FreeformPrimitive::Plane(_) => Some(PartFeatureKind::FreeformPlane),
        FreeformPrimitive::Quadball(_) => Some(PartFeatureKind::FreeformQuadBall),
        FreeformPrimitive::Sphere(_) => Some(PartFeatureKind::FreeformSphere),
        FreeformPrimitive::Cylinder(_) => Some(PartFeatureKind::FreeformCylinder),
        FreeformPrimitive::Torus(_) => Some(PartFeatureKind::FreeformTorus),
    }
}

const fn surfacing_op_kind(op: &SurfacingOperation) -> PartFeatureKind {
    match op {
        SurfacingOperation::ContourSections { .. } => return PartFeatureKind::ContourSections,
        SurfacingOperation::MeshSurface { kind, .. } => return mesh_kind(*kind),
        SurfacingOperation::CurveOnSurface { .. } => return PartFeatureKind::CurveOnSurface,
        SurfacingOperation::PlacedCopy { .. } => return PartFeatureKind::ObjectCopy,
        SurfacingOperation::ScaledObject { .. } => return PartFeatureKind::AxisScale,
        SurfacingOperation::SymmetryAlignCurve { .. } => {
            return PartFeatureKind::SymmetryPlaneAlign;
        }
        _ => {}
    }
    if let Some(k) = primary_surfacing_op_kind(op) {
        return k;
    }
    modify_surfacing_op_kind(op)
}

const fn primary_surfacing_op_kind(op: &SurfacingOperation) -> Option<PartFeatureKind> {
    use SurfacingOperation as O;
    match op {
        O::SetPlanar { .. } => Some(PartFeatureKind::BoundaryPatch),
        O::Flange { .. } | O::Rail { .. } => Some(PartFeatureKind::RuledSurface),
        O::Square { .. } => Some(PartFeatureKind::FillSurface),
        O::FreeformBlend { .. } => Some(PartFeatureKind::BridgeSurface),
        O::SurfaceOffset { recipe, .. } => Some(offset_kind(recipe)),
        O::Skin { .. } => Some(PartFeatureKind::Loft),
        O::Network { .. }
        | O::Revolve { .. }
        | O::PrimitivePlane { .. }
        | O::PrimitiveCylinder { .. }
        | O::PrimitiveSphere { .. }
        | O::PrimitiveCone { .. }
        | O::PrimitiveTorus { .. }
        | O::PrimitiveCube { .. } => Some(PartFeatureKind::NetworkSurface),
        _ => None,
    }
}

const fn offset_kind(recipe: &OffsetRecipe) -> PartFeatureKind {
    match recipe.corners {
        Some(_) => PartFeatureKind::VariableSurfaceOffset,
        None => PartFeatureKind::SurfaceOffset,
    }
}

const fn modify_surfacing_op_kind(op: &SurfacingOperation) -> PartFeatureKind {
    use SurfacingOperation as O;
    match op {
        O::SurfaceFillet { .. } => PartFeatureKind::SurfaceFillet,
        O::TrimSurface { .. } | O::UntrimSurface { .. } => PartFeatureKind::Trim,
        O::ExtendSurface { .. } => PartFeatureKind::Extend,
        O::AlignSurface { .. } => PartFeatureKind::AlignSurface,
        O::RebuildSurface { .. } => PartFeatureKind::RebuildSurface,
        O::FairSurface { .. } => PartFeatureKind::FairSurface,
        O::ReverseUv { .. } => PartFeatureKind::ReverseSurfaceUv,
        O::SymmetryPlaneAlign { .. } => PartFeatureKind::SymmetryPlaneAlign,
        O::CvSculpt { .. } => PartFeatureKind::CvSculpt,
        O::DeformSurface { .. } => PartFeatureKind::Deform,
        O::SubdSurface { .. } => PartFeatureKind::ConvertToBaseFeature,
        O::Curve3D { kind, .. } => curve_kind(*kind),
        O::ProjectedCurves { .. } => PartFeatureKind::ProjectCurve,
        O::CurvePieces { .. } => PartFeatureKind::EditCurve,
        _ => PartFeatureKind::NetworkSurface,
    }
}

const fn curve_kind(kind: SurfacingCurveKind) -> PartFeatureKind {
    match kind {
        SurfacingCurveKind::EditPointCurve => PartFeatureKind::EditPointCurve,
        SurfacingCurveKind::BlendCurve => PartFeatureKind::BlendCurve,
        _ => PartFeatureKind::CvCurve,
    }
}

const fn mesh_kind(kind: SurfacingMeshKind) -> PartFeatureKind {
    match kind {
        SurfacingMeshKind::FitNurbsFromMesh => PartFeatureKind::FitSurface,
        _ => PartFeatureKind::Mesh,
    }
}
