// SPDX-License-Identifier: GPL-2.0-only
//! Real 3D B-Rep facet horizon/boundary silhouette projection onto 2D sketch planes (#4306).

use super::{
    SketchWireContext, alloc_entity, current_plane, decode_args, encode_reply, resolve_sketch_id,
};
use crate::{
    document_sketch::DocumentSketchId,
    sketch::{Sketch2D, SketchPlane},
};
use oblikovati_api::{Error, wire::*};
use std::collections::BTreeMap;

// tol:geometric — 3D vertex weld grid quantum (cm) for matching shared facet edges.
const WELD_QUANTUM_CM: f64 = 1.0e-5;
// tol:geometric — minimum projected 2D silhouette segment length (cm).
const MIN_SEG_LEN_CM: f64 = 1.0e-5;
// tol:unit_normal — normal dot-product straddling epsilon for horizon edges.
const NORMAL_EPS: f64 = 1.0e-7;
// tol:unit_normal — normalized cross-product threshold for collinear silhouette segments.
const COLLINEAR_SIN_TOL: f64 = 1.0e-4;
// tol:unit_normal — normalized dot-product threshold for forward-aligned silhouette segments.
const COLLINEAR_COS_MIN: f64 = 0.999;

type Segment2D = ([f64; 2], [f64; 2]);

pub(super) fn project_silhouette(
    ctx: &mut SketchWireContext<'_>,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: ProjectSilhouetteArgs = decode_args(METHOD_SKETCH_PROJECT_SILHOUETTE, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    validate_silhouette_args(&args)?;
    let sketch = ctx.sketches.get(sk_id).map_err(|e| Error(e.to_string()))?;
    let plane = current_plane(ctx, sketch)?;
    let segments = collect_host_silhouette_segments(ctx, plane, &args)?;
    let created = insert_silhouette_segments(ctx, sk_id, &segments)?;
    // A face whose outline yields no silhouette run is reported unhealthy, not as success.
    let healthy = !created.is_empty();
    encode_reply(&ProjectGeometryResult {
        created: Some(created),
        healthy,
    })
}

fn validate_silhouette_args(args: &ProjectSilhouetteArgs) -> Result<(), Error> {
    if args.face_ref.trim().is_empty() {
        return Err(Error(format!(
            "faceRef {:?}: expected non-empty B-Rep face or body reference",
            args.face_ref
        )));
    }
    validate_optional_proximity(args.proximity_point.as_deref())
}

fn validate_optional_proximity(raw: Option<&[f64]>) -> Result<(), Error> {
    match raw {
        None | Some([]) => Ok(()),
        Some([x, y]) if x.is_finite() && y.is_finite() => Ok(()),
        Some([x, y, z, ..]) if x.is_finite() && y.is_finite() && z.is_finite() => Ok(()),
        other => Err(Error(format!(
            "proximityPoint {other:?}: expected finite [x, y] or [x, y, z]"
        ))),
    }
}

fn collect_host_silhouette_segments(
    ctx: &SketchWireContext<'_>,
    plane: SketchPlane,
    args: &ProjectSilhouetteArgs,
) -> Result<Vec<Segment2D>, Error> {
    let mut segs = Vec::new();
    for (facets, is_surface) in &ctx.host.silhouette_facets {
        append_facet_set_silhouette(facets, *is_surface, plane, args.include_boundary, &mut segs)?;
    }
    dedup_segments_2d(&mut segs);
    let merged = merge_collinear_segments(segs);
    if merged.is_empty() {
        return Err(Error(format!(
            "faceRef {:?}: expected curved or angled B-Rep face/body with a silhouette on the sketch plane",
            args.face_ref
        )));
    }
    Ok(merged)
}

fn append_facet_set_silhouette(
    facets: &FacetSetResult,
    is_surface: bool,
    plane: SketchPlane,
    include_boundary: bool,
    out: &mut Vec<Segment2D>,
) -> Result<(), Error> {
    let before = out.len();
    extract_mesh_silhouette(facets, plane, include_boundary, out)?;
    if is_surface && !include_boundary && out.len() == before {
        extract_mesh_silhouette(facets, plane, true, out)?;
    }
    Ok(())
}

struct WeldedMesh {
    vertices: Vec<[f64; 3]>,
    triangles: Vec<[usize; 3]>,
    tri_dots: Vec<f64>,
}

