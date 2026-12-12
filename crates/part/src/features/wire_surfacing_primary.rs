// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for F04 primary surface generation: rail, square, surfaceRevolve,
//! all 6 surface primitives, setPlanar, and surfaceOffset (#4251, #4261).
//! All curve and surface inputs resolve via canonical `(FeatureId, ReferenceKey)`
//! / `oblikovati_api::wire::featureargs::SurfacingEntityRef` selectors and record `reads()`.

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingInputRefs, SurfacingOperation},
    },
    features::{
        wire_helpers::wire_err,
        wire_surfacing_refs::{
            collect_refs, finalize_with_refs, opt_bool, opt_f64, opt_name, opt_str, opt_usize,
            opt_vec3, parse_length_value, resolve_latest_surface_input, resolve_optional_curve,
            resolve_required_curve, resolve_surface_field,
        },
    },
    surfacing::ContinuityOrder,
};
use oblikovati_api::wire::featureargs::KIND_SURFACE_OFFSET;
use oblikovati_foundation::DomainError;
use serde_json::Value;

type ParsedSurfacing = (Option<String>, SurfacingOperation, SurfacingInputRefs);

/// Parse `features.add` for F04 primary surfacing kinds (`rail`, `square`, `surfaceRevolve`,
/// `surfacePrimitive`, `setPlanar`, `surfaceOffset`).
pub(crate) fn wire_add_surfacing_primary(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    kind: &str,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let (requested, op, refs) = match kind {
        "rail" => parse_rail(doc, eval, p)?,
        "square" => parse_square(doc, eval, p)?,
        "surfaceRevolve" => parse_revolve(doc, eval, p)?,
        "surfacePrimitive" => parse_primitive(p)?,
        "setPlanar" => parse_set_planar(doc, eval, p)?,
        KIND_SURFACE_OFFSET => parse_surface_offset(doc, eval, p)?,
        other => {
            return Err(wire_err(
                "primary surfacing kind",
                format!(
                    "rail|square|surfaceRevolve|surfacePrimitive|setPlanar|surfaceOffset, got {other:?}"
                ),
            ));
        }
    };
    finalize_with_refs(doc, kind, requested, op, refs)
}

