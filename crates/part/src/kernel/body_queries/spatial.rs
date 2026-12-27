// SPDX-License-Identifier: GPL-2.0-only
//! Spatial body queries: locateUsingPoint, findUsingRay, minimumDistance (#4217).
use super::spatial_helpers::{
    any_point_in_or_on_solid, build_edge_face_map, closest_point_on_shape, consider_best, dist3,
    extrema_raw_distance, is_seam_or_degenerate_edge, make_probe_shape, make_vertex_shape,
    normalize3, parse_entity_kind, ray_point, sort_and_truncate_hits, validate_probe_args,
};
use super::{hex_key, require_finite_point};
use crate::kernel::NamedSolid;
use crate::{
    history::DocumentEditHistory,
    identity::{DocumentGuid, ReferenceEnvelope},
};
use martensite_tkbrep::topods::Shape;
use martensite_tkgeombase::gprop::GProps;
use martensite_tktopalgo::{brep_extrema::BRepExtremaDistShapeShape, brep_gprop::BRepGProp};
use oblikovati_api::wire::{
    FindUsingRayResult, LocateUsingPointResult, LocatedEntityInfo, MinimumDistanceResult,
};

struct LocateCtx<'a> {
    history: &'a DocumentEditHistory,
    document: DocumentGuid,
    point: [f64; 3],
    tol: f64,
    probe: &'a Shape,
}

