// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for F03 3D NURBS curves, keypoint curves, section curves, and Class-A blend curves (#4250).

use crate::{
    document::PartDocument,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingCurveKind, SurfacingFeatureDefinition, SurfacingOperation},
    },
    features::wire_helpers::wire_err,
    surfacing::{
        NurbsCurve3D,
        blend_curve::{BlendBetweenCurvesOptions, build_blend_between_curves},
        keypoint_curves::{
            keypoint_arc_three_point, keypoint_circle, keypoint_ellipse, keypoint_line,
        },
        primary_surfaces::NurbsSurfacePatch,
        trim_extend::surface_plane_section_curve,
    },
};
use oblikovati_foundation::DomainError;
use serde::Deserialize;
use serde_json::Value;

/// Parse `features.add` for F03 curve kinds (`curve3d`, `cvCurve`, `editPointCurve`, `sectionCurve`, `keypointCurve`, `blendCurve`).
pub(crate) fn wire_add_surfacing_curve(
    doc: &PartDocument,
    kind: &str,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let (requested, op) = match kind {
        "curve3d" => parse_curve3d(None, p)?,
        "cvCurve" => parse_curve3d(Some("cv"), p)?,
        "editPointCurve" => parse_curve3d(Some("editPoint"), p)?,
        "sectionCurve" => parse_curve3d(Some("section"), p)?,
        "keypointCurve" => parse_keypoint_curve(p)?,
        "blendCurve" => parse_blend_curve(p)?,
        other => {
            return Err(wire_err(
                "surfacing curve kind",
                format!(
                    "curve3d|cvCurve|editPointCurve|sectionCurve|keypointCurve|blendCurve, got {other:?}"
                ),
            ));
        }
    };
    let prefix = op.default_feature_prefix();
    let def = SurfacingFeatureDefinition::new(op).map_err(|e| wire_err(kind, e))?;
    let name = requested
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| format!("{prefix}{}", doc.features().features().len() + 1));
    Ok((name, PartFeatureDefinition::Surfacing(Box::new(def))))
}

fn parse_curve3d(
    default_mode: Option<&str>,
    p: &Value,
) -> Result<(Option<String>, SurfacingOperation), DomainError> {
    let args: Curve3dWireArgs =
        serde_json::from_value(p.clone()).map_err(|e| wire_err("curve3d", e))?;
    let mode = args
        .mode
        .as_deref()
        .or(default_mode)
        .map(str::trim)
        .unwrap_or_else(|| infer_curve_mode(&args));
    match mode {
        "cv" | "cvCurve" => build_cv_curve(args),
        "editPoint" | "editPointCurve" | "interpolated" | "interpolate" => {
            build_edit_point_curve(args)
        }
        "section" | "sectionCurve" => build_section_curve(args),
        other => Err(wire_err(
            "curve3d.mode",
            format!("cv|editPoint|section, got {other:?}"),
        )),
    }
}

fn build_cv_curve(
    args: Curve3dWireArgs,
) -> Result<(Option<String>, SurfacingOperation), DomainError> {
    let curve = match args.curve {
        Some(c) => c,
        None => {
            let cvs = pick_points(args.control_points, args.cvs, args.points);
            if cvs.len() < 2 {
                return Err(wire_err(
                    "curve3d (cv)",
                    "curve or at least 2 controlPoints/cvs",
                ));
            }
            let deg = args.degree.unwrap_or_else(|| 3.min(cvs.len() - 1));
            match args.knots {
                Some(knots) => NurbsCurve3D::from_explicit(deg, cvs, args.weights, knots)
                    .map_err(|e| wire_err("curve3d (cv)", e))?,
                None => NurbsCurve3D::from_cvs(deg, cvs, args.weights)
                    .map_err(|e| wire_err("curve3d (cv)", e))?,
            }
        }
    };
    Ok((
        args.name,
        SurfacingOperation::Curve3D {
            kind: SurfacingCurveKind::CvCurve,
            curve,
        },
    ))
}

fn build_edit_point_curve(
    args: Curve3dWireArgs,
) -> Result<(Option<String>, SurfacingOperation), DomainError> {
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
    ))
}

