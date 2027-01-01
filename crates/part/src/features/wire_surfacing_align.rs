// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for canonical F07 surface alignment, rebuild, and fairing deserializing
//! `oblikovati_api::wire::featureargs::{AlignSurface, RebuildSurface, FairSurface}` (#4254, #4261).

use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingInputRefs, SurfacingOperation},
    },
    features::{
        feature_args::refuse_unused,
        wire_helpers::wire_err,
        wire_surfacing_refs::{
            ResolvedSurfaceInput, collect_refs, eval_length_expr, eval_scalar_expr,
            eval_scalar_expr_or, finalize_with_refs, parse_continuity_str,
            resolve_canonical_surface, single_body_refs,
        },
        wire_surfacing_selected::resolve_latest_surface_input,
        wire_surfacing_side::{parse_side, side_with_edge},
    },
    surfacing::{
        ContinuityOrder,
        align_rebuild::{
            AlignDirection, AlignIntersection, AlignModifyMode, AlignStructure, AlignSurfaceOptions,
        },
        primary_surfaces::NurbsSurfacePatch,
        symmetry::SurfaceBoundaryEdge,
    },
};
use oblikovati_api::wire::featureargs::{
    AlignSurface, FairSurface, KIND_ALIGN_SURFACE, KIND_FAIR_SURFACE, KIND_REBUILD_SURFACE,
    RebuildSurface,
};
use oblikovati_foundation::DomainError;
use serde_json::Value;

#[path = "wire_align_spread.rs"]
mod spread;
pub(crate) use spread::panel_tangent_lines;
use spread::{parse_scale_ends, parse_spread};

/// Parse `features.add` for canonical `alignSurface`.
pub(crate) fn wire_add_align_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: AlignSurface =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_ALIGN_SURFACE, e))?;
    let args = with_moved_slave(args);
    let (master, slave) = resolve_align_pair(doc, eval, &args)?;
    let part = eval.evaluate(doc)?;
    let op = build_align_op((doc, &part), &args, [master.patch, slave.patch])?;
    let refs = SurfacingInputRefs {
        body_refs: collect_refs([master.geom_ref, slave.geom_ref]),
        ..Default::default()
    };
    finalize_with_refs(doc, KIND_ALIGN_SURFACE, op, refs)
}

/// `modify` "master" is the same alignment with exchanged surfaces. The recipe keeps which one the
/// caller gave first.
fn with_moved_slave(mut args: AlignSurface) -> AlignSurface {
    if args.modify == "master" {
        std::mem::swap(&mut args.master_feature_id, &mut args.slave_feature_id);
        std::mem::swap(&mut args.master_face_key, &mut args.slave_face_key);
        let edge = |key: String, default: &str| match key.trim() {
            "" => default.to_owned(),
            _ => key,
        };
        let master_edge = edge(args.master_edge_key, "uMax");
        args.master_edge_key = edge(args.slave_edge_key, "uMin");
        args.slave_edge_key = master_edge;
    }
    args
}

type AlignSurfacePair = (ResolvedSurfaceInput, ResolvedSurfaceInput);

fn resolve_align_pair(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &AlignSurface,
) -> Result<AlignSurfacePair, DomainError> {
    let (mf, mk) = (args.master_feature_id, args.master_face_key.as_str());
    let (sf, sk) = (args.slave_feature_id, args.slave_face_key.as_str());
    let m = resolve_align_side(doc, eval, mf, mk, "alignSurface.master")?;
    let s = resolve_align_side(doc, eval, sf, sk, "alignSurface.slave")?;
    Ok((m, s))
}

fn resolve_align_side(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    fid: u64,
    face_key: &str,
    label: &str,
) -> Result<ResolvedSurfaceInput, DomainError> {
    resolve_canonical_surface(doc, eval, fid, face_key, "", label)
}

