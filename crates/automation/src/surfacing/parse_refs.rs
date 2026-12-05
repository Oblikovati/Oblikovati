// SPDX-License-Identifier: GPL-2.0-only
//! Sub-parsers for primitive options and document-geometry-referenced surfacing tools
//! (S1–S3, S7, S14, S15, S21, S28).

use super::wire::*;
use super::wire_refs::{into_curve_refs, into_surface_refs};
use super::*;
use oblikovati_api::Error;
use oblikovati_model::{
    feature::surfacing_feature::{
        SurfaceTrimTool, SurfacingGeometryRef, SurfacingInputRefs, SurfacingOperation,
        resolve_curve_ref, resolve_surface_body_ref, resolve_surface_ref,
    },
    history::DocumentSnapshot,
    surfacing::{
        ContinuityOrder, NurbsCurve3D,
        fillets_blends::{FilletTrimType, SurfaceFilletMode, SurfaceFilletSpec},
        primary_surfaces::{NurbsSurfacePatch, SkinCrownMode, SkinOptions},
    },
};

pub(super) fn resolve_curves(
    snapshot: &DocumentSnapshot,
    refs: &[SurfacingGeometryRef],
) -> Result<Vec<NurbsCurve3D>, Error> {
    refs.iter()
        .map(|r| resolve_curve_ref(snapshot, r).map_err(Error))
        .collect()
}

pub(super) fn resolve_first_surface(
    snapshot: &DocumentSnapshot,
    inline: Option<NurbsSurfacePatch>,
    body_refs: &[SurfacingGeometryRef],
    face_refs: &[SurfacingGeometryRef],
    label: &str,
) -> Result<NurbsSurfacePatch, Error> {
    if let Some(surf) = inline {
        return Ok(surf);
    }
    if let Some(r) = body_refs.first().or_else(|| face_refs.first()) {
        return resolve_surface_ref(snapshot, r).map_err(Error);
    }
    Err(Error(format!(
        "{label}: missing baseSurface (or bodyRefs/faceRefs)"
    )))
}

pub(super) fn refs_bag(
    sketch_curve_refs: Vec<SurfacingGeometryRef>,
    body_refs: Vec<SurfacingGeometryRef>,
    face_refs: Vec<SurfacingGeometryRef>,
) -> SurfacingInputRefs {
    SurfacingInputRefs {
        sketch_curve_refs,
        body_refs,
        face_refs,
        ..Default::default()
    }
}

pub(super) fn parse_skin(
    snapshot: &DocumentSnapshot,
    args: WireSkinArgs,
) -> Result<(SurfacingOperation, SurfacingInputRefs, Option<String>), Error> {
    let curve_refs = into_curve_refs(args.sketch_curve_refs, args.curve_refs);
    let sections = if !args.sections.is_empty() {
        args.sections
    } else if !curve_refs.is_empty() {
        resolve_curves(snapshot, &curve_refs)?
    } else {
        Vec::new()
    };
    let has_opts = args.crown.is_some()
        || args.crown_mode.is_some()
        || args.topology.is_some()
        || args.rebuild.is_some()
        || args.min_span_length.is_some();
    let options = if has_opts {
        let mut opts = SkinOptions::default();
        let crown_val = args.crown.unwrap_or(0.0);
        opts.crown = match args.crown_mode.as_deref().map(str::trim) {
            Some("off") => SkinCrownMode::Off,
            Some("absolute") => SkinCrownMode::Absolute(crown_val),
            Some("proportional") => SkinCrownMode::Proportional(crown_val),
            None if args.crown.is_some() => SkinCrownMode::Proportional(crown_val),
            None => SkinCrownMode::Off,
            Some(other) => {
                return Err(Error(format!(
                    "skin crownMode {other:?}: expected \"off\", \"proportional\", or \"absolute\""
                )));
            }
        };
        if let Some(topo) = args.topology {
            opts.topology = topo;
        }
        if let Some(reb) = args.rebuild {
            opts.rebuild_spans = reb.into_spans();
        }
        if let Some(min_len) = args.min_span_length {
            opts.min_span_length = min_len;
        }
        Some(opts)
    } else {
        None
    };
    let refs = refs_bag(curve_refs, Vec::new(), Vec::new());
    Ok((
        SurfacingOperation::Skin { sections, options },
        refs,
        args.name,
    ))
}