fn build_section_curve(
    args: Curve3dWireArgs,
) -> Result<(Option<String>, SurfacingOperation), DomainError> {
    let patch = args
        .base_surface
        .ok_or_else(|| wire_err("curve3d (section)", "baseSurface patch"))?;
    let origin = args
        .plane_origin
        .ok_or_else(|| wire_err("curve3d (section)", "planeOrigin"))?;
    let normal = args
        .plane_normal
        .ok_or_else(|| wire_err("curve3d (section)", "planeNormal"))?;
    let degree = args.degree.unwrap_or(3);
    let samples = args.samples.unwrap_or(25);
    let curve = surface_plane_section_curve(&patch, origin, normal, degree, samples)
        .map_err(|e| wire_err("curve3d (section)", e))?;
    Ok((
        args.name,
        SurfacingOperation::Curve3D {
            kind: SurfacingCurveKind::SectionCurve,
            curve,
        },
    ))
}

fn parse_keypoint_curve(p: &Value) -> Result<(Option<String>, SurfacingOperation), DomainError> {
    let args: KeypointCurveWireArgs =
        serde_json::from_value(p.clone()).map_err(|e| wire_err("keypointCurve", e))?;
    let curve = match args.shape.trim().to_ascii_lowercase().as_str() {
        "" | "line" => {
            let p0 = args
                .start
                .ok_or_else(|| wire_err("keypointCurve (line)", "start point"))?;
            let p1 = args
                .end
                .ok_or_else(|| wire_err("keypointCurve (line)", "end point"))?;
            keypoint_line(p0, p1).map_err(|e| wire_err("keypointCurve (line)", e))?
        }
        "arc" | "arc3point" => {
            let p0 = args
                .start
                .ok_or_else(|| wire_err("keypointCurve (arc)", "start point"))?;
            let mid = args
                .mid
                .ok_or_else(|| wire_err("keypointCurve (arc)", "mid point"))?;
            let p1 = args
                .end
                .ok_or_else(|| wire_err("keypointCurve (arc)", "end point"))?;
            keypoint_arc_three_point(p0, mid, p1).map_err(|e| wire_err("keypointCurve (arc)", e))?
        }
        "circle" => {
            let center = args.center.unwrap_or([0.0; 3]);
            let normal = args.normal.unwrap_or([0.0, 0.0, 1.0]);
            let radius = args
                .radius
                .ok_or_else(|| wire_err("keypointCurve (circle)", "positive radius"))?;
            keypoint_circle(center, normal, radius)
                .map_err(|e| wire_err("keypointCurve (circle)", e))?
        }
        "ellipse" => {
            let center = args.center.unwrap_or([0.0; 3]);
            let major = args
                .major_axis
                .ok_or_else(|| wire_err("keypointCurve (ellipse)", "majorAxis vector"))?;
            let minor = args
                .minor_axis
                .ok_or_else(|| wire_err("keypointCurve (ellipse)", "minorAxis vector"))?;
            keypoint_ellipse(center, major, minor)
                .map_err(|e| wire_err("keypointCurve (ellipse)", e))?
        }
        other => {
            return Err(wire_err(
                "keypointCurve.shape",
                format!("line|arc|circle|ellipse, got {other:?}"),
            ));
        }
    };
    Ok((
        args.name,
        SurfacingOperation::Curve3D {
            kind: SurfacingCurveKind::KeypointCurve,
            curve,
        },
    ))
}

fn parse_blend_curve(p: &Value) -> Result<(Option<String>, SurfacingOperation), DomainError> {
    let args: BlendCurveWireArgs =
        serde_json::from_value(p.clone()).map_err(|e| wire_err("blendCurve", e))?;
    let opts = args.options.unwrap_or_default();
    let built = build_blend_between_curves(&args.curve_a, &args.curve_b, &opts)
        .map_err(|e| wire_err("blendCurve", e))?;
    Ok((
        args.name,
        SurfacingOperation::Curve3D {
            kind: SurfacingCurveKind::BlendCurve,
            curve: built.curve,
        },
    ))
}

fn infer_curve_mode(args: &Curve3dWireArgs) -> &'static str {
    if args.curve.is_some() {
        return "cv";
    }
    if args.base_surface.is_some() || args.plane_origin.is_some() {
        return "section";
    }
    if !args.edit_points.is_empty() || !args.points.is_empty() {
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

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Curve3dWireArgs {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    mode: Option<String>,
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
    #[serde(default)]
    base_surface: Option<NurbsSurfacePatch>,
    #[serde(default)]
    plane_origin: Option<[f64; 3]>,
    #[serde(default)]
    plane_normal: Option<[f64; 3]>,
    #[serde(default)]
    samples: Option<usize>,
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

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BlendCurveWireArgs {
    #[serde(default)]
    name: Option<String>,
    curve_a: NurbsCurve3D,
    curve_b: NurbsCurve3D,
    #[serde(default)]
    options: Option<BlendBetweenCurvesOptions>,
}
