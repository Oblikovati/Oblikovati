// SPDX-License-Identifier: GPL-2.0-only
//! The one table of the kinds that `features.add` can make.
//!
//! `features.add` selects from it, `features.list` publishes it, and the error for an unknown
//! kind names its entries. Thus the three cannot disagree (#4213, #4308).
use super::{
    arg_schema::{self, ArgTable},
    chamfer, circular_pattern, coil, combine, delete_face, direct_edit, draft, emboss, extrude,
    fillet, hole, loft, mirror, move_body, rectangular_pattern, replace_face, revolve, rib, sculpt,
    shell, source_files, split, sweep, thicken_offset, unwrap, wire_ext,
    wire_helpers::wire_err,
    wire_surfacing, wire_surfacing_align, wire_surfacing_curves, wire_surfacing_deform,
    wire_surfacing_fill, wire_surfacing_fillets, wire_surfacing_mesh, wire_surfacing_network,
    wire_surfacing_primary, wire_surfacing_ruled, wire_surfacing_subd, wire_surfacing_trim,
};
use crate::{
    document::PartDocument, eval::PartEvaluationService, feature::part::PartFeatureDefinition,
};
use oblikovati_api::{
    json::JsonValue,
    wire::{FeatureKindInfo, featureargs},
};
use oblikovati_foundation::DomainError;
use serde_json::Value;

/// The name of a new feature, or its prefix, and the definition.
pub(crate) type AddedFeature = Result<(String, PartFeatureDefinition), DomainError>;

type AddFeature = fn(&mut PartDocument, &mut PartEvaluationService, &Value) -> AddedFeature;

struct AddKind {
    kind: &'static str,
    summary: &'static str,
    args: &'static ArgTable,
    add: AddFeature,
}

const fn kind(
    kind: &'static str,
    summary: &'static str,
    args: &'static ArgTable,
    add: AddFeature,
) -> AddKind {
    AddKind {
        kind,
        summary,
        args,
        add,
    }
}

