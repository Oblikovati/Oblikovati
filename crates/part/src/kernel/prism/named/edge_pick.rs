// SPDX-License-Identifier: GPL-2.0-only
//! Exact edge-to-segment queries for viewport selection (#4045).
use super::*;
use crate::identity::ReferenceEnvelope;
use martensite_tkmath::gp::Point3;
use martensite_tktopalgo::{
    brep_builder_api::BRepBuilderAPIMakeEdge, brep_extrema::BRepExtremaDistShapeShape,
};

/// One named edge's minimum distance to a finite view segment.
#[derive(Clone, Debug, PartialEq)]
pub struct NamedEdgeHit {
    pub key: Vec<u8>,
    pub distance: f64,
    pub reach: f64,
    /// The point of the edge that is nearest to the ray.
    pub point: [f64; 3],
}

impl NamedSolid {
    /// Sample one named edge for display; example: `body.edge_display_segments(&history, document, key, 0.01)?`.
    pub fn edge_display_segments(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
        deflection: f64,
    ) -> Result<Vec<[[f64; 3]; 2]>, String> {
        let shape = self.native_edge(history, document, key)?;
        edge_segments(shape, deflection).map_err(|cause| format!("edge {key:?}: {cause}"))
    }
    /// Query named edges on a forward view ray over the analytic body bounds.
    /// Example: `body.edge_hits_on_ray(&history, document, [point, direction], tolerance)?`.
    pub fn edge_hits_on_ray(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        [point, direction]: [[f64; 3]; 2],
        tolerance: f64,
    ) -> Result<Vec<NamedEdgeHit>, String> {
        if !tolerance.is_finite() || tolerance <= 0. {
            return Err(format!(
                "edge pick tolerance {tolerance}: expected a finite positive length"
            ));
        }
        let body = self.native_shape(history, document)?;
        let Some(end) = ray_end(body, point, direction, tolerance)? else {
            return Ok(Vec::new());
        };
        self.edge_hits_on_segment(history, document, [point, end])
    }
    /// Query analytic edge distances in deterministic depth order.
    /// Example: `body.edge_hits_on_segment(&history, document, [near, far])?`.
    pub fn edge_hits_on_segment(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        segment: [[f64; 3]; 2],
    ) -> Result<Vec<NamedEdgeHit>, String> {
        let (ray, dir) = segment_edge(segment)?;
        let mut hits = Vec::new();
        for key in self.subentity_reference_keys(history, document)? {
            if is_edge_reference(&key)? {
                let edge = self.native_edge(history, document, &key)?;
                hits.push(edge_distance(edge, &ray, &key, segment[0], dir)?);
            }
        }
        hits.sort_by(compare_edge_hits);
        Ok(hits)
    }

    pub(crate) fn native_edge<'a>(
        &'a self,
        history: &'a DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
    ) -> Result<&'a Shape, String> {
        match self {
            Self::Prism(body) => body
                .subentity_bindings
                .as_ref()
                .ok_or("edge selection: expected certified subentities")?
                .bind(history, document, key, 2)
                .map(|entry| &entry.shape),
            Self::Derived(body) => body.native_edge(history, document, key),
        }
    }
}

fn is_edge_reference(key: &[u8]) -> Result<bool, String> {
    Ok(ReferenceEnvelope::decode(key)
        .map_err(|c| c.to_string())?
        .kind
        == 2)
}

fn compare_edge_hits(a: &NamedEdgeHit, b: &NamedEdgeHit) -> std::cmp::Ordering {
    a.reach
        .total_cmp(&b.reach)
        .then(a.distance.total_cmp(&b.distance))
        .then(a.key.cmp(&b.key))
}

fn ray_end(
    body: &Shape,
    pt: [f64; 3],
    dir: [f64; 3],
    tol: f64,
) -> Result<Option<[f64; 3]>, String> {
    let unit = normalize_pick_ray(pt, dir)?;
    let (min, max) = body_bounds(body)?;
    let Some(far) = expanded_bounds_exit(pt, unit, min, max, tol)? else {
        return Ok(None);
    };
    Ok(Some(std::array::from_fn(|a| pt[a] + unit[a] * (far + tol))))
}

fn normalize_pick_ray(point: [f64; 3], dir: [f64; 3]) -> Result<[f64; 3], String> {
    let len = dir[0].hypot(dir[1]).hypot(dir[2]);
    if !len.is_finite() || len == 0. || point.iter().any(|v| !v.is_finite()) {
        return Err(format!(
            "edge ray {point:?} {dir:?}: expected finite point and nonzero direction"
        ));
    }
    Ok(dir.map(|v| v / len))
}

fn body_bounds(body: &Shape) -> Result<([f64; 3], [f64; 3]), String> {
    use martensite_tkmath::bnd::BoundingBox3;
    use martensite_tktopalgo::brep_bnd_lib::BRepBndLib;
    let mut bounds = BoundingBox3::default();
    BRepBndLib::add_optimal(body, &mut bounds, false, false).map_err(|c| c.to_string())?;
    if bounds.is_void() {
        return Err("edge ray bounds: expected a nonempty body".into());
    }
    let l = bounds.limits();
    Ok(([l.x_min, l.y_min, l.z_min], [l.x_max, l.y_max, l.z_max]))
}

fn expanded_bounds_exit(
    pt: [f64; 3],
    dir: [f64; 3],
    min: [f64; 3],
    max: [f64; 3],
    tol: f64,
) -> Result<Option<f64>, String> {
    let (mut enter, mut exit) = (0.0_f64, f64::INFINITY);
    for a in 0..3 {
        let Some((ne, nx)) = slab_clip(pt[a], dir[a], min[a] - tol, max[a] + tol, (enter, exit))?
        else {
            return Ok(None);
        };
        (enter, exit) = (ne, nx);
    }
    if !exit.is_finite() {
        return Err(format!("edge ray exit {exit}: expected finite body bounds"));
    }
    Ok(Some(exit))
}

