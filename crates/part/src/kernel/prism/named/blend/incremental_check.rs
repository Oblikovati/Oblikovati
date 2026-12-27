// SPDX-License-Identifier: GPL-2.0-only
//! Incremental geometric validation and per-face analytic volume caching for Booleans (#4217).
use crate::kernel::ReleaseProbeProperties;
use martensite_tkbrep::{
    brep::{BRepBuilder, BRepTool},
    topexp,
    topods::{self, Compound, Shape},
    toptools::IndexedMapOfShape,
};
use martensite_tkg3d::top_abs::{Orientation, ShapeEnum};
use martensite_tkgeombase::gprop::GProps;
use martensite_tkmath::gp::{Direction3, Plane3, Point3};
use martensite_tktopalgo::{
    brep_builder_api::BRepBuilderAPICopy,
    brep_check::BRepCheckAnalyzer,
    brep_gprop::{BRepGProp, VolumeGKFlags},
};
use std::sync::Arc;

/// Cached per-face analytic volume contribution relative to the world XY plane (z = 0).
#[derive(Clone)]
pub(in crate::kernel::prism::named) struct FaceVolumeEntry {
    pub(crate) shape: Shape,
    pub(crate) orientation: Orientation,
    pub(crate) props: GProps,
}

/// Reusable per-face volume cache attached to a validated solid topology.
#[derive(Clone, Default)]
pub(in crate::kernel::prism::named) struct FaceVolumeCache {
    entries: Vec<FaceVolumeEntry>,
}

impl std::fmt::Debug for FaceVolumeCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FaceVolumeCache")
            .field("faces", &self.entries.len())
            .finish()
    }
}

/// Cached solid properties plus optional per-face volume integrals for incremental Booleans.
#[derive(Clone)]
pub(in crate::kernel::prism::named) struct CachedBooleanProperties {
    pub(crate) properties: ReleaseProbeProperties,
    pub(crate) face_volumes: Option<Arc<FaceVolumeCache>>,
}

impl FaceVolumeCache {
    /// Remap cached face keys through a `BRepBuilderAPICopy` so they match the copied target.
    pub(crate) fn remap_through_copy(&self, copier: &mut BRepBuilderAPICopy) -> Self {
        let mut entries = Vec::with_capacity(self.entries.len());
        for entry in &self.entries {
            if let Ok(copied) = copier.modified_shape(&entry.shape) {
                entries.push(FaceVolumeEntry {
                    shape: copied,
                    orientation: entry.orientation,
                    props: entry.props,
                });
            }
        }
        Self { entries }
    }
}

/// Pre-Boolean snapshot of target faces, edges, vertices, and their tolerances.
pub(crate) struct TargetTopologySnapshot {
    faces: IndexedMapOfShape,
    face_orientations: Vec<Orientation>,
    face_tolerances: Vec<f64>,
    edges: IndexedMapOfShape,
    edge_tolerances: Vec<f64>,
    vertices: IndexedMapOfShape,
    vertex_tolerances: Vec<f64>,
}

impl TargetTopologySnapshot {
    pub(crate) fn capture(target: &Shape, ctx: &str) -> Result<Self, String> {
        let (faces, face_orientations, face_tolerances) = capture_face_snapshot(target, ctx)?;
        let (edges, edge_tolerances) =
            capture_entity_tolerances(target, ShapeEnum::Edge, "edges", ctx, read_edge_tol)?;
        let (vertices, vertex_tolerances) =
            capture_entity_tolerances(target, ShapeEnum::Vertex, "vertices", ctx, read_vertex_tol)?;
        Ok(Self {
            faces,
            face_orientations,
            face_tolerances,
            edges,
            edge_tolerances,
            vertices,
            vertex_tolerances,
        })
    }