const KINDS: &[AddKind] = &[
    kind(
        featureargs::KIND_EXTRUDE,
        "Extrude a sketch profile into a body, or add, cut, or intersect it.",
        &arg_schema::solids::EXTRUDE,
        extrude::wire_add,
    ),
    kind(
        featureargs::KIND_REVOLVE,
        "Revolve a sketch profile about a line of its sketch.",
        &arg_schema::solids::REVOLVE,
        revolve::wire_add,
    ),
    kind(
        featureargs::KIND_SWEEP,
        "Sweep a sketch profile along a sketch path.",
        &arg_schema::solids::SWEEP,
        sweep::wire_add,
    ),
    kind(
        featureargs::KIND_COIL,
        "Sweep a sketch profile along a helix or a flat spiral.",
        &arg_schema::solids::COIL,
        coil::wire_add,
    ),
    kind(
        featureargs::KIND_EMBOSS,
        "Raise or engrave a sketch profile on a body.",
        &arg_schema::solids::EMBOSS,
        emboss::wire_add,
    ),
    kind(
        featureargs::KIND_RIB,
        "Make a thin wall from a sketch line to the body.",
        &arg_schema::solids::RIB,
        rib::wire_add,
    ),
    kind(
        featureargs::KIND_UNWRAP,
        "Make the flat pattern of a planar or cylindrical face.",
        &arg_schema::solids::UNWRAP,
        unwrap::wire_add,
    ),
    kind(
        featureargs::KIND_LOFT,
        "Blend between two or more cross sections.",
        &arg_schema::solids::LOFT,
        |doc, _, args| loft::wire_add(doc, args),
    ),
    kind(
        featureargs::KIND_PATTERN_RECTANGULAR,
        "Repeat features or bodies along one or two directions.",
        &arg_schema::solids::PATTERN_RECTANGULAR,
        |doc, _, args| rectangular_pattern::wire_add(doc, args),
    ),
    kind(
        featureargs::KIND_PATTERN_CIRCULAR,
        "Repeat features about an axis.",
        &arg_schema::solids::PATTERN_CIRCULAR,
        |doc, _, args| circular_pattern::wire_add(doc, args),
    ),
    kind(
        featureargs::KIND_MIRROR,
        "Mirror features or bodies about a plane.",
        &arg_schema::solids::MIRROR,
        mirror::wire_add,
    ),
    kind(
        featureargs::KIND_FILLET,
        "Round edges of a body.",
        &arg_schema::solids::FILLET,
        fillet::wire_add,
    ),
    kind(
        featureargs::KIND_CHAMFER,
        "Bevel edges of a body.",
        &arg_schema::solids::CHAMFER,
        chamfer::wire_add,
    ),
    kind(
        featureargs::KIND_DRAFT,
        "Taper faces relative to a pull direction.",
        &arg_schema::solids::DRAFT,
        draft::wire_add,
    ),
    kind(
        featureargs::KIND_HOLE,
        "Make a simple, counterbore, spotface, or countersink hole.",
        &arg_schema::solids::HOLE,
        hole::wire_add,
    ),
    kind(
        featureargs::KIND_SHELL,
        "Make a body hollow with a given wall thickness.",
        &arg_schema::solids::SHELL,
        shell::wire_add,
    ),
    kind(
        featureargs::KIND_THICKEN,
        "Thicken or offset faces.",
        &arg_schema::solids::THICKEN,
        thicken_offset::wire_add,
    ),
    kind(
        featureargs::KIND_COMBINE,
        "Join, cut, or intersect a body with other bodies.",
        &arg_schema::solids::COMBINE,
        combine::wire_add,
    ),
    kind(
        featureargs::KIND_SPLIT,
        "Split a body with a plane and keep one side or both.",
        &arg_schema::solids::SPLIT,
        split::wire_add_faces,
    ),
    kind(
        featureargs::KIND_SPLIT_SOLID,
        "Split a body with a plane into two bodies.",
        &arg_schema::solids::SPLIT_SOLID,
        split::wire_add_solid,
    ),
    kind(
        featureargs::KIND_DIRECT_EDIT,
        "Move, resize, or rotate faces directly.",
        &arg_schema::solids::DIRECT_EDIT,
        direct_edit::wire_add,
    ),
    kind(
        featureargs::KIND_DELETE_FACE,
        "Delete faces and heal the body.",
        &arg_schema::solids::DELETE_FACE,
        delete_face::wire_add,
    ),
    kind(
        featureargs::KIND_REPLACE_FACE,
        "Replace faces of a body with other faces.",
        &arg_schema::solids::REPLACE_FACE,
        replace_face::wire_add,
    ),
    kind(
        featureargs::KIND_SCULPT,
        "Add or remove material between surfaces.",
        &arg_schema::solids::SCULPT,
        sculpt::wire_add,
    ),
    kind(
        featureargs::KIND_MOVE_BODY,
        "Move or rotate a body.",
        &arg_schema::solids::MOVE_BODY,
        move_body::wire_add,
    ),
    kind(
        featureargs::KIND_NON_PARAMETRIC_BASE_FEATURE,
        "Add a given body as a base feature without parameters.",
        &arg_schema::solids::NON_PARAMETRIC_BASE_FEATURE,
        |doc, eval, args| wire_ext::wire_add_non_parametric(doc, eval, args),
    ),
    kind(
        featureargs::KIND_STITCH,
        "Stitch surfaces into a shell or a solid.",
        &arg_schema::surfaces::STITCH,
        wire_ext::wire_add_stitch,
    ),
    kind(
        featureargs::KIND_BOUNDARY_PATCH,
        "Fill a closed boundary with a surface.",
        &arg_schema::surfaces::BOUNDARY_PATCH,
        wire_surfacing_primary::wire_add_boundary_patch,
    ),
    kind(
        featureargs::KIND_RULED_SURFACE,
        "Make a surface of straight lines from an edge or a curve.",
        &arg_schema::surfaces::RULED_SURFACE,
        wire_surfacing_ruled::wire_add_ruled_surface,
    ),
    kind(
        featureargs::KIND_NETWORK_SURFACE,
        "Make a surface through a net of crossing curves.",
        &arg_schema::surfaces::NETWORK_SURFACE,
        wire_surfacing_network::wire_add_network_surface,
    ),
    kind(
        featureargs::KIND_FILL_SURFACE,
        "Fill an opening with a surface that is continuous with its neighbors.",
        &arg_schema::surfaces::FILL_SURFACE,
        wire_surfacing_fill::wire_add_fill_surface,
    ),
    kind(
        featureargs::KIND_FIT_SURFACE,
        "Fit a surface to points or to a mesh.",
        &arg_schema::surfaces::FIT_SURFACE,
        wire_surfacing_fill::wire_add_fit_surface,
    ),
    kind(
        featureargs::KIND_BRIDGE_SURFACE,
        "Connect two surface edges with a blend surface.",
        &arg_schema::surfaces::BRIDGE_SURFACE,
        wire_surfacing_fill::wire_add_bridge_surface,
    ),
    kind(
        featureargs::KIND_SURFACE_OFFSET,
        "Make a surface at a constant distance from a surface.",
        &arg_schema::surfaces::SURFACE_OFFSET,
        wire_surfacing_fill::wire_add_surface_offset,
    ),
    kind(
        featureargs::KIND_SURFACE_FILLET,
        "Round between two surfaces, with an optional trim of both.",
        &arg_schema::surfaces::SURFACE_FILLET,
        wire_surfacing_fillets::wire_add_surface_fillet,
    ),
    kind(
        featureargs::KIND_TRIM,
        "Cut away a part of a surface.",
        &arg_schema::surfaces::TRIM,
        wire_surfacing_trim::wire_add_trim,
    ),
    kind(
        featureargs::KIND_EXTEND,
        "Extend an edge of a surface.",
        &arg_schema::surfaces::EXTEND,
        wire_surfacing_trim::wire_add_extend,
    ),
    kind(
        featureargs::KIND_ALIGN_SURFACE,
        "Align a surface edge to a second surface with G0 to G3 continuity.",
        &arg_schema::surfaces::ALIGN_SURFACE,
        wire_surfacing_align::wire_add_align_surface,
    ),
    kind(
        featureargs::KIND_REBUILD_SURFACE,
        "Rebuild a surface with new degrees and span counts.",
        &arg_schema::surfaces::REBUILD_SURFACE,
        wire_surfacing_align::wire_add_rebuild_surface,
    ),
    kind(
        featureargs::KIND_FAIR_SURFACE,
        "Make the control net of a surface smooth.",
        &arg_schema::surfaces::FAIR_SURFACE,
        wire_surfacing_align::wire_add_fair_surface,
    ),
    kind(
        featureargs::KIND_CV_CURVE,
        "Make a 3D curve from control points.",
        &arg_schema::surfaces::CV_CURVE,
        wire_surfacing_curves::wire_add_cv_curve,
    ),
    kind(
        featureargs::KIND_EDIT_POINT_CURVE,
        "Make a 3D curve through given points.",
        &arg_schema::surfaces::EDIT_POINT_CURVE,
        wire_surfacing_curves::wire_add_edit_point_curve,
    ),
    kind(
        featureargs::KIND_BLEND_CURVE,
        "Connect two curves with a blend curve.",
        &arg_schema::surfaces::BLEND_CURVE,
        wire_surfacing_curves::wire_add_blend_curve,
    ),
    kind(
        featureargs::KIND_CV_SCULPT,
        "Move control points of a surface.",
        &arg_schema::surfaces::CV_SCULPT,
        wire_surfacing::wire_add_cv_sculpt,
    ),
    kind(
        featureargs::KIND_DEFORM,
        "Bend, twist, taper, or stretch bodies.",
        &arg_schema::surfaces::DEFORM,
        wire_surfacing_deform::wire_add_deform,
    ),
    kind(
        featureargs::KIND_FREEFORM_BOX,
        "Make a freeform box from a subdivision cage.",
        &arg_schema::surfaces::FREEFORM_BOX,
        wire_surfacing_subd::wire_add_freeform_box,
    ),
    kind(
        featureargs::KIND_FREEFORM_PLANE,
        "Make a freeform plane from a subdivision cage.",
        &arg_schema::surfaces::FREEFORM_PLANE,
        wire_surfacing_subd::wire_add_freeform_plane,
    ),
    kind(
        featureargs::KIND_FREEFORM_QUAD_BALL,
        "Make a freeform ball from a subdivision cage.",
        &arg_schema::surfaces::FREEFORM_QUAD_BALL,
        wire_surfacing_subd::wire_add_freeform_quad_ball,
    ),
    kind(
        featureargs::KIND_CONVERT_TO_BASE_FEATURE,
        "Convert a feature into a base feature without parameters.",
        &arg_schema::surfaces::CONVERT_TO_BASE_FEATURE,
        wire_surfacing_subd::wire_add_convert_to_base_feature,
    ),
    kind(
        featureargs::KIND_MESH,
        "Add a triangle mesh as a feature.",
        &arg_schema::surfaces::MESH,
        wire_surfacing_mesh::wire_add_mesh,
    ),
    kind(
        source_files::KIND_IMPORT,
        "Copy the bodies of a STEP or STL file.",
        &source_files::import::ARGS,
        source_files::import::wire_add,
    ),
    kind(
        source_files::KIND_DERIVE,
        "Derive the solid body of another Part, with a scale and a mirror.",
        &source_files::derive::ARGS,
        source_files::derive::wire_add,
    ),
];