fn build_align_op(
    (doc, part): (&PartDocument, &EvaluatedPart),
    args: &AlignSurface,
    [master_surface, slave_surface]: [NurbsSurfacePatch; 2],
) -> Result<SurfacingOperation, DomainError> {
    let master = (args.master_edge_key.as_str(), SurfaceBoundaryEdge::UMax);
    let slave = (args.slave_edge_key.as_str(), SurfaceBoundaryEdge::UMin);
    let master_edge = parse_boundary_edge(part, &master_surface, master)?;
    let slave_edge = parse_boundary_edge(part, &slave_surface, slave)?;
    Ok(SurfacingOperation::AlignSurface {
        master_surface,
        master_edge,
        slave_surface,
        slave_edge,
        continuity: parse_continuity_str(&args.continuity, "alignSurface.continuity")?,
        gap: None,
        options: parse_align_options(doc, args)?,
    })
}

/// The name of a side, or the reference key of an edge that is a side of `patch`.
fn parse_boundary_edge(
    part: &EvaluatedPart,
    patch: &NurbsSurfacePatch,
    (key, default): (&str, SurfaceBoundaryEdge),
) -> Result<SurfaceBoundaryEdge, DomainError> {
    let key = key.trim();
    if key.is_empty() {
        return Ok(default);
    }
    if let Some(side) = parse_side(key) {
        return Ok(side);
    }
    let side = side_with_edge(part, patch, (key, "alignSurface edge"))?;
    let expected = "uMin, uMax, vMin, vMax, or the key of an edge on a side of the surface";
    side.ok_or_else(|| wire_err(format!("alignSurface edge {key:?}"), expected))
}

fn parse_align_options(
    doc: &PartDocument,
    args: &AlignSurface,
) -> Result<Option<AlignSurfaceOptions>, DomainError> {
    let options = AlignSurfaceOptions {
        modify: parse_modify_mode(&args.modify_mode)?,
        lock_position: args.lock_position_row,
        lock_tangent: args.lock_tangent_row,
        both: parse_both(args)?,
        position_influence: parse_influence(doc, args)?,
        direction: parse_direction(args)?,
        moves_second: args.modify == "master",
        ..parse_shape(doc, args)?
    };
    // The default values and no values are one recipe, so an edit finds no difference.
    Ok((options != AlignSurfaceOptions::default()).then_some(options))
}

/// The options that tell which CV rows the moved surface has, and how they change.
fn parse_shape(
    doc: &PartDocument,
    args: &AlignSurface,
) -> Result<AlignSurfaceOptions, DomainError> {
    let scale = |raw: &str, key| eval_scalar_expr_or(doc, raw, 1.0, key);
    let tangent_scale = scale(&args.tangent_scale, "alignSurface.tangentScale")?;
    Ok(AlignSurfaceOptions {
        tangent_scale,
        tangent_scale_ends: parse_scale_ends(doc, args, tangent_scale)?,
        curvature_scale: scale(&args.curvature_scale, "alignSurface.curvatureScale")?,
        structure: parse_structure(args)?,
        spread: parse_spread(args)?,
        ..Default::default()
    })
}

/// Zero is automatic.
fn parse_structure(args: &AlignSurface) -> Result<AlignStructure, DomainError> {
    let given = |name: &str, value: i64| match usize::try_from(value) {
        Ok(0) => Ok(None),
        Ok(count) => Ok(Some(count)),
        Err(_) => Err(wire_err(
            format!("alignSurface.{name} {value}"),
            "0 or a larger number",
        )),
    };
    Ok(AlignStructure {
        degree: given("explicitDegree", args.explicit_degree)?,
        spans: given("explicitSpans", args.explicit_spans)?,
    })
}

/// Only the type directional has a vector.
fn parse_direction(args: &AlignSurface) -> Result<AlignDirection, DomainError> {
    let vector = args.alignment_vector.as_deref().unwrap_or_default();
    let refused = |expected: &str| {
        let label = format!("alignSurface.alignmentVector {vector:?}");
        Err(wire_err(label, expected.to_owned()))
    };
    match (args.alignment_type.as_str(), vector) {
        ("directional", [x, y, z]) => Ok(AlignDirection::Directional([*x, *y, *z])),
        ("directional", _) => refused("three numbers for the alignment type directional"),
        (_, [_, ..]) => refused("no value without the alignment type directional"),
        ("colinear", _) => Ok(AlignDirection::Colinear),
        _ => Ok(AlignDirection::Default),
    }
}

