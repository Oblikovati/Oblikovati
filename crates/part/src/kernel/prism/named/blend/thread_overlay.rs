// SPDX-License-Identifier: GPL-2.0-only
//! Cosmetic helical/annular thread display overlay generation for cylindrical and conical faces (#3918).
use super::thread::{ThreadableFaceInfo, cross3, dot3, normalize3, point_coords, radial_distance};
use crate::feature::thread::{ResolvedThread, ThreadHandedness, ThreadSpecification};
use crate::kernel::DisplayTriangle;
use martensite_tkbrep::{
    brep_adaptor::BRepAdaptorSurface,
    topods::{self, Shape},
};
use martensite_tkg3d::adaptor3d::Adaptor3dSurface;
use std::f64::consts::TAU;

const SEGMENTS: usize = 24;
const LIFT_CM: f64 = 0.003;

struct OverlayCtx<'a> {
    adaptor: &'a BRepAdaptorSurface,
    internal: bool,
    axis: ([f64; 3], [f64; 3]),
    uv: (f64, f64, f64, f64),
    full: f64,
    range: (f64, f64),
    pitch: (f64, f64, f64),
}

/// Build cosmetic thread indicator bands on a cylindrical or conical face spanning
/// `[offset_cm, offset_cm + depth_cm]`. Returns empty when display is disabled or offset exceeds
/// the face length.
pub(crate) fn build_thread_overlay_triangles(
    face: &Shape,
    info: &ThreadableFaceInfo,
    input: &ResolvedThread,
) -> Result<Vec<DisplayTriangle>, String> {
    let Some(range) = thread_depth_range(info.full_depth_cm, input) else {
        return Ok(Vec::new());
    };
    let native = topods::face(face).map_err(|c| c.to_string())?;
    let adaptor = BRepAdaptorSurface::with_face(&native, true).map_err(|c| c.to_string())?;
    let (ctx, count) = build_overlay_ctx(&adaptor, info, input, range)?;
    collect_band_triangles(&ctx, count)
}

fn collect_band_triangles(
    ctx: &OverlayCtx<'_>,
    count: usize,
) -> Result<Vec<DisplayTriangle>, String> {
    let mut tris = Vec::with_capacity(count * SEGMENTS * 2);
    for idx in 0..count {
        let base_s = ctx.range.0 + (idx as f64 + 0.5) * ctx.pitch.0;
        if base_s >= ctx.range.1 - crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
            break;
        }
        append_band_triangles(ctx, base_s, &mut tris)?;
    }
    Ok(tris)
}

fn thread_depth_range(full: f64, input: &ResolvedThread) -> Option<(f64, f64)> {
    if !input.display_in_model {
        return None;
    }
    let tol = crate::tolerances::GEOMETRIC_COINCIDENCE_TOL;
    let start_cm = input.offset_cm;
    if start_cm >= full - tol {
        return None;
    }
    let requested = if input.full_depth {
        full
    } else {
        input.depth_cm.unwrap_or(full)
    };
    let end_cm = (start_cm + requested).min(full);
    (end_cm > start_cm + tol).then_some((start_cm, end_cm))
}

fn build_overlay_ctx<'a>(
    adaptor: &'a BRepAdaptorSurface,
    info: &ThreadableFaceInfo,
    input: &ResolvedThread,
    range: (f64, f64),
) -> Result<(OverlayCtx<'a>, usize), String> {
    let uv = overlay_uv_span(adaptor, info)?;
    let axis = surface_axis(adaptor, info)?;
    let (count, pitch) = overlay_pitch_params(range.1 - range.0, &input.spec);
    let ctx = OverlayCtx {
        adaptor,
        internal: info.internal,
        axis,
        uv,
        full: info.full_depth_cm,
        range,
        pitch,
    };
    Ok((ctx, count))
}