    /// Return `true` iff `entity` existed in the pre-Boolean target and did not widen its tolerance (#4234).
    pub(crate) fn is_unchanged_entity(
        &self,
        kind: ShapeEnum,
        entity: &Shape,
        tolerance: f64,
    ) -> bool {
        let (map, tolerances) = match kind {
            ShapeEnum::Vertex => (&self.vertices, &self.vertex_tolerances),
            ShapeEnum::Edge => (&self.edges, &self.edge_tolerances),
            ShapeEnum::Face => (&self.faces, &self.face_tolerances),
            _ => return false,
        };
        let idx = map.find_index(entity);
        if idx == 0 {
            return false;
        }
        let prev = tolerances[idx - 1];
        prev.is_finite() && tolerance.is_finite() && tolerance <= prev
    }
}

fn capture_face_snapshot(
    target: &Shape,
    context: &str,
) -> Result<(IndexedMapOfShape, Vec<Orientation>, Vec<f64>), String> {
    let mut faces = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(target, ShapeEnum::Face, &mut faces)
        .map_err(|cause| format!("{context}: map target faces: {cause}"))?;
    let mut orientations = Vec::with_capacity(faces.extent());
    let mut tolerances = Vec::with_capacity(faces.extent());
    for idx in 1..=faces.extent() {
        let face = faces.find_key(idx).map_err(|cause| cause.to_string())?;
        orientations.push(face.orientation());
        tolerances.push(read_face_tol(face));
    }
    Ok((faces, orientations, tolerances))
}

fn capture_entity_tolerances(
    target: &Shape,
    kind: ShapeEnum,
    label: &str,
    context: &str,
    read_tol: fn(&Shape) -> f64,
) -> Result<(IndexedMapOfShape, Vec<f64>), String> {
    let mut map = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(target, kind, &mut map)
        .map_err(|cause| format!("{context}: map target {label}: {cause}"))?;
    let mut tolerances = Vec::with_capacity(map.extent());
    for idx in 1..=map.extent() {
        let entity = map.find_key(idx).map_err(|cause| cause.to_string())?;
        tolerances.push(read_tol(entity));
    }
    Ok((map, tolerances))
}

fn read_face_tol(shape: &Shape) -> f64 {
    topods::face(shape)
        .and_then(|f| BRepTool::face_tolerance(&f))
        .unwrap_or(f64::NAN)
}

fn read_edge_tol(shape: &Shape) -> f64 {
    topods::edge(shape)
        .and_then(|e| BRepTool::edge_tolerance(&e))
        .unwrap_or(f64::NAN)
}

fn read_vertex_tol(shape: &Shape) -> f64 {
    topods::vertex(shape)
        .and_then(|v| BRepTool::vertex_tolerance(&v))
        .unwrap_or(f64::NAN)
}

/// Validate a Boolean result solid incrementally against a pre-Boolean target snapshot.
///
/// Runs full topological validation on `result` (solid/shell closedness and orientation,
/// all face/wire/edge/vertex topology) and full exact geometric validation (`geom_controls = true`,
/// `is_exact = true`) on every face in `result` that is new, modified, or incident to a
/// new/tolerance-modified edge or vertex.
pub(crate) fn validate_boolean_geometry(
    target: &TargetTopologySnapshot,
    result: &Shape,
    context: &str,
) -> Result<(), String> {
    let parallel = crate::kernel::checked_shape::kernel_parallel_enabled();
    let topo_valid = BRepCheckAnalyzer::new(result, false, parallel, false)
        .and_then(|checker| checker.is_valid())
        .map_err(|cause| format!("{context}: expected topological validity: {cause}"))?;
    if !topo_valid {
        return Err(format!(
            "{context}: expected a topologically valid B-rep solid"
        ));
    }
    let (changed, changed_count) = collect_changed_faces(result, target, context)?;
    if changed_count > 0 {
        check_compound_geometry(changed, parallel, context)?;
    }
    Ok(())
}

fn collect_changed_faces(
    result: &Shape,
    target: &TargetTopologySnapshot,
    context: &str,
) -> Result<(Compound, usize), String> {
    let faces = map_shapes_of_kind(result, ShapeEnum::Face, context)?;
    let (builder, mut changed, mut count) = (BRepBuilder::default(), Compound::default(), 0usize);
    builder.make_compound(&mut changed);
    for idx in 1..=faces.extent() {
        let face = faces
            .find_key(idx)
            .map_err(|c| format!("{context}: result face {idx}: {c}"))?;
        if !face_unchanged_from_target(face, target)? {
            add_changed_face(&builder, &mut changed, face, context)?;
            count += 1;
        }
    }
    Ok((changed, count))
}

