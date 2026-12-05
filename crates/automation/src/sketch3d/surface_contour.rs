// SPDX-License-Identifier: GPL-2.0-only
//! Marching-squares contour extraction, polyline chaining, source curve sampling,
//! and 3D spline construction helpers for `sketch3d.addSurfaceCurve`.

use super::api_error;
use super::surface_eval::ResolvedSurface;
use oblikovati_api::Error;
use oblikovati_model::{
    history::RecipeReservations,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialProjectDirection, SpatialSketch, SpatialSketchControlVertexSpline,
        SpatialSketchPoint, SpatialSketchRecipe, SpatialSplineKind,
    },
    vec3::{dot as dot3, sub as sub3},
};

pub(super) fn extract_surface_intersection_segments(
    surf_a: &ResolvedSurface,
    surf_b: &ResolvedSurface,
) -> Vec<[[f64; 3]; 2]> {
    let (nu, nv) = (24_usize, 24_usize);
    let grid = surf_a.sample_grid(nu, nv);
    let mut field = vec![vec![0.0_f64; nv + 1]; nu + 1];
    for iu in 0..=nu {
        for iv in 0..=nv {
            field[iu][iv] = surf_b.signed_distance(grid[iu][iv].0);
        }
    }
    marching_squares_segments(&grid, &field, nu, nv)
}

pub(super) fn extract_silhouette_segments(
    surface: &ResolvedSurface,
    view_dir: [f64; 3],
) -> Vec<[[f64; 3]; 2]> {
    let (nu, nv) = (24_usize, 24_usize);
    let grid = surface.sample_grid(nu, nv);
    let mut field = vec![vec![0.0_f64; nv + 1]; nu + 1];
    for iu in 0..=nu {
        for iv in 0..=nv {
            field[iu][iv] = dot3(grid[iu][iv].1, view_dir);
        }
    }
    marching_squares_segments(&grid, &field, nu, nv)
}

pub(super) fn extract_boundary_fallback_segments(surface: &ResolvedSurface) -> Vec<[[f64; 3]; 2]> {
    let n = 8_usize;
    let mut segs = Vec::with_capacity(n * 4);
    for i in 0..n {
        let t0 = i as f64 / n as f64;
        let t1 = (i + 1) as f64 / n as f64;
        segs.push([surface.eval_uv(t0, 0.0).0, surface.eval_uv(t1, 0.0).0]);
        segs.push([surface.eval_uv(1.0, t0).0, surface.eval_uv(1.0, t1).0]);
        segs.push([
            surface.eval_uv(1.0 - t0, 1.0).0,
            surface.eval_uv(1.0 - t1, 1.0).0,
        ]);
        segs.push([
            surface.eval_uv(0.0, 1.0 - t0).0,
            surface.eval_uv(0.0, 1.0 - t1).0,
        ]);
    }
    segs
}

fn marching_squares_segments(
    grid: &[Vec<([f64; 3], [f64; 3])>],
    field: &[Vec<f64>],
    nu: usize,
    nv: usize,
) -> Vec<[[f64; 3]; 2]> {
    let mut out = Vec::new();
    for iu in 0..nu {
        for iv in 0..nv {
            let corners = [
                (grid[iu][iv].0, field[iu][iv]),
                (grid[iu + 1][iv].0, field[iu + 1][iv]),
                (grid[iu + 1][iv + 1].0, field[iu + 1][iv + 1]),
                (grid[iu][iv + 1].0, field[iu][iv + 1]),
            ];
            let edges = [(0, 1), (1, 2), (2, 3), (3, 0)];
            let mut crossings = Vec::new();
            for (a, b) in edges {
                let (pa, fa) = corners[a];
                let (pb, fb) = corners[b];
                if (fa <= 0.0 && fb > 0.0) || (fa >= 0.0 && fb < 0.0) {
                    let denom = fb - fa;
                    if denom.abs() > 1e-14 {
                        let t = (-fa / denom).clamp(0.0, 1.0);
                        crossings.push([
                            pa[0] + t * (pb[0] - pa[0]),
                            pa[1] + t * (pb[1] - pa[1]),
                            pa[2] + t * (pb[2] - pa[2]),
                        ]);
                    }
                }
            }
            if crossings.len() >= 2 {
                let d = sub3(crossings[0], crossings[1]);
                if dot3(d, d) > 1e-16 {
                    out.push([crossings[0], crossings[1]]);
                }
            }
        }
    }
    out
}