fn overlay_pitch_params(span_cm: f64, spec: &ThreadSpecification) -> (usize, (f64, f64, f64)) {
    let (count, pitch, half_w) = band_pitch_params(span_cm, spec);
    let sign = match spec.handedness {
        ThreadHandedness::RightHand => 1.0,
        ThreadHandedness::LeftHand => -1.0,
    };
    (count, (pitch, half_w, sign))
}

fn overlay_uv_span(
    adaptor: &BRepAdaptorSurface,
    info: &ThreadableFaceInfo,
) -> Result<(f64, f64, f64, f64), String> {
    let (u_min, u_max, v_min, v_max) = surface_uv_bounds(adaptor)?;
    let (v_start, v_far) = thread_start_v_ends(adaptor, info, 0.5 * (u_min + u_max), v_min, v_max)?;
    Ok((u_min, u_max - u_min, v_start, v_far - v_start))
}

fn surface_uv_bounds(adaptor: &BRepAdaptorSurface) -> Result<(f64, f64, f64, f64), String> {
    Ok((
        adaptor.first_u_parameter().map_err(|e| e.to_string())?,
        adaptor.last_u_parameter().map_err(|e| e.to_string())?,
        adaptor.first_v_parameter().map_err(|e| e.to_string())?,
        adaptor.last_v_parameter().map_err(|e| e.to_string())?,
    ))
}

fn band_pitch_params(span_cm: f64, spec: &ThreadSpecification) -> (usize, f64, f64) {
    let pitch_cm = pitch_cm_from_spec(spec);
    let raw_count = (span_cm / pitch_cm).floor().max(1.0) as usize;
    let band_count = raw_count.clamp(1, 64);
    let effective_pitch = if raw_count > 64 {
        span_cm / 64.0
    } else {
        pitch_cm
    };
    let band_half_w = (effective_pitch * 0.14).min(span_cm * 0.2);
    (band_count, effective_pitch, band_half_w)
}

fn append_band_triangles(
    ctx: &OverlayCtx<'_>,
    base_s: f64,
    triangles: &mut Vec<DisplayTriangle>,
) -> Result<(), String> {
    for seg in 0..SEGMENTS {
        let u0 = ctx.uv.0 + (seg as f64 / SEGMENTS as f64) * ctx.uv.1;
        let u1 = ctx.uv.0 + ((seg + 1) as f64 / SEGMENTS as f64) * ctx.uv.1;
        append_segment_quad(ctx, base_s, u0, u1, triangles)?;
    }
    Ok(())
}

fn append_segment_quad(
    ctx: &OverlayCtx<'_>,
    base_s: f64,
    u0: f64,
    u1: f64,
    triangles: &mut Vec<DisplayTriangle>,
) -> Result<(), String> {
    let (v0, v1) = (band_v_pair(ctx, base_s, u0), band_v_pair(ctx, base_s, u1));
    let ((p00, n00), (p01, n01)) = (ctx.lifted(u0, v0.0)?, ctx.lifted(u0, v0.1)?);
    let ((p10, n10), (p11, n11)) = (ctx.lifted(u1, v1.0)?, ctx.lifted(u1, v1.1)?);
    triangles.push(tri([p00, p10, p11], [n00, n10, n11]));
    triangles.push(tri([p00, p11, p01], [n00, n11, n01]));
    Ok(())
}

fn tri(positions: [[f64; 3]; 3], normals: [[f64; 3]; 3]) -> DisplayTriangle {
    DisplayTriangle {
        positions,
        normals: Some(normals),
    }
}

fn band_v_pair(ctx: &OverlayCtx<'_>, base_s: f64, u: f64) -> (f64, f64) {
    let (pitch, half_w, sign) = ctx.pitch;
    let helix = sign * 0.20 * pitch * ((u - ctx.uv.0) / TAU - 0.5);
    let s_lo = (base_s + helix - half_w).clamp(ctx.range.0, ctx.range.1);
    let s_hi = (base_s + helix + half_w).clamp(ctx.range.0, ctx.range.1);
    (
        ctx.uv.2 + (s_lo / ctx.full) * ctx.uv.3,
        ctx.uv.2 + (s_hi / ctx.full) * ctx.uv.3,
    )
}

