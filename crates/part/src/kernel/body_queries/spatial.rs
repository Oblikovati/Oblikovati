// SPDX-License-Identifier: GPL-2.0-only
//! Spatial body queries: locateUsingPoint, findUsingRay, minimumDistance (#4217).
use super::{hex_key, require_finite_point};
use crate::kernel::NamedSolid;
use crate::{
    history::DocumentEditHistory,
    identity::{DocumentGuid, ReferenceEnvelope},
};
use martensite_tkbrep::{
    brep::{BRepBuilder, BRepTool},
    topexp,
    topods::{self, Compound, Shape},
    toptools::IndexedDataMapOfShapeListOfShape,
};
use martensite_tkg3d::top_abs::{ShapeEnum, State};
use martensite_tkgeombase::gprop::GProps;
use martensite_tkmath::gp::Point3;
use martensite_tktopalgo::{
    brep_builder_api::{BRepBuilderAPIMakeEdge, BRepBuilderAPIMakeVertex},
    brep_class3d::BRepClass3dSolidClassifier,
    brep_extrema::BRepExtremaDistShapeShape,
    brep_gprop::BRepGProp,
};
use oblikovati_api::wire::{
    FindUsingRayResult, LocateUsingPointResult, LocatedEntityInfo, MinimumDistanceResult,
};

impl NamedSolid {
    /// Locate the nearest vertex, edge, or face within `proximity_tolerance` of `point`.
    pub fn body_locate_using_point(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        point: [f64; 3],
        entity_kind: &str,
        proximity_tolerance: f64,
    ) -> Result<LocateUsingPointResult, String> {
        require_finite_point(point, "point")?;
        if !proximity_tolerance.is_finite() || proximity_tolerance < 0.0 {
            return Err(format!(
                "proximityTolerance {proximity_tolerance}: expected finite non-negative length"
            ));
        }
        let filter = parse_entity_kind(entity_kind)?;
        let offsets = super::evaluate::transient_key_offsets(self, history, document)?;
        let probe = make_vertex_shape(point)?;
        let mut best: Option<LocatedEntityInfo> = None;

        if matches!(filter, None | Some("vertex")) {
            let mut v_idx = 0_u64;
            for key in self.subentity_reference_keys(history, document)? {
                let env = ReferenceEnvelope::decode(&key).map_err(|cause| cause.to_string())?;
                if env.kind != 3 {
                    continue;
                }
                v_idx += 1;
                let pt = self.subentity_point(history, document, &key)?;
                let dist = dist3(point, pt);
                if dist <= proximity_tolerance {
                    consider_best(
                        &mut best,
                        LocatedEntityInfo {
                            kind: "vertex".into(),
                            key: hex_key(&key),
                            transient_key: offsets.vertex_base + v_idx,
                            point: Some(pt.to_vec()),
                            distance: dist,
                        },
                    );
                }
            }
        }

        if matches!(filter, None | Some("edge")) {
            let edge_faces = if !self.is_surface() {
                let mut map = IndexedDataMapOfShapeListOfShape::default();
                topexp::map_shapes_and_ancestors(
                    self.native_shape(history, document)?,
                    ShapeEnum::Edge,
                    ShapeEnum::Face,
                    &mut map,
                )
                .map_err(|cause| cause.to_string())?;
                Some(map)
            } else {
                None
            };
            let subkeys = self.subentity_reference_keys(history, document)?;
            let mut e_idx = 0_u64;
            for key in subkeys {
                let env = ReferenceEnvelope::decode(&key).map_err(|cause| cause.to_string())?;
                if env.kind != 2 {
                    continue;
                }
                e_idx += 1;
                let edge_shape = self.native_edge(history, document, &key)?;
                if let Some(map) = &edge_faces
                    && is_seam_or_degenerate_edge(edge_shape, map)
                {
                    continue;
                }
                if let Some((dist, closest)) = closest_point_on_shape(&probe, edge_shape)?
                    && dist <= proximity_tolerance
                {
                    consider_best(
                        &mut best,
                        LocatedEntityInfo {
                            kind: "edge".into(),
                            key: hex_key(&key),
                            transient_key: offsets.edge_base + e_idx,
                            point: Some(closest.to_vec()),
                            distance: dist,
                        },
                    );
                }
            }
        }

        if matches!(filter, None | Some("face")) {
            let face_keys = self.face_reference_keys(history, document)?;
            for (idx, key) in face_keys.into_iter().enumerate() {
                let face_shape = self.native_face(history, document, &key)?;
                if let Some((dist, closest)) = closest_point_on_shape(&probe, face_shape)?
                    && dist <= proximity_tolerance
                {
                    consider_best(
                        &mut best,
                        LocatedEntityInfo {
                            kind: "face".into(),
                            key: hex_key(&key),
                            transient_key: (idx as u64) + 1,
                            point: Some(closest.to_vec()),
                            distance: dist,
                        },
                    );
                }
            }
        }

        match best {
            Some(entity) => Ok(LocateUsingPointResult {
                found: true,
                entity,
            }),
            None => Ok(LocateUsingPointResult {
                found: false,
                entity: LocatedEntityInfo::default(),
            }),
        }
    }