/// The value tells that the two surfaces change, and what occurs with the edge between them.
fn parse_both(args: &AlignSurface) -> Result<Option<AlignIntersection>, DomainError> {
    let intersection = match args.intersection.as_str() {
        "" | "fixed" => AlignIntersection::Fixed,
        _ => AlignIntersection::Free,
    };
    match (args.modify.as_str(), args.intersection.as_str()) {
        ("both", _) if args.lock_tangent_row => Err(wire_err(
            "alignSurface.lockTangentRow true with modify both",
            "false, because the tangent of the two surfaces changes",
        )),
        ("both", _) => Ok(Some(intersection)),
        (_, "") => Ok(None),
        (_, given) => Err(wire_err(
            format!("alignSurface.intersection {given:?}"),
            "no value without modify both",
        )),
    }
}

/// Zero and no value are one recipe: only the moved surface changes.
fn parse_influence(doc: &PartDocument, args: &AlignSurface) -> Result<Option<f64>, DomainError> {
    let label = "alignSurface.positionInfluence";
    let part = eval_scalar_expr_or(doc, &args.position_influence, 0.0, label)?;
    if !(0.0..=1.0).contains(&part) {
        return Err(wire_err(format!("{label} {part}"), "0 to 1"));
    }
    if part == 0.0 {
        return Ok(None);
    }
    let order = parse_continuity_str(&args.continuity, "alignSurface.continuity")?;
    if order != ContinuityOrder::G0Position || args.modify == "both" {
        return Err(wire_err(
            format!("{label} {part}"),
            "0, because only g0 with one modified surface uses it",
        ));
    }
    Ok(Some(part))
}

fn parse_modify_mode(raw: &str) -> Result<AlignModifyMode, DomainError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "edge" => Ok(AlignModifyMode::Edge),
        "project" | "interior" => Ok(AlignModifyMode::Project),
        other => Err(wire_err(
            "alignSurface.modifyMode",
            format!("edge|project|interior, got {other:?}"),
        )),
    }
}

/// Parse `features.add` for canonical `rebuildSurface`.
pub(crate) fn wire_add_rebuild_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: RebuildSurface =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_REBUILD_SURFACE, e))?;
    let base = resolve_align_side(
        doc,
        eval,
        args.target_feature_id,
        &args.target_face_key,
        KIND_REBUILD_SURFACE,
    )?;
    let op = build_rebuild_op(doc, p, &args, base.patch)?;
    let refs = single_body_refs(base.geom_ref);
    finalize_with_refs(doc, KIND_REBUILD_SURFACE, op, refs)
}

fn build_rebuild_op(
    doc: &PartDocument,
    p: &Value,
    args: &RebuildSurface,
    base_surface: crate::surfacing::primary_surfaces::NurbsSurfacePatch,
) -> Result<SurfacingOperation, DomainError> {
    let (u_spans, v_spans) = validate_rebuild_spans(args.spans_u, args.spans_v)?;
    Ok(SurfacingOperation::RebuildSurface {
        base_surface,
        u_degree: parse_rebuild_degree(p, "degreeU", args.degree_u, "rebuildSurface.degreeU")?,
        v_degree: parse_rebuild_degree(p, "degreeV", args.degree_v, "rebuildSurface.degreeV")?,
        u_spans,
        v_spans,
        non_rational: args.non_rational,
        max_deviation: parse_opt_length(doc, &args.max_deviation, "rebuildSurface.maxDeviation")?,
    })
}

fn validate_rebuild_spans(spans_u: i64, spans_v: i64) -> Result<(usize, usize), DomainError> {
    if spans_u < 1 || spans_v < 1 {
        return Err(wire_err(
            "rebuildSurface.spans",
            format!("spansU >= 1 and spansV >= 1, got ({spans_u}, {spans_v})"),
        ));
    }
    Ok((spans_u as usize, spans_v as usize))
}