fn parse_rail(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<ParsedSurfacing, DomainError> {
    let prof = resolve_required_curve(doc, eval, p, &["profileRef", "profile"], "rail.profile")?;
    let rail_1 = resolve_required_curve(doc, eval, p, &["rail1Ref", "rail1"], "rail.rail1")?;
    let rail_2 = resolve_optional_curve(doc, eval, p, &["rail2Ref", "rail2"], "rail.rail2")?;
    let (r2_curve, r2_ref) = match rail_2 {
        Some(r) => (Some(r.curve), r.geom_ref),
        None => (None, None),
    };
    let op = SurfacingOperation::Rail {
        profile: prof.curve,
        rail_1: rail_1.curve,
        rail_2: r2_curve,
        crown: opt_f64(p, "crown").unwrap_or(0.0),
        continuity: opt_continuity(p, "continuity")?,
        parallel: opt_bool(p, "parallel").unwrap_or(false),
    };
    let refs = SurfacingInputRefs {
        sketch_curve_refs: collect_refs([prof.geom_ref, rail_1.geom_ref, r2_ref]),
        ..Default::default()
    };
    Ok((opt_name(p), op, refs))
}

fn parse_square(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<ParsedSurfacing, DomainError> {
    let c0 = resolve_required_curve(doc, eval, p, &["c0Ref", "c0"], "square.c0")?;
    let c1 = resolve_required_curve(doc, eval, p, &["c1Ref", "c1"], "square.c1")?;
    let d0 = resolve_required_curve(doc, eval, p, &["d0Ref", "d0"], "square.d0")?;
    let d1 = resolve_required_curve(doc, eval, p, &["d1Ref", "d1"], "square.d1")?;
    let op = SurfacingOperation::Square {
        c0: c0.curve,
        c1: c1.curve,
        d0: d0.curve,
        d1: d1.curve,
        crown: opt_f64(p, "crown").unwrap_or(0.0),
        boundary_continuity: opt_continuity(p, "boundaryContinuity")?,
    };
    let refs = SurfacingInputRefs {
        sketch_curve_refs: collect_refs([c0.geom_ref, c1.geom_ref, d0.geom_ref, d1.geom_ref]),
        ..Default::default()
    };
    Ok((opt_name(p), op, refs))
}

fn parse_revolve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<ParsedSurfacing, DomainError> {
    let prof = resolve_required_curve(
        doc,
        eval,
        p,
        &["profileRef", "profile"],
        "surfaceRevolve.profile",
    )?;
    let axis_origin = req_vec3(p, "axisOrigin", "surfaceRevolve")?;
    let axis_dir = req_vec3(p, "axisDir", "surfaceRevolve")?;
    let angle_rad = opt_f64(p, "angleRad")
        .ok_or_else(|| wire_err("surfaceRevolve.angleRad", "finite angle in radians"))?;
    let op = SurfacingOperation::Revolve {
        profile: prof.curve,
        axis_origin,
        axis_dir,
        angle_rad,
    };
    let refs = SurfacingInputRefs {
        sketch_curve_refs: collect_refs([prof.geom_ref]),
        ..Default::default()
    };
    Ok((opt_name(p), op, refs))
}

fn parse_set_planar(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<ParsedSurfacing, DomainError> {
    let boundary = resolve_required_curve(
        doc,
        eval,
        p,
        &["boundaryRef", "boundary"],
        "setPlanar.boundary",
    )?;
    let op = SurfacingOperation::SetPlanar {
        boundary: boundary.curve,
        planarity_tol: opt_f64(p, "planarityTol").unwrap_or(crate::tolerances::PLANARITY_SEW_TOL),
    };
    let refs = SurfacingInputRefs {
        sketch_curve_refs: collect_refs([boundary.geom_ref]),
        ..Default::default()
    };
    Ok((opt_name(p), op, refs))
}

fn parse_surface_offset(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<ParsedSurfacing, DomainError> {
    let dist_val = p
        .get("distance")
        .ok_or_else(|| wire_err("surfaceOffset.distance", "numeric or expression distance"))?;
    let distance = parse_length_value(doc, dist_val, "surfaceOffset.distance")?;
    let resolved = if has_surface_selector(p) {
        resolve_surface_field(
            doc,
            eval,
            p,
            &["baseRef", "targetRef", "baseSurface"],
            "targetFeatureId",
            &["targetFaceKey", "targetBodyKey", "referenceKey", "bodyKey"],
            KIND_SURFACE_OFFSET,
        )?
    } else {
        resolve_latest_surface_input(doc, eval, KIND_SURFACE_OFFSET)?
    };
    let op = SurfacingOperation::SurfaceOffset {
        base_surface: resolved.patch,
        distance,
    };
    let refs = SurfacingInputRefs {
        body_refs: collect_refs([resolved.geom_ref]),
        ..Default::default()
    };
    Ok((opt_name(p), op, refs))
}

fn has_surface_selector(p: &Value) -> bool {
    [
        "baseRef",
        "targetRef",
        "targetFeatureId",
        "targetBodyKey",
        "targetFaceKey",
        "baseSurface",
    ]
    .iter()
    .any(|k| p.get(*k).is_some())
}

fn parse_primitive(p: &Value) -> Result<ParsedSurfacing, DomainError> {
    let shape = opt_str(p, "primitive")
        .or_else(|| opt_str(p, "shape"))
        .unwrap_or("plane")
        .trim()
        .to_ascii_lowercase();
    let op = build_primitive_op(&shape, p)?;
    Ok((opt_name(p), op, SurfacingInputRefs::default()))
}

fn build_primitive_op(shape: &str, p: &Value) -> Result<SurfacingOperation, DomainError> {
    match shape {
        "" | "plane" => Ok(build_plane_primitive(p)),
        "cylinder" => Ok(build_cylinder_primitive(p)),
        "sphere" => Ok(build_sphere_primitive(p)),
        "cone" => Ok(build_cone_primitive(p)),
        "torus" => Ok(build_torus_primitive(p)),
        "cube" | "box" => Ok(build_cube_primitive(p)),
        other => Err(wire_err(
            "surfacePrimitive",
            format!("plane|cylinder|sphere|cone|torus|cube, got {other:?}"),
        )),
    }
}

fn build_plane_primitive(p: &Value) -> SurfacingOperation {
    SurfacingOperation::PrimitivePlane {
        origin: opt_vec3(p, "origin")
            .or_else(|| opt_vec3(p, "center"))
            .unwrap_or([0.0; 3]),
        u_axis: opt_vec3(p, "uAxis").unwrap_or([1.0, 0.0, 0.0]),
        v_axis: opt_vec3(p, "vAxis").unwrap_or([0.0, 1.0, 0.0]),
        width: opt_f64(p, "width").unwrap_or(10.0),
        height: opt_f64(p, "height")
            .or_else(|| opt_f64(p, "depth"))
            .unwrap_or(10.0),
        degree: opt_usize(p, "degree"),
        spans: opt_usize(p, "spans"),
    }
}

fn build_cylinder_primitive(p: &Value) -> SurfacingOperation {
    SurfacingOperation::PrimitiveCylinder {
        origin: opt_vec3(p, "origin")
            .or_else(|| opt_vec3(p, "center"))
            .unwrap_or([0.0; 3]),
        axis: opt_vec3(p, "axis").unwrap_or([0.0, 0.0, 1.0]),
        radius: opt_f64(p, "radius").unwrap_or(5.0),
        height: opt_f64(p, "height").unwrap_or(10.0),
        degree: opt_usize(p, "degree"),
        spans: opt_usize(p, "spans"),
        sweep: opt_f64(p, "sweep"),
        caps: opt_caps(p, 2),
    }
}

fn build_sphere_primitive(p: &Value) -> SurfacingOperation {
    SurfacingOperation::PrimitiveSphere {
        center: opt_vec3(p, "center")
            .or_else(|| opt_vec3(p, "origin"))
            .unwrap_or([0.0; 3]),
        radius: opt_f64(p, "radius").unwrap_or(5.0),
        degree: opt_usize(p, "degree"),
        spans: opt_usize(p, "spans"),
        sweep: opt_f64(p, "sweep"),
    }
}

fn build_cone_primitive(p: &Value) -> SurfacingOperation {
    SurfacingOperation::PrimitiveCone {
        origin: opt_vec3(p, "origin")
            .or_else(|| opt_vec3(p, "center"))
            .unwrap_or([0.0; 3]),
        axis: opt_vec3(p, "axis").unwrap_or([0.0, 0.0, 1.0]),
        bottom_radius: opt_f64(p, "bottomRadius")
            .or_else(|| opt_f64(p, "radius"))
            .unwrap_or(5.0),
        top_radius: opt_f64(p, "topRadius").unwrap_or(1.0),
        height: opt_f64(p, "height").unwrap_or(10.0),
        degree: opt_usize(p, "degree"),
        spans: opt_usize(p, "spans"),
        sweep: opt_f64(p, "sweep"),
        caps: opt_caps(p, 1),
    }
}

fn build_torus_primitive(p: &Value) -> SurfacingOperation {
    SurfacingOperation::PrimitiveTorus {
        center: opt_vec3(p, "center")
            .or_else(|| opt_vec3(p, "origin"))
            .unwrap_or([0.0; 3]),
        axis: opt_vec3(p, "axis").unwrap_or([0.0, 0.0, 1.0]),
        major_radius: opt_f64(p, "majorRadius").unwrap_or(6.0),
        minor_radius: opt_f64(p, "minorRadius").unwrap_or(2.0),
        degree: opt_usize(p, "degree"),
        spans: opt_usize(p, "spans"),
        sweep: opt_f64(p, "sweep"),
    }
}

fn build_cube_primitive(p: &Value) -> SurfacingOperation {
    SurfacingOperation::PrimitiveCube {
        origin: opt_vec3(p, "origin")
            .or_else(|| opt_vec3(p, "center"))
            .unwrap_or([0.0; 3]),
        size_x: opt_f64(p, "sizeX")
            .or_else(|| opt_f64(p, "width"))
            .unwrap_or(10.0),
        size_y: opt_f64(p, "sizeY")
            .or_else(|| opt_f64(p, "depth"))
            .unwrap_or(10.0),
        size_z: opt_f64(p, "sizeZ")
            .or_else(|| opt_f64(p, "height"))
            .unwrap_or(10.0),
        degree: opt_usize(p, "degree"),
        spans: opt_usize(p, "spans"),
    }
}

fn req_vec3(p: &Value, key: &str, label: &str) -> Result<[f64; 3], DomainError> {
    opt_vec3(p, key).ok_or_else(|| wire_err(format!("{label}.{key}"), "[x, y, z] array"))
}

fn opt_caps(p: &Value, default_for_true: u8) -> Option<u8> {
    let val = p.get("caps")?;
    if let Some(b) = val.as_bool() {
        return Some(if b { default_for_true } else { 0 });
    }
    val.as_u64().and_then(|n| u8::try_from(n).ok())
}

fn opt_continuity(p: &Value, key: &str) -> Result<Option<ContinuityOrder>, DomainError> {
    let Some(val) = p.get(key).filter(|v| !v.is_null()) else {
        return Ok(None);
    };
    serde_json::from_value(val.clone())
        .map(Some)
        .map_err(|e| wire_err(key, e))
}