pub(super) fn parse_rail(
    snapshot: &DocumentSnapshot,
    args: WireRailArgs,
) -> Result<(SurfacingOperation, SurfacingInputRefs, Option<String>), Error> {
    let curve_refs = into_curve_refs(args.sketch_curve_refs, args.curve_refs);
    let resolved = resolve_curves(snapshot, &curve_refs)?;
    let profile = args
        .profile
        .or_else(|| resolved.first().cloned())
        .ok_or_else(|| Error("rail: missing profile or curveRefs/sketchCurveRefs[0]".into()))?;
    let rail_1 = args
        .rail_1
        .or_else(|| resolved.get(1).cloned())
        .ok_or_else(|| Error("rail: missing rail1 or curveRefs/sketchCurveRefs[1]".into()))?;
    let rail_2 = args.rail_2.or_else(|| resolved.get(2).cloned());
    let refs = refs_bag(curve_refs, Vec::new(), Vec::new());
    Ok((
        SurfacingOperation::Rail {
            profile,
            rail_1,
            rail_2,
            crown: 0.0,
            continuity: None,
            parallel: false,
        },
        refs,
        args.name,
    ))
}

pub(super) fn parse_square(
    snapshot: &DocumentSnapshot,
    args: WireSquareArgs,
) -> Result<(SurfacingOperation, SurfacingInputRefs, Option<String>), Error> {
    let curve_refs = into_curve_refs(args.sketch_curve_refs, args.curve_refs);
    let resolved = resolve_curves(snapshot, &curve_refs)?;
    let c0 = args
        .c0
        .or_else(|| resolved.first().cloned())
        .ok_or_else(|| Error("square: missing c0 or curveRefs/sketchCurveRefs[0]".into()))?;
    let c1 = args
        .c1
        .or_else(|| resolved.get(1).cloned())
        .ok_or_else(|| Error("square: missing c1 or curveRefs/sketchCurveRefs[1]".into()))?;
    let d0 = args
        .d0
        .or_else(|| resolved.get(2).cloned())
        .ok_or_else(|| Error("square: missing d0 or curveRefs/sketchCurveRefs[2]".into()))?;
    let d1 = args
        .d1
        .or_else(|| resolved.get(3).cloned())
        .ok_or_else(|| Error("square: missing d1 or curveRefs/sketchCurveRefs[3]".into()))?;
    let refs = refs_bag(curve_refs, Vec::new(), Vec::new());
    Ok((
        SurfacingOperation::Square {
            c0,
            c1,
            d0,
            d1,
            crown: 0.0,
            boundary_continuity: None,
        },
        refs,
        args.name,
    ))
}

pub(super) fn parse_fillet(
    snapshot: &DocumentSnapshot,
    args: WireSurfaceFilletArgs,
    spec_explicit_flips: (Option<bool>, Option<bool>),
) -> Result<(SurfacingOperation, SurfacingInputRefs, Option<String>), Error> {
    let body_refs = into_surface_refs(args.body_refs);
    let face_refs = into_surface_refs(args.face_refs);
    let (mut spec, explicit_a, explicit_b) = if let Some(spec) = args.spec {
        let exp_a = args.flip_normal_a.or(spec_explicit_flips.0);
        let exp_b = args.flip_normal_b.or(spec_explicit_flips.1);
        (spec, exp_a, exp_b)
    } else {
        let all_refs: Vec<&SurfacingGeometryRef> = body_refs.iter().chain(&face_refs).collect();
        if all_refs.len() < 2 {
            return Err(Error(
                "surfaceFillet: provide spec or at least 2 bodyRefs/faceRefs".into(),
            ));
        }
        let surface_a = resolve_surface_ref(snapshot, all_refs[0]).map_err(Error)?;
        let surface_b = resolve_surface_ref(snapshot, all_refs[1]).map_err(Error)?;
        let mode = args.mode.unwrap_or(SurfaceFilletMode::Circular);
        let spec = SurfaceFilletSpec {
            surface_a,
            surface_b,
            mode,
            radius: args.radius.unwrap_or(1.0),
            radius_law: None,
            form_factor: args.form_factor.unwrap_or(1.0),
            continuity: args.continuity.unwrap_or(ContinuityOrder::G1Tangent),
            trim_type: args.trim_type.unwrap_or(FilletTrimType::None),
            flip_normal_a: args.flip_normal_a.unwrap_or(false),
            flip_normal_b: args.flip_normal_b.unwrap_or(false),
            u_samples: args.u_samples.unwrap_or(9),
        };
        (spec, args.flip_normal_a, args.flip_normal_b)
    };
    if explicit_a.is_none() || explicit_b.is_none() {
        spec.resolve_normal_orientation(explicit_a, explicit_b)
            .map_err(Error)?;
    } else {
        spec.flip_normal_a = explicit_a.unwrap_or(spec.flip_normal_a);
        spec.flip_normal_b = explicit_b.unwrap_or(spec.flip_normal_b);
    }
    let refs = refs_bag(Vec::new(), body_refs, face_refs);
    Ok((
        SurfacingOperation::SurfaceFillet {
            spec: Box::new(spec),
        },
        refs,
        args.name,
    ))
}

