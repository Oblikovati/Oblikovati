// SPDX-License-Identifier: GPL-2.0-only
//! Helper functions for spatial body queries (`locateUsingPoint`, `findUsingRay`, `minimumDistance`).

use super::require_finite_point;
use martensite_tkbrep::{
    brep::{BRepBuilder, BRepTool},
    topexp,
    topods::{self, Compound, Shape},
    toptools::IndexedDataMapOfShapeListOfShape,
};
use martensite_tkg3d::top_abs::{ShapeEnum, State};
use martensite_tkmath::gp::Point3;
use martensite_tktopalgo::{
    brep_builder_api::{BRepBuilderAPIMakeEdge, BRepBuilderAPIMakeVertex},
    brep_class3d::BRepClass3dSolidClassifier,
    brep_extrema::BRepExtremaDistShapeShape,
};
use oblikovati_api::wire::LocatedEntityInfo;

pub(super) fn build_edge_face_map(
    shape: &Shape,
) -> Result<IndexedDataMapOfShapeListOfShape, String> {
    let mut map = IndexedDataMapOfShapeListOfShape::default();
    topexp::map_shapes_and_ancestors(shape, ShapeEnum::Edge, ShapeEnum::Face, &mut map)
        .map_err(|cause| cause.to_string())?;
    Ok(map)
}

pub(super) fn is_seam_or_degenerate_edge(
    edge_shape: &Shape,
    edge_faces: &IndexedDataMapOfShapeListOfShape,
) -> bool {
    let Ok(edge) = topods::edge(edge_shape) else {
        return false;
    };
    if BRepTool::degenerated(&edge).unwrap_or(false) {
        return true;
    }
    let Ok(adjacent) = edge_faces.find_from_key(edge_shape) else {
        return false;
    };
    single_distinct_face(adjacent).is_some_and(|face| {
        topods::face(face).is_ok_and(|f| BRepTool::is_closed_on_face(&edge, &f).unwrap_or(false))
    })
}

fn single_distinct_face<'a, I>(adjacent: I) -> Option<&'a Shape>
where
    I: IntoIterator<Item = &'a Shape>,
{
    let mut only: Option<&'a Shape> = None;
    for face in adjacent {
        match only {
            None => only = Some(face),
            Some(first) if first.is_same(face) => {}
            Some(_) => return None,
        }
    }
    only
}

pub(super) fn parse_entity_kind(spelling: &str) -> Result<Option<&'static str>, String> {
    match spelling {
        "" => Ok(None),
        "vertex" => Ok(Some("vertex")),
        "edge" => Ok(Some("edge")),
        "face" => Ok(Some("face")),
        other => Err(format!(
            "unknown entity kind {other:?} (want vertex, edge or face)"
        )),
    }
}

pub(super) fn consider_best(best: &mut Option<LocatedEntityInfo>, candidate: LocatedEntityInfo) {
    let replace = match best {
        None => true,
        Some(current) => candidate.distance < current.distance,
    };
    if replace {
        *best = Some(candidate);
    }
}

pub(super) fn make_vertex_shape(point: [f64; 3]) -> Result<Shape, String> {
    let p = Point3::new(point[0], point[1], point[2]);
    let vertex = BRepBuilderAPIMakeVertex::new(p)
        .map_err(|cause| cause.to_string())?
        .vertex()
        .map_err(|cause| cause.to_string())?;
    Ok(Shape::from(vertex))
}

pub(super) fn make_probe_shape(points: &[[f64; 3]]) -> Result<Shape, String> {
    if points.len() == 1 {
        return make_vertex_shape(points[0]);
    }
    let (builder, mut compound) = (BRepBuilder::default(), Compound::default());
    builder.make_compound(&mut compound);
    if add_probe_segments(&builder, &mut compound, points)? == 0 {
        make_vertex_shape(points[0])
    } else {
        Ok(Shape::from(compound))
    }
}

fn add_probe_segments(
    builder: &BRepBuilder,
    compound: &mut Compound,
    points: &[[f64; 3]],
) -> Result<usize, String> {
    let mut added = 0_usize;
    for pair in points.windows(2) {
        if dist3(pair[0], pair[1]) <= crate::tolerances::SINGULARITY_TOL {
            continue;
        }
        let edge = make_segment_edge(pair[0], pair[1])?;
        builder.add(compound, &edge).map_err(|c| c.to_string())?;
        added += 1;
    }
    Ok(added)
}