fn extract_mesh_silhouette(
    facets: &FacetSetResult,
    plane: SketchPlane,
    include_boundary: bool,
    out: &mut Vec<Segment2D>,
) -> Result<(), Error> {
    let Some(mesh) = build_welded_mesh(facets, plane.normal()) else {
        return Ok(());
    };
    let edge_tris = build_edge_adjacency(&mesh.triangles);
    for ((u, v), tris) in edge_tris {
        if is_silhouette_edge(&tris, &mesh.tri_dots, include_boundary) {
            push_projected_edge(plane, mesh.vertices[u], mesh.vertices[v], out)?;
        }
    }
    Ok(())
}

fn is_silhouette_edge(tris: &[usize], tri_dots: &[f64], include_boundary: bool) -> bool {
    let is_boundary = tris.len() == 1;
    let is_horizon = tris.len() >= 2 && normals_straddle_view(tris, tri_dots);
    is_horizon || (include_boundary && is_boundary)
}

fn push_projected_edge(
    plane: SketchPlane,
    p0: [f64; 3],
    p1: [f64; 3],
    out: &mut Vec<Segment2D>,
) -> Result<(), Error> {
    let a2 = plane.to_sketch(p0).map_err(|e| Error(e.to_string()))?;
    let b2 = plane.to_sketch(p1).map_err(|e| Error(e.to_string()))?;
    if dist2(a2, b2) >= MIN_SEG_LEN_CM {
        out.push((a2, b2));
    }
    Ok(())
}

fn build_welded_mesh(facets: &FacetSetResult, view_dir: [f64; 3]) -> Option<WeldedMesh> {
    let coords = facets.vertex_coordinates.as_deref()?;
    let indices = facets.vertex_indices.as_deref()?;
    let raw_verts: Vec<[f64; 3]> = coords.as_chunks::<3>().0.to_vec();
    let (vertices, remap) = weld_vertices(&raw_verts);
    let triangles = remap_triangles(indices, &remap, raw_verts.len());
    let tri_dots = triangles
        .iter()
        .map(|&[a, b, c]| {
            crate::vec3::dot(tri_normal(vertices[a], vertices[b], vertices[c]), view_dir)
        })
        .collect();
    Some(WeldedMesh {
        vertices,
        triangles,
        tri_dots,
    })
}

fn weld_vertices(raw: &[[f64; 3]]) -> (Vec<[f64; 3]>, Vec<usize>) {
    let mut map: BTreeMap<[i64; 3], usize> = BTreeMap::new();
    let mut unique = Vec::new();
    let mut remap = Vec::with_capacity(raw.len());
    for &p in raw {
        let key = [
            (p[0] / WELD_QUANTUM_CM).round() as i64,
            (p[1] / WELD_QUANTUM_CM).round() as i64,
            (p[2] / WELD_QUANTUM_CM).round() as i64,
        ];
        let idx = *map.entry(key).or_insert_with(|| {
            unique.push(p);
            unique.len() - 1
        });
        remap.push(idx);
    }
    (unique, remap)
}

fn remap_triangles(indices: &[i64], remap: &[usize], raw_len: usize) -> Vec<[usize; 3]> {
    indices
        .as_chunks::<3>()
        .0
        .iter()
        .filter_map(|&[i0, i1, i2]| {
            let [a, b, c] = [
                usize::try_from(i0).ok()?,
                usize::try_from(i1).ok()?,
                usize::try_from(i2).ok()?,
            ];
            (a < raw_len && b < raw_len && c < raw_len).then(|| [remap[a], remap[b], remap[c]])
        })
        .filter(|&[a, b, c]| a != b && b != c && c != a)
        .collect()
}

