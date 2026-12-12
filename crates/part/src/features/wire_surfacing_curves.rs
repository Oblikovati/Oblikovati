// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for F03 3D NURBS curves, keypoint curves, section curves, and Class-A blend curves (#4250, #4261).
//! Dependent curves (`sectionCurve`, `blendCurve`) resolve parent surfaces and curves via
//! canonical `(FeatureId, ReferenceKey)` selectors and record `reads()`.

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingCurveKind, SurfacingInputRefs, SurfacingOperation},
    },
    features::{
        wire_helpers::wire_err,
        wire_surfacing_refs::{
            collect_refs, finalize_with_refs, opt_name, opt_usize, resolve_required_curve,
            resolve_surface_field,
        },
    },
    surfacing::{
        NurbsCurve3D,
        blend_curve::{BlendBetweenCurvesOptions, build_blend_between_curves},
        keypoint_curves::{
            keypoint_arc_three_point, keypoint_circle, keypoint_ellipse, keypoint_line,
        },
        trim_extend::surface_plane_section_curve,
    },
};
use oblikovati_api::wire::featureargs::{KIND_BLEND_CURVE, KIND_CV_CURVE, KIND_EDIT_POINT_CURVE};
use oblikovati_foundation::DomainError;
use serde::Deserialize;
use serde_json::Value;

type ParsedSurfacing = (Option<String>, SurfacingOperation, SurfacingInputRefs);

/// Parse `features.add` for F03 curve kinds (`curve3d`, `cvCurve`, `editPointCurve`, `sectionCurve`, `keypointCurve`, `blendCurve`).
pub(crate) fn wire_add_surfacing_curve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    kind: &str,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let (requested, op, refs) = match kind {
        "curve3d" => parse_curve3d(doc, eval, None, p)?,
        KIND_CV_CURVE => parse_curve3d(doc, eval, Some("cv"), p)?,
        KIND_EDIT_POINT_CURVE => parse_curve3d(doc, eval, Some("editPoint"), p)?,
        "sectionCurve" => parse_curve3d(doc, eval, Some("section"), p)?,
        "keypointCurve" => parse_keypoint_curve(p)?,
        KIND_BLEND_CURVE => parse_blend_curve(doc, eval, p)?,
        other => {
            return Err(wire_err(
                "surfacing curve kind",
                format!(
                    "curve3d|cvCurve|editPointCurve|sectionCurve|keypointCurve|blendCurve, got {other:?}"
                ),
            ));
        }
    };
    finalize_with_refs(doc, kind, requested, op, refs)
}

fn parse_curve3d(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    default_mode: Option<&str>,
    p: &Value,
) -> Result<ParsedSurfacing, DomainError> {
    let mode = p
        .get("mode")
        .and_then(Value::as_str)
        .or(default_mode)
        .map(str::trim)
        .unwrap_or_else(|| infer_curve_mode(p));
    match mode {
        "cv" | KIND_CV_CURVE => build_cv_curve(p),
        "editPoint" | KIND_EDIT_POINT_CURVE | "interpolated" | "interpolate" => {
            build_edit_point_curve(p)
        }
        "section" | "sectionCurve" => build_section_curve(doc, eval, p),
        other => Err(wire_err(
            "curve3d.mode",
            format!("cv|editPoint|section, got {other:?}"),
        )),
    }
}

fn build_cv_curve(p: &Value) -> Result<ParsedSurfacing, DomainError> {
    let args: CurvePointsArgs =
        serde_json::from_value(p.clone()).map_err(|e| wire_err("curve3d (cv)", e))?;
    let curve = match args.curve {
        Some(c) => c,
        None => build_cv_from_points(
            args.control_points,
            args.cvs,
            args.points,
            args.degree,
            args.weights,
            args.knots,
        )?,
    };
    Ok((
        args.name,
        SurfacingOperation::Curve3D {
            kind: SurfacingCurveKind::CvCurve,
            curve,
        },
        SurfacingInputRefs::default(),
    ))
}

fn build_cv_from_points(
    control_points: Vec<[f64; 3]>,
    cvs: Vec<[f64; 3]>,
    points: Vec<[f64; 3]>,
    degree: Option<usize>,
    weights: Option<Vec<f64>>,
    knots: Option<Vec<f64>>,
) -> Result<NurbsCurve3D, DomainError> {
    let picked = pick_points(control_points, cvs, points);
    if picked.len() < 2 {
        return Err(wire_err(
            "curve3d (cv)",
            "curve or at least 2 controlPoints/cvs",
        ));
    }
    let deg = degree.unwrap_or_else(|| 3.min(picked.len() - 1));
    match knots {
        Some(k) => NurbsCurve3D::from_explicit(deg, picked, weights, k)
            .map_err(|e| wire_err("curve3d (cv)", e)),
        None => {
            NurbsCurve3D::from_cvs(deg, picked, weights).map_err(|e| wire_err("curve3d (cv)", e))
        }
    }
}

