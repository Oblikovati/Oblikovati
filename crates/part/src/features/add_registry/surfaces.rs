// SPDX-License-Identifier: GPL-2.0-only
//! The surface and freeform features that `features.add` can make.
use super::{AddKind, kind};
use crate::features::{
    arg_schema::surfaces as args, surfacing_slices::freeform_round, wire_ext, wire_surfacing,
    wire_surfacing_align, wire_surfacing_curves, wire_surfacing_deform, wire_surfacing_fill,
    wire_surfacing_fillets, wire_surfacing_mesh, wire_surfacing_network, wire_surfacing_primary,
    wire_surfacing_ruled, wire_surfacing_subd, wire_surfacing_trim,
};
use oblikovati_api::wire::featureargs;

pub(super) const KINDS: &[AddKind] = &[
    kind(
        featureargs::KIND_STITCH,
        "Stitch surfaces into a shell or a solid.",
        &args::STITCH,
        wire_ext::wire_add_stitch,
    ),
    kind(
        featureargs::KIND_BOUNDARY_PATCH,
        "Fill a closed boundary with a surface.",
        &args::BOUNDARY_PATCH,
        wire_surfacing_primary::wire_add_boundary_patch,
    ),
    kind(
        featureargs::KIND_RULED_SURFACE,
        "Make a surface of straight lines from an edge or a curve.",
        &args::RULED_SURFACE,
        wire_surfacing_ruled::wire_add_ruled_surface,
    ),
    kind(
        featureargs::KIND_NETWORK_SURFACE,
        "Make a surface through a net of crossing curves.",
        &args::NETWORK_SURFACE,
        wire_surfacing_network::wire_add_network_surface,
    ),
    kind(
        featureargs::KIND_FILL_SURFACE,
        "Fill an opening with a surface that is continuous with its neighbors.",
        &args::FILL_SURFACE,
        wire_surfacing_fill::wire_add_fill_surface,
    ),
    kind(
        featureargs::KIND_FIT_SURFACE,
        "Fit a surface to points or to a mesh.",
        &args::FIT_SURFACE,
        wire_surfacing_fill::wire_add_fit_surface,
    ),
    kind(
        featureargs::KIND_BRIDGE_SURFACE,
        "Connect two surface edges with a blend surface.",
        &args::BRIDGE_SURFACE,
        wire_surfacing_fill::wire_add_bridge_surface,
    ),
    kind(
        featureargs::KIND_SURFACE_OFFSET,
        "Make a surface at a constant distance from a surface.",
        &args::SURFACE_OFFSET,
        wire_surfacing_fill::wire_add_surface_offset,
    ),
    kind(
        featureargs::KIND_SURFACE_FILLET,
        "Round between two surfaces, with an optional trim of both.",
        &args::SURFACE_FILLET,
        wire_surfacing_fillets::wire_add_surface_fillet,
    ),
    kind(
        featureargs::KIND_TRIM,
        "Cut away a part of a surface.",
        &args::TRIM,
        wire_surfacing_trim::wire_add_trim,
    ),
    kind(
        featureargs::KIND_EXTEND,
        "Extend an edge of a surface.",
        &args::EXTEND,
        wire_surfacing_trim::wire_add_extend,
    ),
    kind(
        featureargs::KIND_ALIGN_SURFACE,
        "Align a surface edge to a second surface with G0 to G3 continuity.",
        &args::ALIGN_SURFACE,
        wire_surfacing_align::wire_add_align_surface,
    ),
    kind(
        featureargs::KIND_REBUILD_SURFACE,
        "Rebuild a surface with new degrees and span counts.",
        &args::REBUILD_SURFACE,
        wire_surfacing_align::wire_add_rebuild_surface,
    ),
    kind(
        featureargs::KIND_FAIR_SURFACE,
        "Make the control net of a surface smooth.",
        &args::FAIR_SURFACE,
        wire_surfacing_align::wire_add_fair_surface,
    ),
    kind(
        featureargs::KIND_CV_CURVE,
        "Make a 3D curve from control points.",
        &args::CV_CURVE,
        wire_surfacing_curves::wire_add_cv_curve,
    ),
    kind(
        featureargs::KIND_EDIT_POINT_CURVE,
        "Make a 3D curve through given points.",
        &args::EDIT_POINT_CURVE,
        wire_surfacing_curves::wire_add_edit_point_curve,
    ),
    kind(
        featureargs::KIND_BLEND_CURVE,
        "Connect two curves with a blend curve.",
        &args::BLEND_CURVE,
        wire_surfacing_curves::wire_add_blend_curve,
    ),
    kind(
        featureargs::KIND_CV_SCULPT,
        "Move control points of a surface.",
        &args::CV_SCULPT,
        wire_surfacing::wire_add_cv_sculpt,
    ),
    kind(
        featureargs::KIND_DEFORM,
        "Bend, twist, taper, or stretch bodies.",
        &args::DEFORM,
        wire_surfacing_deform::wire_add_deform,
    ),
    kind(
        featureargs::KIND_FREEFORM_BOX,
        "Make a freeform box from a subdivision cage.",
        &args::FREEFORM_BOX,
        wire_surfacing_subd::wire_add_freeform_box,
    ),
    kind(
        featureargs::KIND_FREEFORM_PLANE,
        "Make a freeform plane from a subdivision cage.",
        &args::FREEFORM_PLANE,
        wire_surfacing_subd::wire_add_freeform_plane,
    ),
    kind(
        featureargs::KIND_FREEFORM_QUAD_BALL,
        "Make a freeform ball from a subdivision cage.",
        &args::FREEFORM_QUAD_BALL,
        wire_surfacing_subd::wire_add_freeform_quad_ball,
    ),
    kind(
        featureargs::KIND_CONVERT_TO_BASE_FEATURE,
        "Convert a feature into a base feature without parameters.",
        &args::CONVERT_TO_BASE_FEATURE,
        wire_surfacing_subd::wire_add_convert_to_base_feature,
    ),
    kind(
        featureargs::KIND_MESH,
        "Add a triangle mesh as a feature.",
        &args::MESH,
        wire_surfacing_mesh::wire_add_mesh,
    ),
    kind(
        freeform_round::KIND_CYLINDER,
        "Make a freeform cylinder from a subdivision cage.",
        &freeform_round::CYLINDER_ARGS,
        freeform_round::add_cylinder,
    ),
    kind(
        freeform_round::KIND_SPHERE,
        "Make a freeform sphere from a subdivision cage.",
        &freeform_round::SPHERE_ARGS,
        freeform_round::add_sphere,
    ),
    kind(
        freeform_round::KIND_TORUS,
        "Make a freeform torus from a subdivision cage.",
        &freeform_round::TORUS_ARGS,
        freeform_round::add_torus,
    ),
];