fn tri_normal(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> [f64; 3] {
    let cross = crate::vec3::cross(crate::vec3::sub(b, a), crate::vec3::sub(c, a));
    let len = crate::vec3::norm(cross);
    if len > 0.0 {
        crate::vec3::scale(cross, 1.0 / len)
    } else {
        [0.0, 0.0, 0.0]
    }
}

fn build_edge_adjacency(triangles: &[[usize; 3]]) -> BTreeMap<(usize, usize), Vec<usize>> {
    let mut edge_tris: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
    for (ti, &[a, b, c]) in triangles.iter().enumerate() {
        for (u, v) in [(a, b), (b, c), (c, a)] {
            let key = if u <= v { (u, v) } else { (v, u) };
            edge_tris.entry(key).or_default().push(ti);
        }
    }
    edge_tris
}

fn normals_straddle_view(tris: &[usize], tri_dots: &[f64]) -> bool {
    let has_pos = tris.iter().any(|&ti| tri_dots[ti] > NORMAL_EPS);
    let has_neg = tris.iter().any(|&ti| tri_dots[ti] < -NORMAL_EPS);
    let has_zero = tris.iter().any(|&ti| tri_dots[ti].abs() <= NORMAL_EPS);
    (has_pos && has_neg) || (has_zero && (has_pos || has_neg))
}

fn dedup_segments_2d(segs: &mut Vec<Segment2D>) {
    let mut unique: Vec<Segment2D> = Vec::with_capacity(segs.len());
    for &(a, b) in segs.iter() {
        let dup = unique.iter().any(|&(ua, ub)| {
            (dist2(a, ua) < MIN_SEG_LEN_CM && dist2(b, ub) < MIN_SEG_LEN_CM)
                || (dist2(a, ub) < MIN_SEG_LEN_CM && dist2(b, ua) < MIN_SEG_LEN_CM)
        });
        if !dup {
            unique.push((a, b));
        }
    }
    *segs = unique;
}

fn merge_collinear_segments(mut segs: Vec<Segment2D>) -> Vec<Segment2D> {
    while merge_one_collinear_pair(&mut segs) {}
    segs
}

fn merge_one_collinear_pair(segs: &mut Vec<Segment2D>) -> bool {
    for i in 0..segs.len() {
        if let Some((j, merged)) = find_collinear_partner(segs, i) {
            segs[i] = merged;
            segs.remove(j);
            return true;
        }
    }
    false
}

fn find_collinear_partner(segs: &[Segment2D], i: usize) -> Option<(usize, Segment2D)> {
    ((i + 1)..segs.len()).find_map(|j| try_merge_collinear(segs[i], segs[j]).map(|m| (j, m)))
}

fn try_merge_collinear(s1: Segment2D, s2: Segment2D) -> Option<Segment2D> {
    let (p0, shared, p1) = shared_endpoints(s1, s2)?;
    let u = [shared[0] - p0[0], shared[1] - p0[1]];
    let v = [p1[0] - shared[0], p1[1] - shared[1]];
    let (lu, lv) = (u[0].hypot(u[1]), v[0].hypot(v[1]));
    if lu < MIN_SEG_LEN_CM || lv < MIN_SEG_LEN_CM {
        return None;
    }
    let cross = (u[0] * v[1] - u[1] * v[0]).abs() / (lu * lv);
    let dot = (u[0] * v[0] + u[1] * v[1]) / (lu * lv);
    (cross < COLLINEAR_SIN_TOL && dot > COLLINEAR_COS_MIN).then_some((p0, p1))
}

fn shared_endpoints(s1: Segment2D, s2: Segment2D) -> Option<([f64; 2], [f64; 2], [f64; 2])> {
    let ((a, b), (c, d)) = (s1, s2);
    if dist2(b, c) < MIN_SEG_LEN_CM {
        Some((a, b, d))
    } else if dist2(b, d) < MIN_SEG_LEN_CM {
        Some((a, b, c))
    } else if dist2(a, c) < MIN_SEG_LEN_CM {
        Some((b, a, d))
    } else if dist2(a, d) < MIN_SEG_LEN_CM {
        Some((b, a, c))
    } else {
        None
    }
}

fn insert_silhouette_segments(
    ctx: &mut SketchWireContext<'_>,
    sk_id: DocumentSketchId,
    segments: &[Segment2D],
) -> Result<Vec<u64>, Error> {
    let mut geom = ctx
        .sketches
        .get(sk_id)
        .map_err(|e| Error(e.to_string()))?
        .geometry()
        .clone();
    let mut created = Vec::with_capacity(segments.len());
    for &(a, b) in segments {
        created.push(insert_construction_line(ctx, &mut geom, a, b)?);
    }
    ctx.sketches
        .replace_geometry(sk_id, geom)
        .map_err(|e| Error(e.to_string()))?;
    Ok(created)
}

fn insert_construction_line(
    ctx: &mut SketchWireContext<'_>,
    geom: &mut Sketch2D,
    a: [f64; 2],
    b: [f64; 2],
) -> Result<u64, Error> {
    let (p0, p1, lid) = (
        alloc_entity(ctx.allocator)?,
        alloc_entity(ctx.allocator)?,
        alloc_entity(ctx.allocator)?,
    );
    geom.add_defining_point(p0, a)
        .map_err(|e| Error(e.to_string()))?;
    geom.add_defining_point(p1, b)
        .map_err(|e| Error(e.to_string()))?;
    geom.add_line(lid, [p0, p1])
        .map_err(|e| Error(e.to_string()))?;
    geom.set_curve_construction(&[lid], true)
        .map_err(|e| Error(format!("line {}: set construction: {e}", lid.0)))?;
    Ok(lid.0)
}

fn dist2(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