fn add_changed_face(
    builder: &BRepBuilder,
    changed: &mut Compound,
    face: &Shape,
    context: &str,
) -> Result<(), String> {
    builder
        .add(changed, face)
        .map_err(|c| format!("{context}: add changed face: {c}"))
}

fn map_shapes_of_kind(
    shape: &Shape,
    kind: ShapeEnum,
    context: &str,
) -> Result<IndexedMapOfShape, String> {
    let mut map = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(shape, kind, &mut map)
        .map_err(|cause| format!("{context}: map result faces: {cause}"))?;
    Ok(map)
}

fn check_compound_geometry(changed: Compound, parallel: bool, context: &str) -> Result<(), String> {
    let compound_shape: Shape = changed.into();
    let geom_valid = BRepCheckAnalyzer::new(&compound_shape, true, parallel, true)
        .and_then(|checker| checker.is_valid())
        .map_err(|cause| format!("{context}: expected geometric validity: {cause}"))?;
    if !geom_valid {
        return Err(format!("{context}: expected a geometrically valid B-rep"));
    }
    Ok(())
}

fn face_unchanged_from_target(
    face: &Shape,
    target: &TargetTopologySnapshot,
) -> Result<bool, String> {
    let face_idx = target.faces.find_index(face);
    if face_idx == 0 || target.face_orientations.get(face_idx - 1) != Some(&face.orientation()) {
        return Ok(false);
    }
    let edges = (&target.edges, target.edge_tolerances.as_slice());
    let verts = (&target.vertices, target.vertex_tolerances.as_slice());
    Ok(
        entities_unchanged(face, ShapeEnum::Edge, edges, read_edge_tol)?
            && entities_unchanged(face, ShapeEnum::Vertex, verts, read_vertex_tol)?,
    )
}

fn entities_unchanged(
    face: &Shape,
    kind: ShapeEnum,
    (target_map, target_tols): (&IndexedMapOfShape, &[f64]),
    read_tol: fn(&Shape) -> f64,
) -> Result<bool, String> {
    let mut entities = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(face, kind, &mut entities).map_err(|c| c.to_string())?;
    for idx in 1..=entities.extent() {
        let entity = entities.find_key(idx).map_err(|c| c.to_string())?;
        if !entity_tol_unchanged(entity, target_map, target_tols, read_tol) {
            return Ok(false);
        }
    }
    Ok(true)
}

fn entity_tol_unchanged(
    entity: &Shape,
    target_map: &IndexedMapOfShape,
    target_tols: &[f64],
    read_tol: fn(&Shape) -> f64,
) -> bool {
    let Some(&prev) = target_map
        .find_index(entity)
        .checked_sub(1)
        .and_then(|i| target_tols.get(i))
    else {
        return false;
    };
    let curr = read_tol(entity);
    prev.is_finite() && curr.is_finite() && (curr - prev).abs() == 0.0
}

struct IncrementalVolumeContext<'a> {
    result: &'a Shape,
    result_faces: &'a IndexedMapOfShape,
    cached_map: &'a IndexedMapOfShape,
    cached_entries: &'a [FaceVolumeEntry],
    xy_plane: Plane3,
    flags: VolumeGKFlags,
    context: &'a str,
}