fn slab_clip(
    p: f64,
    d: f64,
    low: f64,
    high: f64,
    (enter, exit): (f64, f64),
) -> Result<Option<(f64, f64)>, String> {
    if !low.is_finite() || !high.is_finite() || low > high {
        return Err(format!(
            "edge bounds {low}..{high}: expected finite ordered bounds"
        ));
    }
    if d == 0. {
        return Ok((p >= low && p <= high).then_some((enter, exit)));
    }
    let (t0, t1) = ((low - p) / d, (high - p) / d);
    let (ne, nx) = (enter.max(t0.min(t1)), exit.min(t0.max(t1)));
    Ok((ne <= nx).then_some((ne, nx)))
}

fn segment_edge([start, end]: [[f64; 3]; 2]) -> Result<(Shape, [f64; 3]), String> {
    let delta = std::array::from_fn::<_, 3, _>(|index| end[index] - start[index]);
    let length = delta[0].hypot(delta[1]).hypot(delta[2]);
    if !length.is_finite()
        || length == 0.
        || start.iter().chain(&end).any(|value| !value.is_finite())
    {
        return Err(format!(
            "view segment {start:?}..{end:?}: expected finite distinct points"
        ));
    }
    let point = |value: [f64; 3]| Point3::new(value[0], value[1], value[2]);
    let ray = BRepBuilderAPIMakeEdge::from_points(point(start), point(end))
        .and_then(|maker| maker.edge())
        .map_err(|cause| cause.to_string())?;
    Ok((ray.into_shape(), delta.map(|value| value / length)))
}

fn edge_distance(
    edge: &Shape,
    ray: &Shape,
    key: &[u8],
    start: [f64; 3],
    dir: [f64; 3],
) -> Result<NamedEdgeHit, String> {
    let ext = BRepExtremaDistShapeShape::with_shapes(edge, ray, Default::default())
        .map_err(|c| c.to_string())?;
    let distance = checked_extrema_distance(&ext, key)?;
    let (reach, point) = nearest_extrema_solution(&ext, key, start, dir)?;
    Ok(NamedEdgeHit {
        key: key.to_vec(),
        distance,
        reach,
        point,
    })
}

fn checked_extrema_distance(ext: &BRepExtremaDistShapeShape, key: &[u8]) -> Result<f64, String> {
    let distance = ext.value().map_err(|c| c.to_string())?;
    if !ext.is_done() || ext.nb_solution() <= 0 || !distance.is_finite() || distance < 0. {
        let n = ext.nb_solution();
        return Err(format!(
            "edge {key:?}, distance {distance}, solutions {n}: expected completed finite extrema"
        ));
    }
    Ok(distance)
}

fn nearest_extrema_solution(
    ext: &BRepExtremaDistShapeShape,
    key: &[u8],
    start: [f64; 3],
    dir: [f64; 3],
) -> Result<(f64, [f64; 3]), String> {
    let (mut reach, mut nearest) = (f64::INFINITY, start);
    for i in 1..=ext.nb_solution() {
        let val = extrema_ray_reach(ext, i, key, start, dir)?;
        if val < reach {
            let e = ext.point_on_shape1(i).map_err(|c| c.to_string())?;
            (reach, nearest) = (val, [e.x(), e.y(), e.z()]);
        }
    }
    Ok((reach, nearest))
}

fn extrema_ray_reach(
    ext: &BRepExtremaDistShapeShape,
    i: i32,
    key: &[u8],
    start: [f64; 3],
    dir: [f64; 3],
) -> Result<f64, String> {
    let p = ext.point_on_shape2(i).map_err(|c| c.to_string())?;
    let val =
        (p.x() - start[0]) * dir[0] + (p.y() - start[1]) * dir[1] + (p.z() - start[2]) * dir[2];
    if !val.is_finite() {
        return Err(format!(
            "edge {key:?}, ray reach {val}: expected a finite distance"
        ));
    }
    Ok(val)
}

/// Sample one native edge for display, in the coordinates of its shape.
pub(crate) fn edge_segments(shape: &Shape, deflection: f64) -> Result<Vec<[[f64; 3]; 2]>, String> {
    use martensite_tkbrep::{brep_adaptor::BRepAdaptorCurve, topods};
    use martensite_tkg3d::adaptor3d::Adaptor3dCurve;
    let edge = topods::edge(shape).map_err(|c| c.to_string())?;
    let curve = BRepAdaptorCurve::with_edge(&edge).map_err(|c| c.to_string())?;
    let range = [
        curve.first_parameter().map_err(|c| c.to_string())?,
        curve.last_parameter().map_err(|c| c.to_string())?,
    ];
    let eff = super::super::mesh::effective_chord_error(shape, deflection);
    let params = super::discretize::curve_parameters(shape, range, eff)?;
    let pts = eval_edge_points(&curve, params)?;
    Ok(pts.windows(2).map(|w| [w[0], w[1]]).collect())
}

fn eval_edge_points(
    curve: &martensite_tkbrep::brep_adaptor::BRepAdaptorCurve,
    params: Vec<f64>,
) -> Result<Vec<[f64; 3]>, String> {
    use martensite_tkg3d::adaptor3d::Adaptor3dCurve;
    let mut pts = Vec::with_capacity(params.len());
    for t in params {
        let p = curve.value(t).map_err(|c| c.to_string())?;
        pts.push([p.x(), p.y(), p.z()]);
    }
    if pts.iter().flatten().any(|v| !v.is_finite()) {
        return Err(format!(
            "display points {pts:?}: expected finite coordinates"
        ));
    }
    Ok(pts)
}