impl OverlayCtx<'_> {
    fn lifted(&self, u: f64, v: f64) -> Result<([f64; 3], [f64; 3]), String> {
        lifted_point(
            self.adaptor,
            self.internal,
            self.axis.0,
            self.axis.1,
            u,
            v,
            LIFT_CM,
        )
    }
}

fn thread_start_v_ends(
    adaptor: &BRepAdaptorSurface,
    info: &ThreadableFaceInfo,
    u_mid: f64,
    v_min: f64,
    v_max: f64,
) -> Result<(f64, f64), String> {
    if !info.conical {
        return Ok((v_min, v_max));
    }
    let (origin, dir) = surface_axis(adaptor, info)?;
    let p0 = point_coords(adaptor.value(u_mid, v_min).map_err(|e| e.to_string())?);
    let p1 = point_coords(adaptor.value(u_mid, v_max).map_err(|e| e.to_string())?);
    let small_first = radial_distance(p0, origin, dir) <= radial_distance(p1, origin, dir);
    Ok(if small_first {
        (v_min, v_max)
    } else {
        (v_max, v_min)
    })
}

/// Parse thread pitch in working units (cm) from a specification designation.
pub(crate) fn pitch_cm_from_spec(spec: &ThreadSpecification) -> f64 {
    if let Some((_, rhs)) = spec.designation.split_once('x')
        && let Ok(mm) = rhs.trim().parse::<f64>()
        && mm.is_finite()
        && mm > 0.0
    {
        return mm * 0.1;
    }
    if spec.thread_type.eq_ignore_ascii_case("ISO Taper External") {
        return 0.2309;
    }
    if spec.thread_type.eq_ignore_ascii_case("JIS Pipe Threads") {
        return 0.1337;
    }
    0.125
}

fn surface_axis(
    adaptor: &BRepAdaptorSurface,
    info: &ThreadableFaceInfo,
) -> Result<([f64; 3], [f64; 3]), String> {
    let axis = if info.conical {
        adaptor.cone().map_err(|e| e.to_string())?.axis()
    } else {
        adaptor.cylinder().map_err(|e| e.to_string())?.axis()
    };
    Ok((
        point_coords(axis.location()),
        *axis.direction().coordinates(),
    ))
}

fn lifted_point(
    adaptor: &BRepAdaptorSurface,
    internal: bool,
    axis_origin: [f64; 3],
    axis_dir: [f64; 3],
    u: f64,
    v: f64,
    lift: f64,
) -> Result<([f64; 3], [f64; 3]), String> {
    let d1 = adaptor.d1(u, v).map_err(|e| e.to_string())?;
    let p = point_coords(d1.point);
    let raw_n = normalize3(cross3(
        [d1.d1u.x(), d1.d1u.y(), d1.d1u.z()],
        [d1.d1v.x(), d1.d1v.y(), d1.d1v.z()],
    ));
    let n = orient_thread_normal(p, raw_n, axis_origin, axis_dir, internal);
    Ok(([0, 1, 2].map(|i| p[i] + n[i] * lift), n))
}

fn orient_thread_normal(
    p: [f64; 3],
    n: [f64; 3],
    axis_origin: [f64; 3],
    axis_dir: [f64; 3],
    internal: bool,
) -> [f64; 3] {
    let rel = [0, 1, 2].map(|i| p[i] - axis_origin[i]);
    let proj = dot3(rel, axis_dir);
    let radial = [0, 1, 2].map(|i| rel[i] - proj * axis_dir[i]);
    if (dot3(n, radial) < 0.0) != internal {
        n.map(|c| -c)
    } else {
        n
    }
}