fn make_segment_edge(a: [f64; 3], b: [f64; 3]) -> Result<Shape, String> {
    let edge = BRepBuilderAPIMakeEdge::from_points(
        Point3::new(a[0], a[1], a[2]),
        Point3::new(b[0], b[1], b[2]),
    )
    .map_err(|c| c.to_string())?
    .edge()
    .map_err(|c| c.to_string())?;
    Ok(Shape::from(edge))
}

pub(super) fn closest_point_on_shape(
    probe: &Shape,
    target: &Shape,
) -> Result<Option<(f64, [f64; 3])>, String> {
    let nearest = nearest_places(probe, target)?;
    Ok(nearest.map(|(distance, places)| (distance, places[0])))
}

/// A distance in cm and the places that have it.
type NearestPlaces = (f64, Vec<[f64; 3]>);

/// The least distance between two shapes in cm, and each place of `target` that has it. All
/// measurements of a distance use this function (#4405).
pub(super) fn nearest_places(
    probe: &Shape,
    target: &Shape,
) -> Result<Option<NearestPlaces>, String> {
    let extrema = BRepExtremaDistShapeShape::with_shapes(probe, target, Default::default())
        .map_err(|cause| cause.to_string())?;
    if !extrema.is_done() || extrema.nb_solution() < 1 {
        return Ok(None);
    }
    let distance = extrema.value().map_err(|cause| cause.to_string())?;
    let places = (1..=extrema.nb_solution()).map(|index| {
        let place = extrema.point_on_shape2(index);
        let place = place.map_err(|cause| cause.to_string())?;
        Ok([place.x(), place.y(), place.z()])
    });
    Ok(Some((distance, places.collect::<Result<_, String>>()?)))
}

pub(super) fn validate_probe_args(points: &[[f64; 3]], radius: f64) -> Result<(), String> {
    if points.is_empty() {
        return Err("probe points: expected at least one point".into());
    }
    for &pt in points {
        require_finite_point(pt, "probe point")?;
    }
    if !radius.is_finite() || radius < 0.0 {
        return Err(format!(
            "radius {radius}: expected finite non-negative length"
        ));
    }
    Ok(())
}

pub(super) fn any_point_in_or_on_solid(shape: &Shape, points: &[[f64; 3]]) -> bool {
    points.iter().any(|&pt| {
        let p = Point3::new(pt[0], pt[1], pt[2]);
        BRepClass3dSolidClassifier::with_point(
            shape,
            &p,
            crate::tolerances::GEOMETRIC_COINCIDENCE_TOL,
        )
        .is_ok_and(|cls| matches!(cls.state(), State::In | State::On))
    })
}

pub(super) fn extrema_raw_distance(probe: &Shape, shape: &Shape) -> Result<f64, String> {
    let extrema = BRepExtremaDistShapeShape::with_shapes(probe, shape, Default::default())
        .map_err(|cause| format!("body minimumDistance: {cause}"))?;
    if !extrema.is_done() {
        return Err("body minimumDistance: extrema computation did not converge".into());
    }
    extrema
        .value()
        .map_err(|cause| format!("body minimumDistance value: {cause}"))
}

pub(super) fn ray_point(origin: [f64; 3], unit: [f64; 3], reach: f64) -> Vec<f64> {
    vec![
        origin[0] + unit[0] * reach,
        origin[1] + unit[1] * reach,
        origin[2] + unit[2] * reach,
    ]
}

pub(super) fn sort_and_truncate_hits(hits: &mut Vec<LocatedEntityInfo>, find_first_only: bool) {
    hits.sort_by(|a, b| {
        a.distance
            .total_cmp(&b.distance)
            .then(a.kind.cmp(&b.kind))
            .then(a.key.cmp(&b.key))
    });
    if find_first_only && hits.len() > 1 {
        hits.truncate(1);
    }
}

pub(super) fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

pub(super) fn normalize3(v: [f64; 3]) -> Option<[f64; 3]> {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if !len.is_finite() || len <= crate::tolerances::SINGULARITY_TOL {
        return None;
    }
    Some([v[0] / len, v[1] / len, v[2] / len])
}