/// A kind of the previous host that this host cannot make, and the reason.
const REFUSED_KINDS: &[(&str, &str)] = &[(
    "decal",
    "a kind that the engine can show; the viewport does not draw the picture of a decal",
)];

/// Make the definition of one new feature.
pub(crate) fn add_feature_definition(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    kind: &str,
    args: &Value,
) -> AddedFeature {
    let entry = KINDS.iter().find(|entry| entry.kind == kind);
    let entry = entry.ok_or_else(|| unknown_kind(kind))?;
    entry.args.require_known(kind, args)?;
    (entry.add)(doc, eval, args)
}

fn unknown_kind(kind: &str) -> DomainError {
    let subject = format!("features.add kind {kind:?}");
    let mut refused = REFUSED_KINDS.iter();
    if let Some((_, reason)) = refused.find(|(name, _)| *name == kind) {
        return wire_err(subject, reason);
    }
    let known: Vec<_> = KINDS.iter().map(|entry| entry.kind).collect();
    wire_err(subject, format!("one of {}", known.join(", ")))
}

/// Describe each kind for `features.list`.
pub(crate) fn feature_kinds() -> Vec<FeatureKindInfo> {
    let describe = |entry: &AddKind| FeatureKindInfo {
        kind: entry.kind.to_owned(),
        summary: entry.summary.to_owned(),
        schema: JsonValue(Some(entry.args.schema())),
    };
    KINDS.iter().map(describe).collect()
}
