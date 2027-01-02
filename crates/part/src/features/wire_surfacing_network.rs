// SPDX-License-Identifier: GPL-2.0-only
//! `features.add` of `networkSurface` (#4251, #4308).
//!
//! The contract has only lists of points. The host also reads `uCurveRefs` and `vCurveRefs`, lists
//! of `SurfacingEntityRef`, so that the surface follows the curves that the user selects. A surface
//! without V curves is a skin, and only this one takes the options of a skin.
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingGeometryRef, SurfacingInputRefs, SurfacingOperation},
    },
    features::{
        surfacing_slices::skin::options_of,
        wire_helpers::wire_err,
        wire_surfacing_refs::{finalize_with_refs, parse_canonical_points, resolve_curve_input},
    },
    surfacing::{NurbsCurve3D, primary_surfaces::SkinOptions},
};
use oblikovati_api::wire::featureargs::{KIND_NETWORK_SURFACE, NetworkSurface, SurfacingEntityRef};
use oblikovati_foundation::DomainError;
use serde_json::Value;

const ONLY_SKIN: &str = "no V curves, because the options are for a skin";

/// The curves of one direction, and their references when the user selected them.
type CurveSet = (Vec<NurbsCurve3D>, Vec<SurfacingGeometryRef>);

fn network_input_refs(
    refs: Vec<SurfacingGeometryRef>,
    total: usize,
) -> Result<SurfacingInputRefs, DomainError> {
    if ![0, total].contains(&refs.len()) {
        return Err(wire_err(
            KIND_NETWORK_SURFACE,
            "all curves as points, or all as references",
        ));
    }
    Ok(SurfacingInputRefs {
        sketch_curve_refs: refs,
        ..Default::default()
    })
}

/// Parse `features.add` for canonical `networkSurface`.
pub(crate) fn wire_add_network_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: NetworkSurface =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_NETWORK_SURFACE, e))?;
    let (u_curves, mut refs) = curve_set(doc, eval, (p, "uCurveRefs"), args.u_curves)?;
    let (v_curves, v_refs) = curve_set(doc, eval, (p, "vCurveRefs"), args.v_curves)?;
    refs.extend(v_refs);
    let input_refs = network_input_refs(refs, u_curves.len() + v_curves.len())?;
    let options = options_of(doc, p)?;
    let op = network_op((u_curves, v_curves), options)?;
    finalize_with_refs(doc, KIND_NETWORK_SURFACE, op, input_refs)
}

fn network_op(
    (u_curves, v_curves): (Vec<NurbsCurve3D>, Vec<NurbsCurve3D>),
    options: Option<SkinOptions>,
) -> Result<SurfacingOperation, DomainError> {
    match v_curves.len() {
        _ if u_curves.len() < 2 => Err(wire_err("networkSurface.uCurves", "at least 2 U curves")),
        0 => Ok(SurfacingOperation::Skin {
            sections: u_curves,
            options,
        }),
        _ if options.is_some() => Err(wire_err("networkSurface.vCurves", ONLY_SKIN)),
        1 => Err(wire_err("networkSurface.vCurves", "at least 2 V curves")),
        _ => Ok(SurfacingOperation::Network {
            u_curves,
            v_curves,
            crown: 0.0,
        }),
    }
}

fn curve_set(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    (args, key): (&Value, &str),
    points: RawCurveGrid,
) -> Result<CurveSet, DomainError> {
    let Some(selected) = args.get(key).filter(|v| !v.is_null()) else {
        let curves = parse_network_curves(points, &format!("networkSurface.{key}"))?;
        return Ok((curves, Vec::new()));
    };
    let label = format!("networkSurface.{key} {selected}");
    let items: Vec<SurfacingEntityRef> =
        serde_json::from_value(selected.clone()).map_err(|c| wire_err(&label, c))?;
    resolve_curve_set_items(doc, eval, &items, &label)
}

fn resolve_curve_set_items(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    items: &[SurfacingEntityRef],
    label: &str,
) -> Result<CurveSet, DomainError> {
    let mut set = CurveSet::default();
    for item in items {
        let found = resolve_curve_input(doc, eval, item, label)?;
        set.0.push(found.curve.normalized_domain());
        set.1.extend(found.geom_ref);
    }
    Ok(set)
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
