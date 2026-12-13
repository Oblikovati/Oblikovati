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
        primary_surfaces::{NurbsSurfacePatch, skin_surface},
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
    let refs = SurfacingInputRefs {
        sketch_curve_refs: collect_refs([prof.geom_ref]),
        ..Default::default()
    };
    finalize_with_refs(
        doc,
        KIND_RULED_SURFACE,
        None,
        ruled_rail_op(prof.curve, rail_1),
        refs,
    )
}

fn ruled_rail_op(profile: NurbsCurve3D, rail_1: NurbsCurve3D) -> SurfacingOperation {
    SurfacingOperation::Rail {
        profile,
        rail_1,
        rail_2: None,
        crown: 0.0,
        continuity: None,
        parallel: true,
    }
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
    let op = build_network_surface_op(args)?;
    finalize_with_refs(
        doc,
        KIND_NETWORK_SURFACE,
        None,
        op,
        SurfacingInputRefs::default(),
    )
}

fn build_network_surface_op(args: NetworkSurface) -> Result<SurfacingOperation, DomainError> {
    let u_curves = parse_network_curves(args.u_curves, "networkSurface.uCurves")?;
    if u_curves.len() < 2 {
        return Err(wire_err("networkSurface.uCurves", "at least 2 U curves"));
    }
    let Some(v_raw) = args.v_curves.filter(|v| !v.is_empty()) else {
        return Ok(SurfacingOperation::Skin {
            sections: u_curves,
            options: None,
        });
    };
    let v_curves = parse_network_curves(Some(v_raw), "networkSurface.vCurves")?;
    if v_curves.len() < 2 {
        return Err(wire_err("networkSurface.vCurves", "at least 2 V curves"));
    }
    build_gordon_network_op(u_curves, v_curves)
}

fn build_gordon_network_op(
    u_curves: Vec<NurbsCurve3D>,
    v_curves: Vec<NurbsCurve3D>,
) -> Result<SurfacingOperation, DomainError> {
    if u_curves.len() == 2 && v_curves.len() == 2 {
        return two_by_two_square_op(u_curves, v_curves);
    }
    let sections = build_gordon_sections(&u_curves, &v_curves)?;
    Ok(SurfacingOperation::Skin {
        sections,
        options: None,
    })
}

fn two_by_two_square_op(
    u: Vec<NurbsCurve3D>,
    v: Vec<NurbsCurve3D>,
) -> Result<SurfacingOperation, DomainError> {
    let err = |k| wire_err(k, "exactly 2 curves");
    let [c0, c1] = u.try_into().map_err(|_| err("networkSurface.uCurves"))?;
    let [d0, d1] = v.try_into().map_err(|_| err("networkSurface.vCurves"))?;
    Ok(SurfacingOperation::Square {
        c0,
        c1,
        d0,
        d1,
        crown: 0.0,
        boundary_continuity: None,
    })
}

fn build_gordon_sections(
    u_curves: &[NurbsCurve3D],
    v_curves: &[NurbsCurve3D],
) -> Result<Vec<NurbsCurve3D>, DomainError> {
    let u_norm: Vec<_> = u_curves
        .iter()
        .map(NurbsCurve3D::normalized_domain)
        .collect();
    let v_norm: Vec<_> = v_curves
        .iter()
        .map(NurbsCurve3D::normalized_domain)
        .collect();
    let s_u = skin_surface(&u_norm).map_err(|e| wire_err(KIND_NETWORK_SURFACE, e))?;
    let s_v = skin_surface(&v_norm).map_err(|e| wire_err(KIND_NETWORK_SURFACE, e))?;
    let s_uv = build_gordon_intersection_patch(&u_norm, &v_norm)?;
    let nu = s_u.poles_u().max(v_norm.len()).max(5);
    let nv = s_v.poles_u().max(u_norm.len()).max(5);
    sample_gordon_grid(&s_u, &s_v, &s_uv, nu, nv)
}

