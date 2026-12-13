// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for canonical F04 primary surfacing kinds (`boundaryPatch`, `ruledSurface`,
//! `networkSurface`) deserializing canonical `oblikovati_api::wire::featureargs::*` DTOs
//! (#4251, #4261).

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        boundary_patch::{
            BoundaryCondition, BoundaryCurveRef, BoundaryEdgeSet, BoundaryPatchDefinition,
            BoundaryPatchRecipe,
        },
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingInputRefs, SurfacingOperation},
    },
    features::{
        wire_helpers::wire_err,
        wire_surfacing_refs::{
            collect_refs, eval_length_expr, eval_scalar_expr_or, finalize_with_refs,
            next_feature_name, parse_canonical_points, parse_vec3_slice, resolve_canonical_surface,
            resolve_curve_input, resolve_sketch_curve_input, single_body_refs,
        },
    },
    surfacing::{
        NurbsCurve3D,
        fillets_blends::{FlangeDirection, FlangeSpec, SurfaceEdgeSide},
    },
};
use oblikovati_api::wire::featureargs::{
    BoundaryPatch, KIND_BOUNDARY_PATCH, KIND_NETWORK_SURFACE, KIND_RULED_SURFACE, NetworkSurface,
    RuledSurface, SurfacingEntityRef,
};
use oblikovati_foundation::DomainError;
use serde_json::Value;

/// Parse `features.add` for canonical `boundaryPatch`.
pub(crate) fn wire_add_boundary_patch(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: BoundaryPatch =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_BOUNDARY_PATCH, e))?;
    if let Some(edge_refs) = args.edge_loop_refs.as_deref().filter(|r| !r.is_empty()) {
        return build_edge_loop_patch(doc, eval, edge_refs);
    }
    build_sketch_boundary_patch(doc, &args)
}

fn build_edge_loop_patch(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    edge_refs: &[String],
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let sel = SurfacingEntityRef {
        reference_key: edge_refs[0].trim().to_owned(),
        ..Default::default()
    };
    let resolved = resolve_curve_input(doc, eval, &sel, "boundaryPatch.edgeLoopRefs")?;
    let op = SurfacingOperation::SetPlanar {
        boundary: resolved.curve,
        planarity_tol: crate::tolerances::PLANARITY_SEW_TOL,
    };
    let refs = SurfacingInputRefs {
        sketch_curve_refs: collect_refs([resolved.geom_ref]),
        ..Default::default()
    };
    finalize_with_refs(doc, KIND_BOUNDARY_PATCH, None, op, refs)
}

fn build_sketch_boundary_patch(
    doc: &PartDocument,
    args: &BoundaryPatch,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let sk = find_placed_sketch(doc, args.sketch_index, "boundaryPatch.sketchIndex")?;
    let recipe = build_boundary_recipe(sk, args)?;
    let def = BoundaryPatchDefinition::from_recipe(recipe)
        .map_err(|e| wire_err(KIND_BOUNDARY_PATCH, e))?;
    Ok((
        next_feature_name(doc, "BoundaryPatch", None),
        PartFeatureDefinition::BoundaryPatch(Box::new(def)),
    ))
}

fn build_boundary_recipe(
    sk: &crate::document_sketch::PlacedSketch,
    args: &BoundaryPatch,
) -> Result<BoundaryPatchRecipe, DomainError> {
    let weight = if args.tangent_weight > 0.0 {
        args.tangent_weight
    } else {
        1.0
    };
    Ok(BoundaryPatchRecipe {
        version: 1,
        automatic_edge_chain: true,
        edge_sets: vec![BoundaryEdgeSet {
            edges: collect_sketch_boundary_edges(sk),
            condition: parse_boundary_condition(&args.condition)?,
            weight,
        }],
        guide_rails: Vec::new(),
    })
}