fn parse_rebuild_degree(p: &Value, key: &str, raw: i64, label: &str) -> Result<usize, DomainError> {
    let explicit = p.get(key).is_some_and(|v| !v.is_null());
    if !explicit {
        return Ok(3);
    }
    if raw <= 0 {
        return Err(wire_err(label, format!("positive degree >= 1, got {raw}")));
    }
    Ok(raw as usize)
}

fn parse_opt_length(
    doc: &PartDocument,
    raw: &str,
    label: &str,
) -> Result<Option<f64>, DomainError> {
    if raw.trim().is_empty() {
        return Ok(None);
    }
    eval_length_expr(doc, raw, label).map(Some)
}

/// Parse `features.add` for canonical `fairSurface`.
pub(crate) fn wire_add_fair_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: FairSurface =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_FAIR_SURFACE, e))?;
    refuse_unused(
        KIND_FAIR_SURFACE,
        &[("continuity", !args.continuity.is_empty())],
    )?;
    let base = resolve_fair_target(doc, eval, &args)?;
    let op = build_fair_op(doc, p, &args, base.patch)?;
    finalize_with_refs(doc, KIND_FAIR_SURFACE, op, single_body_refs(base.geom_ref))
}

fn resolve_fair_target(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &FairSurface,
) -> Result<crate::features::wire_surfacing_refs::ResolvedSurfaceInput, DomainError> {
    if args.target_feature_id == 0 && args.target_face_key.trim().is_empty() {
        return resolve_latest_surface_input(doc, eval, KIND_FAIR_SURFACE);
    }
    resolve_canonical_surface(
        doc,
        eval,
        args.target_feature_id,
        &args.target_face_key,
        "",
        KIND_FAIR_SURFACE,
    )
}

fn build_fair_op(
    doc: &PartDocument,
    p: &Value,
    args: &FairSurface,
    base_surface: crate::surfacing::primary_surfaces::NurbsSurfacePatch,
) -> Result<SurfacingOperation, DomainError> {
    let edge_infl =
        eval_scalar_expr_or(doc, &args.edge_influence, 1.0, "fairSurface.edgeInfluence")?;
    Ok(SurfacingOperation::FairSurface {
        base_surface,
        smoothing_factor: parse_fair_smoothing(doc, args, p)?,
        iterations: parse_fair_iterations(p, args.iterations)?,
        lock_boundary: parse_fair_lock(p, args.lock_boundary),
        smooth_u: args.smooth_u.as_deref().copied().unwrap_or(true),
        smooth_v: args.smooth_v.as_deref().copied().unwrap_or(true),
        edge_influence: edge_infl,
    })
}

fn parse_fair_lock(p: &Value, raw: bool) -> bool {
    p.get("lockBoundary")
        .filter(|v| !v.is_null())
        .is_none_or(|_| raw)
}

fn parse_fair_smoothing(
    doc: &PartDocument,
    args: &FairSurface,
    p: &Value,
) -> Result<f64, DomainError> {
    let factor = if !args.smoothing_factor.trim().is_empty() {
        eval_scalar_expr(doc, &args.smoothing_factor, "fairSurface.smoothingFactor")?
    } else if p.get("strength").is_some_and(|v| !v.is_null()) {
        args.strength
    } else {
        0.5
    };
    if !factor.is_finite() || factor <= 0.0 || factor > 1.0 {
        return Err(wire_err(
            "fairSurface.smoothingFactor",
            format!("finite value in (0.0, 1.0], got {factor}"),
        ));
    }
    Ok(factor)
}

fn parse_fair_iterations(p: &Value, raw: i64) -> Result<usize, DomainError> {
    let explicit = p.get("iterations").is_some_and(|v| !v.is_null());
    if !explicit {
        return Ok(10);
    }
    if raw <= 0 {
        return Err(wire_err(
            "fairSurface.iterations",
            format!("positive integer >= 1, got {raw}"),
        ));
    }
    Ok(raw as usize)
}