fn build_edit_point_curve(p: &Value) -> Result<ParsedSurfacing, DomainError> {
    let args: CurvePointsArgs =
        serde_json::from_value(p.clone()).map_err(|e| wire_err("curve3d (editPoint)", e))?;
    let pts = pick_points(args.edit_points, args.points, args.control_points);
    if pts.len() < 2 {
        return Err(wire_err(
            "curve3d (editPoint)",
            "at least 2 editPoints/points",
        ));
    }
    let deg = args.degree.unwrap_or_else(|| 3.min(pts.len() - 1));
    let curve = NurbsCurve3D::interpolate_edit_points(deg, &pts)
        .map_err(|e| wire_err("curve3d (editPoint)", e))?;
    Ok((
        args.name,
        SurfacingOperation::Curve3D {
            kind: SurfacingCurveKind::EditPointCurve,
            curve,
        },
        SurfacingInputRefs::default(),
    ))
}

fn build_section_curve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<ParsedSurfacing, DomainError> {
    let base = resolve_surface_field(
        doc,
        eval,
        p,
        &["baseRef", "targetRef", "baseSurface"],
        "targetFeatureId",
        &["targetFaceKey", "targetBodyKey", "referenceKey", "bodyKey"],
        "curve3d (section)",
    )?;
    let origin: [f64; 3] = req_serde(p, "planeOrigin", "curve3d (section)")?;
    let normal: [f64; 3] = req_serde(p, "planeNormal", "curve3d (section)")?;
    let degree = opt_usize(p, "degree").unwrap_or(3);
    let samples = opt_usize(p, "samples").unwrap_or(25);
    let curve = surface_plane_section_curve(&base.patch, origin, normal, degree, samples)
        .map_err(|e| wire_err("curve3d (section)", e))?;
    let refs = SurfacingInputRefs {
        body_refs: collect_refs([base.geom_ref]),
        ..Default::default()
    };
    Ok((
        opt_name(p),
        SurfacingOperation::Curve3D {
            kind: SurfacingCurveKind::SectionCurve,
            curve,
        },
        refs,
    ))
}

fn parse_keypoint_curve(p: &Value) -> Result<ParsedSurfacing, DomainError> {
    let args: KeypointCurveWireArgs =
        serde_json::from_value(p.clone()).map_err(|e| wire_err("keypointCurve", e))?;
    let curve = build_keypoint_geometry(&args)?;
    Ok((
        args.name,
        SurfacingOperation::Curve3D {
            kind: SurfacingCurveKind::KeypointCurve,
            curve,
        },
        SurfacingInputRefs::default(),
    ))
}

fn build_keypoint_geometry(args: &KeypointCurveWireArgs) -> Result<NurbsCurve3D, DomainError> {
    match args.shape.trim().to_ascii_lowercase().as_str() {
        "" | "line" => build_keypoint_line(args),
        "arc" | "arc3point" => build_keypoint_arc(args),
        "circle" => build_keypoint_circle(args),
        "ellipse" => build_keypoint_ellipse(args),
        other => Err(wire_err(
            "keypointCurve.shape",
            format!("line|arc|circle|ellipse, got {other:?}"),
        )),
    }
}

fn build_keypoint_line(args: &KeypointCurveWireArgs) -> Result<NurbsCurve3D, DomainError> {
    let p0 = args
        .start
        .ok_or_else(|| wire_err("keypointCurve (line)", "start point"))?;
    let p1 = args
        .end
        .ok_or_else(|| wire_err("keypointCurve (line)", "end point"))?;
    keypoint_line(p0, p1).map_err(|e| wire_err("keypointCurve (line)", e))
}

fn build_keypoint_arc(args: &KeypointCurveWireArgs) -> Result<NurbsCurve3D, DomainError> {
    let p0 = args
        .start
        .ok_or_else(|| wire_err("keypointCurve (arc)", "start point"))?;
    let mid = args
        .mid
        .ok_or_else(|| wire_err("keypointCurve (arc)", "mid point"))?;
    let p1 = args
        .end
        .ok_or_else(|| wire_err("keypointCurve (arc)", "end point"))?;
    keypoint_arc_three_point(p0, mid, p1).map_err(|e| wire_err("keypointCurve (arc)", e))
}