fn sample_gordon_grid(
    s_u: &NurbsSurfacePatch,
    s_v: &NurbsSurfacePatch,
    s_uv: &NurbsSurfacePatch,
    nu: usize,
    nv: usize,
) -> Result<Vec<NurbsCurve3D>, DomainError> {
    let deg = 3.min(nu - 1);
    (0..nv)
        .map(|iv| {
            let v = (iv as f64) / ((nv - 1) as f64);
            let row: Vec<_> = (0..nu)
                .map(|iu| gordon_pt(s_u, s_v, s_uv, (iu as f64) / ((nu - 1) as f64), v))
                .collect();
            NurbsCurve3D::interpolate_edit_points(deg, &row)
                .map_err(|e| wire_err(KIND_NETWORK_SURFACE, e))
        })
        .collect()
}

fn gordon_pt(
    s_u: &NurbsSurfacePatch,
    s_v: &NurbsSurfacePatch,
    s_uv: &NurbsSurfacePatch,
    u: f64,
    v: f64,
) -> [f64; 3] {
    let (a, b, c) = (s_u.eval(u, v), s_v.eval(v, u), s_uv.eval(u, v));
    [a[0] + b[0] - c[0], a[1] + b[1] - c[1], a[2] + b[2] - c[2]]
}

fn build_gordon_intersection_patch(
    u_norm: &[NurbsCurve3D],
    v_norm: &[NurbsCurve3D],
) -> Result<NurbsSurfacePatch, DomainError> {
    let (u_p, v_p) = (chord_params_across(v_norm), chord_params_across(u_norm));
    let deg_u = (v_norm.len() - 1).min(3);
    let t_curves = u_norm
        .iter()
        .zip(&v_p)
        .map(|(uc, &vi)| {
            let pts = intersection_row_points(uc, v_norm, &u_p, vi);
            NurbsCurve3D::interpolate_edit_points(deg_u, &pts)
                .map_err(|e| wire_err(KIND_NETWORK_SURFACE, e))
        })
        .collect::<Result<Vec<_>, _>>()?;
    skin_surface(&t_curves).map_err(|e| wire_err(KIND_NETWORK_SURFACE, e))
}

fn intersection_row_points(
    u_curve: &NurbsCurve3D,
    v_norm: &[NurbsCurve3D],
    u_params: &[f64],
    vi: f64,
) -> Vec<[f64; 3]> {
    v_norm
        .iter()
        .zip(u_params)
        .map(|(vc, &uj)| {
            let (a, b) = (u_curve.eval(uj), vc.eval(vi));
            [
                0.5 * (a[0] + b[0]),
                0.5 * (a[1] + b[1]),
                0.5 * (a[2] + b[2]),
            ]
        })
        .collect()
}

fn chord_params_across(curves: &[NurbsCurve3D]) -> Vec<f64> {
    let k = curves.len();
    let chords: Vec<f64> = (1..k)
        .map(|s| curve_sep(&curves[s - 1], &curves[s]))
        .collect();
    let total: f64 = chords.iter().sum();
    if total <= crate::tolerances::SINGULARITY_TOL {
        return (0..k).map(|i| (i as f64) / ((k - 1) as f64)).collect();
    }
    let (mut params, mut acc) = (vec![0.0; k], 0.0);
    for (s, &len) in chords.iter().enumerate() {
        acc += len;
        params[s + 1] = acc / total;
    }
    params[k - 1] = 1.0;
    params
}

fn curve_sep(a: &NurbsCurve3D, b: &NurbsCurve3D) -> f64 {
    [0.0, 0.5, 1.0]
        .iter()
        .map(|&t| {
            let (p, q) = (a.eval(t), b.eval(t));
            ((q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2) + (q[2] - p[2]).powi(2)).sqrt()
        })
        .sum::<f64>()
        / 3.0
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