pub(super) fn chain_segments(segments: &[[[f64; 3]; 2]]) -> Vec<[f64; 3]> {
    if segments.is_empty() {
        return Vec::new();
    }
    let mut used = vec![false; segments.len()];
    let mut best_chain: Vec<[f64; 3]> = Vec::new();
    let tol_sq = 1e-4;
    for start in 0..segments.len() {
        if used[start] {
            continue;
        }
        used[start] = true;
        let mut chain = vec![segments[start][0], segments[start][1]];
        loop {
            let tail = chain[chain.len() - 1];
            let mut found = None;
            for (i, seg) in segments.iter().enumerate() {
                if used[i] {
                    continue;
                }
                if dist2(tail, seg[0]) <= tol_sq {
                    found = Some((i, seg[1]));
                    break;
                }
                if dist2(tail, seg[1]) <= tol_sq {
                    found = Some((i, seg[0]));
                    break;
                }
            }
            match found {
                Some((i, next_pt)) => {
                    used[i] = true;
                    chain.push(next_pt);
                }
                None => break,
            }
        }
        if chain.len() > best_chain.len() {
            best_chain = chain;
        }
    }
    best_chain
}

pub(super) fn sample_source_curve(
    sketch: &SpatialSketch,
    entity_id: u64,
    spans: usize,
) -> Result<Vec<[f64; 3]>, Error> {
    if let Some(line) = sketch.lines().iter().find(|l| l.id.0 == entity_id) {
        let p0 = sketch
            .point(line.endpoints[0])
            .map(|p| p.position)
            .ok_or_else(|| Error("missing source line start".into()))?;
        let p1 = sketch
            .point(line.endpoints[1])
            .map(|p| p.position)
            .ok_or_else(|| Error("missing source line end".into()))?;
        return Ok((0..=spans)
            .map(|i| {
                let t = i as f64 / spans as f64;
                [
                    p0[0] + t * (p1[0] - p0[0]),
                    p0[1] + t * (p1[1] - p0[1]),
                    p0[2] + t * (p1[2] - p0[2]),
                ]
            })
            .collect());
    }
    if let Some(spline) = sketch.splines().iter().find(|s| s.id.0 == entity_id) {
        let positions: Vec<[f64; 3]> = spline
            .control_vertices
            .iter()
            .filter_map(|pid| sketch.point(*pid).map(|p| p.position))
            .collect();
        if positions.len() >= 2 {
            return Ok(spline.sample_points(&positions, spans));
        }
    }
    if let Some(arc) = sketch.arcs().iter().find(|a| a.id.0 == entity_id) {
        let pts: Vec<[f64; 3]> = [arc.start, arc.end]
            .iter()
            .filter_map(|pid| sketch.point(*pid).map(|p| p.position))
            .collect();
        if pts.len() >= 2 {
            return Ok(pts);
        }
    }
    if let Some(cof) = sketch.curves_on_face().iter().find(|c| c.id.0 == entity_id) {
        let pts: Vec<[f64; 3]> = cof
            .fit_points
            .iter()
            .filter_map(|pid| sketch.point(*pid).map(|p| p.position))
            .collect();
        if pts.len() >= 2 {
            return Ok(pts);
        }
    }
    Err(Error(format!(
        "sketch3d.addSurfaceCurve: source entity {entity_id} not found in 3D sketch"
    )))
}