    /// Cast a forward ray against faces (and edges/vertices when `radius > 0`), nearest first.
    pub fn body_find_using_ray(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        origin: [f64; 3],
        direction: [f64; 3],
        radius: f64,
        find_first_only: bool,
    ) -> Result<FindUsingRayResult, String> {
        require_finite_point(origin, "origin")?;
        require_finite_point(direction, "direction")?;
        let unit = normalize3(direction)
            .ok_or_else(|| format!("ray direction {direction:?}: expected nonzero vector"))?;
        if !radius.is_finite() || radius < 0.0 {
            return Err(format!(
                "ray radius {radius}: expected finite non-negative length"
            ));
        }

        let mut hits = Vec::new();
        let face_hits = self.face_hits_on_line(history, document, [origin, unit])?;
        for (idx, (key, reach)) in face_hits.into_iter().enumerate() {
            let pt = [
                origin[0] + unit[0] * reach,
                origin[1] + unit[1] * reach,
                origin[2] + unit[2] * reach,
            ];
            hits.push(LocatedEntityInfo {
                kind: "face".into(),
                key: hex_key(&key),
                transient_key: (idx as u64) + 1,
                point: Some(pt.to_vec()),
                distance: reach,
            });
        }

        if radius > 0.0 {
            let edge_hits = self.edge_hits_on_ray(history, document, [origin, unit], radius)?;
            for (idx, hit) in edge_hits
                .into_iter()
                .filter(|h| h.distance <= radius)
                .enumerate()
            {
                let pt = [
                    origin[0] + unit[0] * hit.reach,
                    origin[1] + unit[1] * hit.reach,
                    origin[2] + unit[2] * hit.reach,
                ];
                hits.push(LocatedEntityInfo {
                    kind: "edge".into(),
                    key: hex_key(&hit.key),
                    transient_key: (idx as u64) + 1,
                    point: Some(pt.to_vec()),
                    distance: hit.reach,
                });
            }
            let vertex_hits =
                self.named_vertex_hits_on_ray(history, document, [origin, unit], radius)?;
            for (idx, hit) in vertex_hits.into_iter().enumerate() {
                hits.push(LocatedEntityInfo {
                    kind: "vertex".into(),
                    key: hex_key(&hit.key),
                    transient_key: (idx as u64) + 1,
                    point: Some(hit.point.to_vec()),
                    distance: hit.reach,
                });
            }
        }

        hits.sort_by(|a, b| {
            a.distance
                .total_cmp(&b.distance)
                .then(a.kind.cmp(&b.kind))
                .then(a.key.cmp(&b.key))
        });
        if find_first_only && hits.len() > 1 {
            hits.truncate(1);
        }
        Ok(FindUsingRayResult {
            hits: (!hits.is_empty()).then_some(hits),
        })
    }

    /// Compute the minimum distance between this body and a probe polyline, minus `radius` (clamped at 0).
    pub fn body_minimum_distance(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        points: &[[f64; 3]],
        radius: f64,
    ) -> Result<MinimumDistanceResult, String> {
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
        let shape = self.native_shape(history, document)?;

        // If any probe vertex is already inside or on the solid, raw distance is 0.
        if !self.is_surface() {
            for &pt in points {
                let p = Point3::new(pt[0], pt[1], pt[2]);
                if let Ok(cls) = BRepClass3dSolidClassifier::with_point(
                    shape,
                    &p,
                    crate::tolerances::GEOMETRIC_COINCIDENCE_TOL,
                ) && matches!(cls.state(), State::In | State::On)
                {
                    return Ok(MinimumDistanceResult { distance: 0.0 });
                }
            }
        }

        let probe = make_probe_shape(points)?;
        let extrema = BRepExtremaDistShapeShape::with_shapes(&probe, shape, Default::default())
            .map_err(|cause| format!("body minimumDistance: {cause}"))?;
        if !extrema.is_done() {
            return Err("body minimumDistance: extrema computation did not converge".into());
        }
        let raw = extrema
            .value()
            .map_err(|cause| format!("body minimumDistance value: {cause}"))?;
        let distance = (raw - radius).max(0.0);
        Ok(MinimumDistanceResult { distance })
    }

    /// Resolve a body, face, edge, or vertex hex wire key on this body into a `TopoDS_Shape`.
    pub(crate) fn resolve_any_shape_by_wire_key(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &str,
    ) -> Result<Shape, String> {
        let trimmed = key.trim();
        if self.matches_body_or_empty_key(history, document, trimmed) {
            return self.native_shape(history, document).cloned();
        }
        self.resolve_face_by_wire_key(history, document, trimmed)
            .or_else(|_| {
                self.resolve_edge_by_wire_key(history, document, trimmed)
                    .cloned()
            })
            .or_else(|_| {
                self.resolve_vertex_point_cm(history, document, trimmed)
                    .and_then(make_vertex_shape)
            })
    }

