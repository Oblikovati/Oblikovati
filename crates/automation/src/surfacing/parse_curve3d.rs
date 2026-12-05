// SPDX-License-Identifier: GPL-2.0-only
//! Argument parser for first-class `curve3d` / `cvCurve` / `editPointCurve` / `sectionCurve`
//! `features.add` calls (CAR-06; #4250).

use super::parse_refs::{refs_bag, resolve_first_surface};
use super::wire_refs::{WireCurve3dArgs, into_surface_refs};
use oblikovati_api::Error;
use oblikovati_model::{
    feature::surfacing_feature::{
        SurfacingCurveKind, SurfacingInputRefs, SurfacingOperation, resolve_work_plane_ref,
    },
    history::DocumentSnapshot,
    surfacing::{NurbsCurve3D, trim_extend::surface_plane_section_curve},
};

pub(super) fn parse_curve3d(
    snapshot: &DocumentSnapshot,
    default_mode: Option<&str>,
    args: WireCurve3dArgs,
) -> Result<(SurfacingOperation, SurfacingInputRefs, Option<String>), Error> {
    let raw_mode = args.mode.as_deref().or(default_mode).map(str::trim);
    let mode = match raw_mode {
        Some(m) => m,
        None => infer_curve_mode(&args),
    };
    let body_refs = into_surface_refs(args.body_refs);
    let face_refs = into_surface_refs(args.face_refs);

    match mode {
        "cv" | "cvCurve" => {
            let curve = if let Some(c) = args.curve {
                c
            } else {
                let cvs = if !args.control_points.is_empty() {
                    args.control_points
                } else if !args.cvs.is_empty() {
                    args.cvs
                } else {
                    args.points
                };
                if cvs.len() < 2 {
                    return Err(Error(
                        "curve3d (cv): provide curve or at least 2 controlPoints/cvs".into(),
                    ));
                }
                let deg = args.degree.unwrap_or_else(|| 3.min(cvs.len() - 1));
                if let Some(knots) = args.knots {
                    NurbsCurve3D::from_explicit(deg, cvs, args.weights, knots).map_err(Error)?
                } else {
                    NurbsCurve3D::from_cvs(deg, cvs, args.weights).map_err(Error)?
                }
            };
            Ok((
                SurfacingOperation::Curve3D {
                    kind: SurfacingCurveKind::CvCurve,
                    curve,
                },
                SurfacingInputRefs::default(),
                args.name,
            ))
        }
        "editPoint" | "editPointCurve" | "interpolated" | "interpolate" => {
            let pts = if !args.edit_points.is_empty() {
                args.edit_points
            } else if !args.points.is_empty() {
                args.points
            } else {
                args.control_points
            };
            if pts.len() < 2 {
                return Err(Error(
                    "curve3d (editPoint): provide at least 2 points/editPoints".into(),
                ));
            }
            let deg = args.degree.unwrap_or_else(|| 3.min(pts.len() - 1));
            let curve = NurbsCurve3D::interpolate_edit_points(deg, &pts).map_err(Error)?;
            Ok((
                SurfacingOperation::Curve3D {
                    kind: SurfacingCurveKind::EditPointCurve,
                    curve,
                },
                SurfacingInputRefs::default(),
                args.name,
            ))
        }
        "section" | "sectionCurve" => {
            let patch = resolve_first_surface(
                snapshot,
                args.base_surface,
                &body_refs,
                &face_refs,
                "curve3d (section)",
            )?;
            let mut wp_geom_ref = None;
            let (plane_origin, plane_normal) = match (args.plane_origin, args.plane_normal) {
                (Some(origin), Some(normal)) => (origin, normal),
                _ => {
                    let wp = args.work_plane_ref.ok_or_else(|| {
                        Error(
                            "curve3d (section): provide planeOrigin + planeNormal or workPlaneRef"
                                .into(),
                        )
                    })?;
                    let r = wp.into_geometry_ref();
                    let resolved = resolve_work_plane_ref(snapshot, &r).map_err(Error)?;
                    wp_geom_ref = Some(r);
                    resolved
                }
            };
            let degree = args.degree.unwrap_or(3);
            let samples = args.samples.unwrap_or(25);
            let curve =
                surface_plane_section_curve(&patch, plane_origin, plane_normal, degree, samples)
                    .map_err(|e| Error(e.to_string()))?;
            let mut face_refs = face_refs;
            if let Some(wp) = wp_geom_ref {
                face_refs.push(wp);
            }
            let refs = refs_bag(Vec::new(), body_refs, face_refs);
            Ok((
                SurfacingOperation::Curve3D {
                    kind: SurfacingCurveKind::SectionCurve,
                    curve,
                },
                refs,
                args.name,
            ))
        }
        other => Err(Error(format!(
            "curve3d mode {other:?}: expected \"cv\", \"editPoint\", \"interpolated\", or \"section\""
        ))),
    }
}

fn infer_curve_mode(args: &WireCurve3dArgs) -> &'static str {
    if args.curve.is_some() {
        return "cv";
    }
    if args.base_surface.is_some()
        || !args.body_refs.is_empty()
        || !args.face_refs.is_empty()
        || args.plane_origin.is_some()
        || args.work_plane_ref.is_some()
    {
        return "section";
    }
    if !args.edit_points.is_empty() || !args.points.is_empty() {
        return "editPoint";
    }
    "cv"
}