/// Compute exact analytic volume & centroid incrementally by reusing cached per-face
/// world-XY-plane Gauss-Kronrod integrals for faces unchanged from `target`.
pub(crate) fn incremental_analytic_properties(
    result: &Shape,
    remapped_cache: Option<&FaceVolumeCache>,
    context: &str,
) -> Result<(ReleaseProbeProperties, Arc<FaceVolumeCache>), String> {
    let (cached_map, cached_entries) = build_cached_face_map(remapped_cache);
    let mut result_faces = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(result, ShapeEnum::Face, &mut result_faces)
        .map_err(|cause| format!("{context}: map result faces: {cause}"))?;
    let ctx = IncrementalVolumeContext {
        result,
        result_faces: &result_faces,
        cached_map: &cached_map,
        cached_entries,
        xy_plane: world_xy_plane()?,
        flags: volume_gk_flags(),
        context,
    };
    accumulate_incremental_faces(&ctx)
}

fn volume_gk_flags() -> VolumeGKFlags {
    VolumeGKFlags {
        cg_flag: true,
        i_flag: false,
        ..VolumeGKFlags::default()
    }
}

fn build_cached_face_map(
    remapped_cache: Option<&FaceVolumeCache>,
) -> (IndexedMapOfShape, &[FaceVolumeEntry]) {
    let mut cached_map = IndexedMapOfShape::default();
    let Some(cache) = remapped_cache else {
        return (cached_map, &[]);
    };
    for entry in &cache.entries {
        cached_map.add(entry.shape.clone());
    }
    (cached_map, &cache.entries)
}

fn world_xy_plane() -> Result<Plane3, String> {
    let dir = Direction3::new(0.0, 0.0, 1.0).map_err(|cause| cause.to_string())?;
    Plane3::new(Point3::new(0.0, 0.0, 0.0), dir).map_err(|cause| cause.to_string())
}

fn accumulate_incremental_faces(
    ctx: &IncrementalVolumeContext<'_>,
) -> Result<(ReleaseProbeProperties, Arc<FaceVolumeCache>), String> {
    let mut total = GProps::with_location(Point3::new(0.0, 0.0, 0.0));
    let mut entries = Vec::with_capacity(ctx.result_faces.extent());
    for index in 1..=ctx.result_faces.extent() {
        let face = ctx
            .result_faces
            .find_key(index)
            .map_err(|c| format!("{}: result face {index}: {c}", ctx.context))?;
        let Some(props) = resolve_face_volume_props(face, ctx) else {
            return fallback_full_properties(ctx.result, ctx.context);
        };
        record_face_volume(&mut total, &mut entries, face, props, ctx.context)?;
    }
    let props = crate::kernel::analytic_body::geometry_integrals(&total, ctx.context)?;
    Ok((props, Arc::new(FaceVolumeCache { entries })))
}

fn record_face_volume(
    total: &mut GProps,
    next_entries: &mut Vec<FaceVolumeEntry>,
    face: &Shape,
    props: GProps,
    context: &str,
) -> Result<(), String> {
    total
        .add(&props, 1.0)
        .map_err(|cause| format!("{context}: accumulate face volume: {cause}"))?;
    next_entries.push(FaceVolumeEntry {
        shape: face.clone(),
        orientation: face.orientation(),
        props,
    });
    Ok(())
}

fn fallback_full_properties(
    result: &Shape,
    context: &str,
) -> Result<(ReleaseProbeProperties, Arc<FaceVolumeCache>), String> {
    let full = crate::kernel::checked_shape::analytic_properties(result, context)
        .map_err(|cause| cause.to_string())?;
    Ok((full, Arc::new(FaceVolumeCache::default())))
}

fn resolve_face_volume_props(face: &Shape, ctx: &IncrementalVolumeContext<'_>) -> Option<GProps> {
    let cached_idx = ctx.cached_map.find_index(face);
    if cached_idx > 0
        && let Some(entry) = ctx.cached_entries.get(cached_idx - 1)
        && entry.orientation == face.orientation()
    {
        return Some(entry.props);
    }
    let mut fp = GProps::new();
    let status = BRepGProp::volume_properties_gk_plane(
        face,
        &mut fp,
        ctx.xy_plane,
        crate::tolerances::COARSE_SOLVER_TOL,
        false,
        ctx.flags,
    );
    matches!(status, Ok(err) if err >= 0.0).then_some(fp)
}

#[cfg(test)]
#[path = "incremental_check_tests.rs"]
mod tests;