fn find_placed_sketch<'a>(
    doc: &'a PartDocument,
    raw_idx: i64,
    label: &str,
) -> Result<&'a crate::document_sketch::PlacedSketch, DomainError> {
    let idx = usize::try_from(raw_idx)
        .map_err(|_| wire_err(label, format!("non-negative sketch index, got {raw_idx}")))?;
    let sketches = doc.sketches().sketches();
    sketches
        .iter()
        .find(|s| s.id().0 == idx as u64)
        .or_else(|| sketches.get(idx))
        .ok_or_else(|| wire_err(label, format!("existing sketch {idx}")))
}

fn parse_boundary_condition(raw: &str) -> Result<BoundaryCondition, DomainError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "free" | "g0" => Ok(BoundaryCondition::Free),
        "tangent" | "g1" => Ok(BoundaryCondition::Tangent),
        "curvature" | "continuous" | "smooth" | "g2" => Ok(BoundaryCondition::Smooth),
        other => Err(wire_err(
            "boundaryPatch.condition",
            format!("free|tangent|curvature, got {other:?}"),
        )),
    }
}

fn collect_sketch_boundary_edges(
    sk: &crate::document_sketch::PlacedSketch,
) -> Vec<BoundaryCurveRef> {
    let (sid, g) = (sk.id(), sk.geometry());
    g.lines()
        .iter()
        .map(|e| e.id)
        .chain(g.arcs().iter().map(|e| e.id))
        .chain(g.circles().iter().map(|e| e.id))
        .chain(g.ellipses().iter().map(|e| e.id()))
        .chain(g.splines().iter().map(|e| e.id()))
        .map(|entity| BoundaryCurveRef::SketchCurve {
            sketch: sid,
            entity,
        })
        .collect()
}

/// Parse `features.add` for canonical `ruledSurface`.
pub(crate) fn wire_add_ruled_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: RuledSurface =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_RULED_SURFACE, e))?;
    let distance = eval_length_expr(doc, &args.distance, "ruledSurface.distance")?;
    if !distance.is_finite() || distance <= 0.0 {
        return Err(wire_err(
            "ruledSurface.distance",
            "positive finite distance",
        ));
    }
    if let Some(edge_refs) = args.edge_refs.as_deref().filter(|r| !r.is_empty()) {
        return build_ruled_flange_from_edge(doc, eval, &args, &edge_refs[0], distance);
    }
    build_ruled_from_sketch(doc, &args, distance)
}

fn build_ruled_flange_from_edge(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &RuledSurface,
    edge_key: &str,
    length: f64,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let base = resolve_canonical_surface(doc, eval, 0, edge_key, "", "ruledSurface.edgeRefs")?;
    let spec = build_flange_spec(doc, args, base.patch, length)?;
    let op = SurfacingOperation::Flange {
        spec: Box::new(spec),
    };
    finalize_with_refs(
        doc,
        KIND_RULED_SURFACE,
        None,
        op,
        single_body_refs(base.geom_ref),
    )
}

fn build_flange_spec(
    doc: &PartDocument,
    args: &RuledSurface,
    base_surface: crate::surfacing::primary_surfaces::NurbsSurfacePatch,
    length: f64,
) -> Result<FlangeSpec, DomainError> {
    let draft_angle_deg =
        eval_scalar_expr_or(doc, &args.draft_angle, 0.0, "ruledSurface.draftAngle")?;
    Ok(FlangeSpec {
        base_surface,
        edge: SurfaceEdgeSide::UMax,
        direction: parse_flange_direction(args)?,
        draft_angle_deg,
        length,
        crown: 0.0,
        flip: args.flip,
    })
}

fn parse_flange_direction(args: &RuledSurface) -> Result<FlangeDirection, DomainError> {
    if let Some(pull) =
        parse_vec3_slice(args.pull_direction.as_deref(), "ruledSurface.pullDirection")?.or(
            parse_vec3_slice(args.direction.as_deref(), "ruledSurface.direction")?,
        )
    {
        return Ok(FlangeDirection::PullDirection(pull));
    }
    match args.flange_mode.trim().to_ascii_lowercase().as_str() {
        "" | "none" | "normal" | "draft" | "tangent" => Ok(FlangeDirection::SurfaceNormal),
        other => Err(wire_err(
            "ruledSurface.flangeMode",
            format!("none|draft|normal|tangent, got {other:?}"),
        )),
    }
}