impl<'a> LocateCtx<'a> {
    fn new(
        history: &'a DocumentEditHistory,
        document: DocumentGuid,
        point: [f64; 3],
        tol: f64,
        probe: &'a Shape,
    ) -> Self {
        Self {
            history,
            document,
            point,
            tol,
            probe,
        }
    }
}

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
        require_non_negative(proximity_tolerance, "proximityTolerance")?;
        let filter = parse_entity_kind(entity_kind)?;
        let offsets = super::evaluate::transient_key_offsets(self, history, document)?;
        let probe = make_vertex_shape(point)?;
        let ctx = LocateCtx::new(history, document, point, proximity_tolerance, &probe);
        Ok(locate_result_from(
            self.locate_matching_entities(&ctx, filter, &offsets)?,
        ))
    }

    fn locate_matching_entities(
        &self,
        ctx: &LocateCtx<'_>,
        filter: Option<&str>,
        offsets: &super::evaluate::TransientKeyOffsets,
    ) -> Result<Option<LocatedEntityInfo>, String> {
        let mut best: Option<LocatedEntityInfo> = None;
        if matches!(filter, None | Some("vertex")) {
            self.locate_vertex_near(ctx, offsets.vertex_base, &mut best)?;
        }
        if matches!(filter, None | Some("edge")) {
            self.locate_edge_near(ctx, offsets.edge_base, &mut best)?;
        }
        if matches!(filter, None | Some("face")) {
            self.locate_face_near(ctx, &mut best)?;
        }
        Ok(best)
    }

    fn locate_vertex_near(
        &self,
        ctx: &LocateCtx<'_>,
        vertex_base: u64,
        best: &mut Option<LocatedEntityInfo>,
    ) -> Result<(), String> {
        let mut v_idx = 0_u64;
        for key in self.subentity_reference_keys(ctx.history, ctx.document)? {
            if subentity_is_kind(&key, 3)? {
                v_idx += 1;
                self.consider_vertex_near(ctx, &key, vertex_base + v_idx, best)?;
            }
        }
        Ok(())
    }

    fn consider_vertex_near(
        &self,
        ctx: &LocateCtx<'_>,
        key: &[u8],
        transient_key: u64,
        best: &mut Option<LocatedEntityInfo>,
    ) -> Result<(), String> {
        let pt = self.subentity_point(ctx.history, ctx.document, key)?;
        let dist = dist3(ctx.point, pt);
        if dist <= ctx.tol {
            consider_best(best, located_info("vertex", key, transient_key, pt, dist));
        }
        Ok(())
    }

    fn locate_edge_near(
        &self,
        ctx: &LocateCtx<'_>,
        edge_base: u64,
        best: &mut Option<LocatedEntityInfo>,
    ) -> Result<(), String> {
        let edge_faces = self.edge_face_map_for_locate(ctx)?;
        let mut e_idx = 0_u64;
        for key in self.subentity_reference_keys(ctx.history, ctx.document)? {
            if !subentity_is_kind(&key, 2)? {
                continue;
            }
            e_idx += 1;
            self.consider_edge_near(ctx, &key, edge_base + e_idx, edge_faces.as_ref(), best)?;
        }
        Ok(())
    }

    fn edge_face_map_for_locate(
        &self,
        ctx: &LocateCtx<'_>,
    ) -> Result<Option<martensite_tkbrep::toptools::IndexedDataMapOfShapeListOfShape>, String> {
        if self.is_surface() {
            return Ok(None);
        }
        Ok(Some(build_edge_face_map(
            self.native_shape(ctx.history, ctx.document)?,
        )?))
    }

    fn consider_edge_near(
        &self,
        ctx: &LocateCtx<'_>,
        key: &[u8],
        transient_key: u64,
        edge_faces: Option<&martensite_tkbrep::toptools::IndexedDataMapOfShapeListOfShape>,
        best: &mut Option<LocatedEntityInfo>,
    ) -> Result<(), String> {
        let edge = self.native_edge(ctx.history, ctx.document, key)?;
        if edge_faces.is_some_and(|m| is_seam_or_degenerate_edge(edge, m)) {
            return Ok(());
        }
        if let Some((dist, pt)) = closest_point_on_shape(ctx.probe, edge)?
            && dist <= ctx.tol
        {
            consider_best(best, located_info("edge", key, transient_key, pt, dist));
        }
        Ok(())
    }

    fn locate_face_near(
        &self,
        ctx: &LocateCtx<'_>,
        best: &mut Option<LocatedEntityInfo>,
    ) -> Result<(), String> {
        for (idx, key) in self
            .face_reference_keys(ctx.history, ctx.document)?
            .into_iter()
            .enumerate()
        {
            let face_shape = self.native_face(ctx.history, ctx.document, &key)?;
            if let Some((dist, pt)) = closest_point_on_shape(ctx.probe, face_shape)?
                && dist <= ctx.tol
            {
                consider_best(best, located_info("face", &key, (idx as u64) + 1, pt, dist));
            }
        }
        Ok(())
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
        let unit = validate_ray_args(origin, direction, radius)?;
        let mut hits = self.collect_ray_face_hits(history, document, origin, unit)?;
        if radius > 0.0 {
            self.append_ray_edge_hits(history, document, [origin, unit], radius, &mut hits)?;
            self.append_ray_vertex_hits(history, document, [origin, unit], radius, &mut hits)?;
        }
        sort_and_truncate_hits(&mut hits, find_first_only);
        Ok(FindUsingRayResult {
            hits: (!hits.is_empty()).then_some(hits),
        })
    }

    fn collect_ray_face_hits(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        origin: [f64; 3],
        unit: [f64; 3],
    ) -> Result<Vec<LocatedEntityInfo>, String> {
        let face_hits = self.face_hits_on_line(history, document, [origin, unit])?;
        Ok(face_hits
            .into_iter()
            .enumerate()
            .map(|(idx, (key, reach))| LocatedEntityInfo {
                kind: "face".into(),
                key: hex_key(&key),
                transient_key: (idx as u64) + 1,
                point: Some(ray_point(origin, unit, reach)),
                distance: reach,
            })
            .collect())
    }

    fn append_ray_edge_hits(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        ray: [[f64; 3]; 2],
        radius: f64,
        hits: &mut Vec<LocatedEntityInfo>,
    ) -> Result<(), String> {
        let edge_hits = self.edge_hits_on_ray(history, document, ray, radius)?;
        let filtered = edge_hits.into_iter().filter(|h| h.distance <= radius);
        for (idx, hit) in filtered.enumerate() {
            let pt = ray_point(ray[0], ray[1], hit.reach);
            hits.push(ray_hit_info("edge", &hit.key, idx, pt, hit.reach));
        }
        Ok(())
    }

    fn append_ray_vertex_hits(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        ray: [[f64; 3]; 2],
        radius: f64,
        hits: &mut Vec<LocatedEntityInfo>,
    ) -> Result<(), String> {
        let vertex_hits = self.named_vertex_hits_on_ray(history, document, ray, radius)?;
        for (idx, hit) in vertex_hits.into_iter().enumerate() {
            hits.push(LocatedEntityInfo {
                kind: "vertex".into(),
                key: hex_key(&hit.key),
                transient_key: (idx as u64) + 1,
                point: Some(hit.point.to_vec()),
                distance: hit.reach,
            });
        }
        Ok(())
    }

    /// Compute the minimum distance between this body and a probe polyline, minus `radius` (clamped at 0).
    pub fn body_minimum_distance(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        points: &[[f64; 3]],
        radius: f64,
    ) -> Result<MinimumDistanceResult, String> {
        validate_probe_args(points, radius)?;
        let shape = self.native_shape(history, document)?;
        if !self.is_surface() && any_point_in_or_on_solid(shape, points) {
            return Ok(MinimumDistanceResult { distance: 0.0 });
        }
        let probe = make_probe_shape(points)?;
        let raw = extrema_raw_distance(&probe, shape)?;
        Ok(MinimumDistanceResult {
            distance: (raw - radius).max(0.0),
        })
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

fn require_non_negative(value: f64, label: &str) -> Result<(), String> {
    if !value.is_finite() || value < 0.0 {
        return Err(format!(
            "{label} {value}: expected finite non-negative length"
        ));
    }
    Ok(())
}

fn validate_ray_args(
    origin: [f64; 3],
    direction: [f64; 3],
    radius: f64,
) -> Result<[f64; 3], String> {
    require_finite_point(origin, "origin")?;
    require_finite_point(direction, "direction")?;
    let unit = normalize3(direction)
        .ok_or_else(|| format!("ray direction {direction:?}: expected nonzero vector"))?;
    require_non_negative(radius, "ray radius")?;
    Ok(unit)
}

fn ray_hit_info(
    kind: &str,
    key: &[u8],
    idx: usize,
    point: Vec<f64>,
    distance: f64,
) -> LocatedEntityInfo {
    LocatedEntityInfo {
        kind: kind.into(),
        key: hex_key(key),
        transient_key: (idx as u64) + 1,
        point: Some(point),
        distance,
    }
}

fn subentity_is_kind(key: &[u8], kind: u32) -> Result<bool, String> {
    Ok(ReferenceEnvelope::decode(key)
        .map_err(|c| c.to_string())?
        .kind
        == kind)
}

fn located_info(
    kind: &str,
    key: &[u8],
    transient_key: u64,
    pt: [f64; 3],
    distance: f64,
) -> LocatedEntityInfo {
    LocatedEntityInfo {
        kind: kind.into(),
        key: hex_key(key),
        transient_key,
        point: Some(pt.to_vec()),
        distance,
    }
}

fn locate_result_from(best: Option<LocatedEntityInfo>) -> LocateUsingPointResult {
    match best {
        Some(entity) => LocateUsingPointResult {
            found: true,
            entity,
        },
        None => LocateUsingPointResult {
            found: false,
            entity: LocatedEntityInfo::default(),
        },
    }
}