fn build_keypoint_circle(args: &KeypointCurveWireArgs) -> Result<NurbsCurve3D, DomainError> {
    let radius = args
        .radius
        .ok_or_else(|| wire_err("keypointCurve (circle)", "positive radius"))?;
    keypoint_circle(
        args.center.unwrap_or([0.0; 3]),
        args.normal.unwrap_or([0.0, 0.0, 1.0]),
        radius,
    )
    .map_err(|e| wire_err("keypointCurve (circle)", e))
}

fn build_keypoint_ellipse(args: &KeypointCurveWireArgs) -> Result<NurbsCurve3D, DomainError> {
    let major = args
        .major_axis
        .ok_or_else(|| wire_err("keypointCurve (ellipse)", "majorAxis vector"))?;
    let minor = args
        .minor_axis
        .ok_or_else(|| wire_err("keypointCurve (ellipse)", "minorAxis vector"))?;
    keypoint_ellipse(args.center.unwrap_or([0.0; 3]), major, minor)
        .map_err(|e| wire_err("keypointCurve (ellipse)", e))
}

fn parse_blend_curve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<ParsedSurfacing, DomainError> {
    let a = resolve_required_curve(doc, eval, p, &["curveARef", "curveA"], "blendCurve.curveA")?;
    let b = resolve_required_curve(doc, eval, p, &["curveBRef", "curveB"], "blendCurve.curveB")?;
    let opts: BlendBetweenCurvesOptions = p
        .get("options")
        .filter(|v| !v.is_null())
        .map(|v| serde_json::from_value(v.clone()))
        .transpose()
        .map_err(|e| wire_err("blendCurve.options", e))?
        .unwrap_or_default();
    let built = build_blend_between_curves(&a.curve, &b.curve, &opts)
        .map_err(|e| wire_err(KIND_BLEND_CURVE, e))?;
    let refs = SurfacingInputRefs {
        sketch_curve_refs: collect_refs([a.geom_ref, b.geom_ref]),
        ..Default::default()
    };
    Ok((
        opt_name(p),
        SurfacingOperation::Curve3D {
            kind: SurfacingCurveKind::BlendCurve,
            curve: built.curve,
        },
        refs,
    ))
}

fn infer_curve_mode(p: &Value) -> &'static str {
    if p.get("curve").is_some() {
        return "cv";
    }
    if p.get("baseSurface").is_some()
        || p.get("baseRef").is_some()
        || p.get("targetFeatureId").is_some()
        || p.get("planeOrigin").is_some()
    {
        return "section";
    }
    let has_edit = |k| {
        p.get(k)
            .and_then(Value::as_array)
            .is_some_and(|a| !a.is_empty())
    };
    if has_edit("editPoints") || has_edit("points") {
        return "editPoint";
    }
    "cv"
}

fn pick_points(a: Vec<[f64; 3]>, b: Vec<[f64; 3]>, c: Vec<[f64; 3]>) -> Vec<[f64; 3]> {
    if !a.is_empty() {
        a
    } else if !b.is_empty() {
        b
    } else {
        c
    }
}

fn req_serde<T: serde::de::DeserializeOwned>(
    p: &Value,
    key: &str,
    label: &str,
) -> Result<T, DomainError> {
    let v = p.get(key).ok_or_else(|| wire_err(label, key))?;
    serde_json::from_value(v.clone()).map_err(|e| wire_err(label, e))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CurvePointsArgs {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    curve: Option<NurbsCurve3D>,
    #[serde(default)]
    control_points: Vec<[f64; 3]>,
    #[serde(default)]
    cvs: Vec<[f64; 3]>,
    #[serde(default)]
    edit_points: Vec<[f64; 3]>,
    #[serde(default)]
    points: Vec<[f64; 3]>,
    #[serde(default)]
    degree: Option<usize>,
    #[serde(default)]
    weights: Option<Vec<f64>>,
    #[serde(default)]
    knots: Option<Vec<f64>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct KeypointCurveWireArgs {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    shape: String,
    #[serde(default)]
    start: Option<[f64; 3]>,
    #[serde(default)]
    mid: Option<[f64; 3]>,
    #[serde(default)]
    end: Option<[f64; 3]>,
    #[serde(default)]
    center: Option<[f64; 3]>,
    #[serde(default)]
    normal: Option<[f64; 3]>,
    #[serde(default)]
    radius: Option<f64>,
    #[serde(default)]
    major_axis: Option<[f64; 3]>,
    #[serde(default)]
    minor_axis: Option<[f64; 3]>,
}