pub(super) fn parse_trim(
    snapshot: &DocumentSnapshot,
    args: WireTrimSurfaceArgs,
) -> Result<(SurfacingOperation, SurfacingInputRefs, Option<String>), Error> {
    let body_refs = into_surface_refs(args.body_refs);
    let face_refs = into_surface_refs(args.face_refs);
    let curve_refs = into_curve_refs(args.sketch_curve_refs, args.curve_refs);
    let (base_surface, base_body) = if let Some(surf) = args.base_surface {
        (surf, None)
    } else if let Some(r) = body_refs.first().or_else(|| face_refs.first()) {
        let (surf, body) = resolve_surface_body_ref(snapshot, r).map_err(Error)?;
        (surf, body.map(Box::new))
    } else {
        return Err(Error(format!(
            "{KIND_TRIM_SURFACE}: missing baseSurface (or bodyRefs/faceRefs)"
        )));
    };
    let tool = match args.tool {
        Some(t) => t,
        None => {
            let r = curve_refs.first().ok_or_else(|| {
                Error("trimSurface: missing tool or curveRefs/sketchCurveRefs".into())
            })?;
            let curve = resolve_curve_ref(snapshot, r).map_err(Error)?;
            SurfaceTrimTool::Curve3D {
                curve,
                direction: None,
            }
        }
    };
    let refs = refs_bag(curve_refs, body_refs, face_refs);
    Ok((
        SurfacingOperation::TrimSurface {
            base_surface,
            base_body,
            tool,
            keep: args.keep,
        },
        refs,
        args.name,
    ))
}

pub(super) fn parse_align(
    snapshot: &DocumentSnapshot,
    args: WireAlignSurfaceArgs,
) -> Result<(SurfacingOperation, SurfacingInputRefs, Option<String>), Error> {
    let body_refs = into_surface_refs(args.body_refs);
    let face_refs = into_surface_refs(args.face_refs);
    let all_refs: Vec<&SurfacingGeometryRef> = body_refs.iter().chain(&face_refs).collect();
    let master_surface = match args.master_surface {
        Some(s) => s,
        None => resolve_surface_ref(
            snapshot,
            all_refs.first().ok_or_else(|| {
                Error("alignSurface: missing masterSurface or bodyRefs[0]".into())
            })?,
        )
        .map_err(Error)?,
    };
    let slave_surface = match args.slave_surface {
        Some(s) => s,
        None => resolve_surface_ref(
            snapshot,
            all_refs
                .get(1)
                .ok_or_else(|| Error("alignSurface: missing slaveSurface or bodyRefs[1]".into()))?,
        )
        .map_err(Error)?,
    };
    let refs = refs_bag(Vec::new(), body_refs, face_refs);
    Ok((
        SurfacingOperation::AlignSurface {
            master_surface,
            master_edge: args.master_edge,
            slave_surface,
            slave_edge: args.slave_edge,
            continuity: args.continuity,
            gap: args.gap,
            options: None,
        },
        refs,
        args.name,
    ))
}