fn build_ruled_from_sketch(
    doc: &PartDocument,
    args: &RuledSurface,
    distance: f64,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let prof = resolve_sketch_curve_input(doc, args.sketch_index, 0, "ruledSurface.sketchIndex")?;
    let dir = ruled_unit_direction(args)?;
    let rail_1 = ruled_linear_rail(prof.curve.control_points[0], dir, distance, args.flip)?;
    let op = SurfacingOperation::Rail {
        profile: prof.curve,
        rail_1,
        rail_2: None,
        crown: 0.0,
        continuity: None,
        parallel: true,
    };
    let refs = SurfacingInputRefs {
        sketch_curve_refs: collect_refs([prof.geom_ref]),
        ..Default::default()
    };
    finalize_with_refs(doc, KIND_RULED_SURFACE, None, op, refs)
}

fn ruled_linear_rail(
    start: [f64; 3],
    dir: [f64; 3],
    dist: f64,
    flip: bool,
) -> Result<NurbsCurve3D, DomainError> {
    let step = if flip { -dist } else { dist };
    let end = [
        start[0] + dir[0] * step,
        start[1] + dir[1] * step,
        start[2] + dir[2] * step,
    ];
    NurbsCurve3D::from_cvs(1, vec![start, end], None).map_err(|e| wire_err(KIND_RULED_SURFACE, e))
}

fn ruled_unit_direction(args: &RuledSurface) -> Result<[f64; 3], DomainError> {
    let raw = parse_vec3_slice(args.direction.as_deref(), "ruledSurface.direction")?
        .unwrap_or([0.0, 0.0, 1.0]);
    let norm = (raw[0] * raw[0] + raw[1] * raw[1] + raw[2] * raw[2]).sqrt();
    if norm <= crate::tolerances::DIRECTION_TOL {
        return Err(wire_err(
            "ruledSurface.direction",
            "non-zero direction vector",
        ));
    }
    Ok([raw[0] / norm, raw[1] / norm, raw[2] / norm])
}

/// Parse `features.add` for canonical `networkSurface`.
pub(crate) fn wire_add_network_surface(
    doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: NetworkSurface =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_NETWORK_SURFACE, e))?;
    let sections = parse_network_sections(args)?;
    let op = SurfacingOperation::Skin {
        sections,
        options: None,
    };
    finalize_with_refs(
        doc,
        KIND_NETWORK_SURFACE,
        None,
        op,
        SurfacingInputRefs::default(),
    )
}

fn parse_network_sections(args: NetworkSurface) -> Result<Vec<NurbsCurve3D>, DomainError> {
    let sections = parse_network_curves(args.u_curves, "networkSurface.uCurves")?;
    if sections.len() < 2 {
        return Err(wire_err("networkSurface.uCurves", "at least 2 U curves"));
    }
    if let Some(v_raw) = args.v_curves.filter(|v| !v.is_empty()) {
        let _ = parse_network_curves(Some(v_raw), "networkSurface.vCurves")?;
    }
    Ok(sections)
}

type RawCurvePointList = Option<Vec<Option<Vec<f64>>>>;
type RawCurveGrid = Option<Vec<RawCurvePointList>>;

fn parse_network_curves(raw: RawCurveGrid, label: &str) -> Result<Vec<NurbsCurve3D>, DomainError> {
    raw.unwrap_or_default()
        .into_iter()
        .enumerate()
        .map(|(i, curve)| build_polyline_nurbs(curve, &format!("{label}[{i}]")))
        .collect()
}

fn build_polyline_nurbs(
    curve: Option<Vec<Option<Vec<f64>>>>,
    label: &str,
) -> Result<NurbsCurve3D, DomainError> {
    let pts = parse_canonical_points(curve, label)?;
    if pts.len() < 2 {
        return Err(wire_err(label, "at least 2 finite 3D points"));
    }
    let deg = 3.min(pts.len() - 1);
    NurbsCurve3D::from_cvs(deg, pts, None).map_err(|e| wire_err(label, e))
}