    /// Resolve a vertex hex wire key on this body to its 3D coordinates in centimeters.
    pub(crate) fn resolve_vertex_point_cm(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &str,
    ) -> Result<[f64; 3], String> {
        let trimmed = key.trim();
        let raw = super::decode_hex_key(trimmed)?;
        let env = ReferenceEnvelope::decode(&raw).map_err(|cause| cause.to_string())?;
        if env.kind != 3 {
            return Err(format!(
                "vertex key {trimmed:?}: expected a vertex reference key"
            ));
        }
        self.subentity_point(history, document, &raw)
    }

    fn matches_body_or_empty_key(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        trimmed: &str,
    ) -> bool {
        trimmed.is_empty()
            || self
                .body_reference_key(history, document)
                .is_ok_and(|raw| hex_key(raw).eq_ignore_ascii_case(trimmed))
    }

    /// Compute the exact B-Rep surface area (in cm²) of one face resolved by wire key.
    pub(crate) fn face_area_cm2(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        face_key: &str,
    ) -> Result<f64, String> {
        let face_shape = self.resolve_face_by_wire_key(history, document, face_key)?;
        let mut props = GProps::new();
        BRepGProp::surface_properties(&face_shape, &mut props, false, false)
            .map_err(|cause| format!("face area {face_key:?}: {cause}"))?;
        Ok(props.mass().abs())
    }
}

pub(crate) fn shape_distance_cm(a: &Shape, b: &Shape) -> Result<f64, String> {
    let extrema = BRepExtremaDistShapeShape::with_shapes(a, b, Default::default())
        .map_err(|cause| format!("shape distance: {cause}"))?;
    if !extrema.is_done() {
        return Err("shape distance: extrema computation did not converge".into());
    }
    extrema
        .value()
        .map(|v| v.max(0.0))
        .map_err(|cause| format!("shape distance value: {cause}"))
}

fn is_seam_or_degenerate_edge(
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
    let mut distinct: Vec<&Shape> = Vec::new();
    for face in adjacent {
        if !distinct.iter().any(|seen| seen.is_same(face)) {
            distinct.push(face);
        }
    }
    distinct.len() == 1
        && topods::face(distinct[0])
            .is_ok_and(|f| BRepTool::is_closed_on_face(&edge, &f).unwrap_or(false))
}

fn parse_entity_kind(spelling: &str) -> Result<Option<&'static str>, String> {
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

fn consider_best(best: &mut Option<LocatedEntityInfo>, candidate: LocatedEntityInfo) {
    let replace = match best {
        None => true,
        Some(current) => candidate.distance < current.distance,
    };
    if replace {
        *best = Some(candidate);
    }
}

fn make_vertex_shape(point: [f64; 3]) -> Result<Shape, String> {
    let p = Point3::new(point[0], point[1], point[2]);
    let vertex = BRepBuilderAPIMakeVertex::new(p)
        .map_err(|cause| cause.to_string())?
        .vertex()
        .map_err(|cause| cause.to_string())?;
    Ok(Shape::from(vertex))
}

fn make_probe_shape(points: &[[f64; 3]]) -> Result<Shape, String> {
    if points.len() == 1 {
        return make_vertex_shape(points[0]);
    }
    let (builder, mut compound, mut added) = (BRepBuilder::default(), Compound::default(), 0_usize);
    builder.make_compound(&mut compound);
    for pair in points.windows(2) {
        if dist3(pair[0], pair[1]) <= crate::tolerances::SINGULARITY_TOL {
            continue;
        }
        let edge = make_segment_edge(pair[0], pair[1])?;
        builder
            .add(&mut compound, &edge)
            .map_err(|c| c.to_string())?;
        added += 1;
    }
    if added == 0 {
        make_vertex_shape(points[0])
    } else {
        Ok(Shape::from(compound))
    }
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

fn closest_point_on_shape(
    probe: &Shape,
    target: &Shape,
) -> Result<Option<(f64, [f64; 3])>, String> {
    let extrema = BRepExtremaDistShapeShape::with_shapes(probe, target, Default::default())
        .map_err(|cause| cause.to_string())?;
    if !extrema.is_done() || extrema.nb_solution() < 1 {
        return Ok(None);
    }
    let dist = extrema.value().map_err(|cause| cause.to_string())?;
    let pt = extrema
        .point_on_shape2(1)
        .map_err(|cause| cause.to_string())?;
    Ok(Some((dist, [pt.x(), pt.y(), pt.z()])))
}

fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

fn normalize3(v: [f64; 3]) -> Option<[f64; 3]> {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if !len.is_finite() || len <= crate::tolerances::SINGULARITY_TOL {
        return None;
    }
    Some([v[0] / len, v[1] / len, v[2] / len])
}