pub(super) fn parse_primitive(
    args: &WireSurfacePrimitiveArgs,
) -> Result<SurfacingOperation, Error> {
    match args.primitive.trim() {
        "plane" => Ok(SurfacingOperation::PrimitivePlane {
            origin: args.origin.unwrap_or([0.0, 0.0, 0.0]),
            u_axis: args.u_axis.unwrap_or([1.0, 0.0, 0.0]),
            v_axis: args.v_axis.unwrap_or([0.0, 1.0, 0.0]),
            width: args
                .width
                .ok_or_else(|| Error("surfacePrimitive plane: missing width".into()))?,
            height: args
                .height
                .ok_or_else(|| Error("surfacePrimitive plane: missing height".into()))?,
            degree: args.degree,
            spans: args.spans,
        }),
        "cylinder" => Ok(SurfacingOperation::PrimitiveCylinder {
            origin: args.origin.unwrap_or([0.0, 0.0, 0.0]),
            axis: args.axis.unwrap_or([0.0, 0.0, 1.0]),
            radius: args
                .radius
                .ok_or_else(|| Error("surfacePrimitive cylinder: missing radius".into()))?,
            height: args
                .height
                .ok_or_else(|| Error("surfacePrimitive cylinder: missing height".into()))?,
            degree: args.degree,
            spans: args.spans,
            sweep: args.sweep,
            caps: args.caps.map(|c| c.into_count(2)),
        }),
        "sphere" => Ok(SurfacingOperation::PrimitiveSphere {
            center: args.center.or(args.origin).unwrap_or([0.0, 0.0, 0.0]),
            radius: args
                .radius
                .ok_or_else(|| Error("surfacePrimitive sphere: missing radius".into()))?,
            degree: args.degree,
            spans: args.spans,
            sweep: args.sweep,
        }),
        "cone" => {
            let top_radius = args.top_radius.unwrap_or(0.0);
            let default_caps = if top_radius > 1e-9 { 2 } else { 1 };
            Ok(SurfacingOperation::PrimitiveCone {
                origin: args.origin.unwrap_or([0.0, 0.0, 0.0]),
                axis: args.axis.unwrap_or([0.0, 0.0, 1.0]),
                bottom_radius: args
                    .bottom_radius
                    .ok_or_else(|| Error("surfacePrimitive cone: missing bottomRadius".into()))?,
                top_radius,
                height: args
                    .height
                    .ok_or_else(|| Error("surfacePrimitive cone: missing height".into()))?,
                degree: args.degree,
                spans: args.spans,
                sweep: args.sweep,
                caps: args.caps.map(|c| c.into_count(default_caps)),
            })
        }
        "torus" => Ok(SurfacingOperation::PrimitiveTorus {
            center: args.center.or(args.origin).unwrap_or([0.0, 0.0, 0.0]),
            axis: args.axis.unwrap_or([0.0, 0.0, 1.0]),
            major_radius: args
                .major_radius
                .ok_or_else(|| Error("surfacePrimitive torus: missing majorRadius".into()))?,
            minor_radius: args
                .minor_radius
                .ok_or_else(|| Error("surfacePrimitive torus: missing minorRadius".into()))?,
            degree: args.degree,
            spans: args.spans,
            sweep: args.sweep,
        }),
        "cube" => {
            let sx = args
                .size_x
                .or(args.width)
                .ok_or_else(|| Error("surfacePrimitive cube: missing width or sizeX".into()))?;
            let sy = args.size_y.or(args.depth).unwrap_or(sx);
            let sz = args.size_z.or(args.height).unwrap_or(sx);
            let origin = match (args.origin, args.center) {
                (Some(o), _) => o,
                (None, Some(c)) => [c[0] - 0.5 * sx, c[1] - 0.5 * sy, c[2] - 0.5 * sz],
                (None, None) => [0.0, 0.0, 0.0],
            };
            Ok(SurfacingOperation::PrimitiveCube {
                origin,
                size_x: sx,
                size_y: sy,
                size_z: sz,
                degree: args.degree,
                spans: args.spans,
            })
        }
        other => Err(Error(format!(
            "surfacePrimitive {other:?}: expected \"plane\", \"cylinder\", \"sphere\", \"cone\", \"torus\", or \"cube\""
        ))),
    }
}