pub(super) fn push_interpolation_spline(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeReservations<'_>,
    pts: &[[f64; 3]],
) -> Result<SketchEntityId, Error> {
    let samples: Vec<[f64; 3]> = if pts.len() == 2 {
        vec![
            pts[0],
            [
                0.5 * (pts[0][0] + pts[1][0]),
                0.5 * (pts[0][1] + pts[1][1]),
                0.5 * (pts[0][2] + pts[1][2]),
            ],
            pts[1],
        ]
    } else {
        pts.to_vec()
    };
    let mut ctrl = Vec::with_capacity(samples.len());
    for position in samples {
        let pid = ids.allocate_sketch_entity().map_err(api_error)?;
        recipe.points.push(SpatialSketchPoint { id: pid, position });
        ctrl.push(pid);
    }
    let sid = ids.allocate_sketch_entity().map_err(api_error)?;
    recipe.splines.push(SpatialSketchControlVertexSpline {
        id: sid,
        control_vertices: ctrl,
        construction: false,
        polygon_visible: false,
        kind: SpatialSplineKind::Interpolation,
    });
    Ok(sid)
}

pub(super) fn is_collinear(pts: &[[f64; 3]]) -> bool {
    if pts.len() <= 2 {
        return true;
    }
    let a = pts[0];
    let b = pts[pts.len() - 1];
    let ab = sub3(b, a);
    let len_sq = dot3(ab, ab);
    if len_sq <= 1e-16 {
        return true;
    }
    pts[1..pts.len() - 1].iter().all(|&p| {
        let ap = sub3(p, a);
        let c = [
            ap[1] * ab[2] - ap[2] * ab[1],
            ap[2] * ab[0] - ap[0] * ab[2],
            ap[0] * ab[1] - ap[1] * ab[0],
        ];
        dot3(c, c) / len_sq <= 1e-8
    })
}

pub(super) fn nearest_axis_direction(v: [f64; 3]) -> SpatialProjectDirection {
    let (ax, ay, az) = (v[0].abs(), v[1].abs(), v[2].abs());
    if ax >= ay && ax >= az {
        SpatialProjectDirection::OriginX
    } else if ay >= az {
        SpatialProjectDirection::OriginY
    } else {
        SpatialProjectDirection::OriginZ
    }
}

pub(super) fn next_ordinal(iter: impl Iterator<Item = u64>) -> u64 {
    iter.max().unwrap_or(0) + 1
}

pub(super) fn point_pos(
    points: &[SpatialSketchPoint],
    id: SketchEntityId,
) -> Result<[f64; 3], Error> {
    points
        .iter()
        .find(|p| p.id == id)
        .map(|p| p.position)
        .ok_or_else(|| Error("sketch3d.addSurfaceCurve: missing endpoint".into()))
}

pub(super) fn require_nonzero_vec3(raw: Option<&[f64]>, label: &str) -> Result<[f64; 3], Error> {
    let coords = raw.ok_or_else(|| {
        Error(format!(
            "sketch3d.addSurfaceCurve: {label} must be [x, y, z]"
        ))
    })?;
    let [x, y, z] = <[f64; 3]>::try_from(coords).map_err(|_| {
        Error(format!(
            "sketch3d.addSurfaceCurve: {label} must be [x, y, z], got {}",
            coords.len()
        ))
    })?;
    if !x.is_finite() || !y.is_finite() || !z.is_finite() {
        return Err(Error(format!(
            "sketch3d.addSurfaceCurve: {label} must be finite"
        )));
    }
    let len = (x * x + y * y + z * z).sqrt();
    if len <= 1e-12 {
        return Err(Error(format!(
            "sketch3d.addSurfaceCurve: {label} must be nonzero"
        )));
    }
    Ok([x / len, y / len, z / len])
}

fn dist2(a: [f64; 3], b: [f64; 3]) -> f64 {
    let d = sub3(a, b);
    dot3(d, d)
}
