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
    edges: IndexedMapOfShape,
    edge_tolerances: Vec<f64>,
    vertices: IndexedMapOfShape,
    vertex_tolerances: Vec<f64>,
}

impl TargetTopologySnapshot {
    pub(crate) fn capture(target: &Shape, context: &str) -> Result<Self, String> {
        let mut faces = IndexedMapOfShape::default();
        topexp::map_shapes_of_type(target, ShapeEnum::Face, &mut faces)
            .map_err(|cause| format!("{context}: map target faces: {cause}"))?;
        let mut face_orientations = Vec::with_capacity(faces.extent());
        for idx in 1..=faces.extent() {
            let face = faces.find_key(idx).map_err(|cause| cause.to_string())?;
            face_orientations.push(face.orientation());
        }

        let mut edges = IndexedMapOfShape::default();
        topexp::map_shapes_of_type(target, ShapeEnum::Edge, &mut edges)
            .map_err(|cause| format!("{context}: map target edges: {cause}"))?;
        let mut edge_tolerances = Vec::with_capacity(edges.extent());
        for idx in 1..=edges.extent() {
            let edge = edges.find_key(idx).map_err(|cause| cause.to_string())?;
            let tol = topods::edge(edge)
                .and_then(|e| BRepTool::edge_tolerance(&e))
                .unwrap_or(f64::NAN);
            edge_tolerances.push(tol);
        }

        let mut vertices = IndexedMapOfShape::default();
        topexp::map_shapes_of_type(target, ShapeEnum::Vertex, &mut vertices)
            .map_err(|cause| format!("{context}: map target vertices: {cause}"))?;
        let mut vertex_tolerances = Vec::with_capacity(vertices.extent());
        for idx in 1..=vertices.extent() {
            let vertex = vertices.find_key(idx).map_err(|cause| cause.to_string())?;
            let tol = topods::vertex(vertex)
                .and_then(|v| BRepTool::vertex_tolerance(&v))
                .unwrap_or(f64::NAN);
            vertex_tolerances.push(tol);
        }

        Ok(Self {
            faces,
            face_orientations,
            edges,
            edge_tolerances,
            vertices,
            vertex_tolerances,
        })
    }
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
    let topo_valid = BRepCheckAnalyzer::new(result, false, false, false)
        .and_then(|checker| checker.is_valid())
        .map_err(|cause| format!("{context}: expected topological validity: {cause}"))?;
    if !topo_valid {
        return Err(format!(
            "{context}: expected a topologically valid B-rep solid"
        ));
    }

    let mut result_faces = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(result, ShapeEnum::Face, &mut result_faces)
        .map_err(|cause| format!("{context}: map result faces: {cause}"))?;

    let builder = BRepBuilder::default();
    let mut changed = Compound::default();
    builder.make_compound(&mut changed);
    let mut changed_count = 0usize;

    for index in 1..=result_faces.extent() {
        let face = result_faces
            .find_key(index)
            .map_err(|cause| format!("{context}: result face {index}: {cause}"))?;
        if !face_unchanged_from_target(face, target)? {
            builder
                .add(&mut changed, face)
                .map_err(|cause| format!("{context}: add changed face: {cause}"))?;
            changed_count += 1;
        }
    }

    if changed_count > 0 {
        let compound_shape: Shape = changed.into();
        let geom_valid = BRepCheckAnalyzer::new(&compound_shape, true, false, true)
            .and_then(|checker| checker.is_valid())
            .map_err(|cause| format!("{context}: expected geometric validity: {cause}"))?;
        if !geom_valid {
            return Err(format!("{context}: expected a geometrically valid B-rep"));
        }
    }
    Ok(())
}

fn face_unchanged_from_target(
    face: &Shape,
    target: &TargetTopologySnapshot,
) -> Result<bool, String> {
    let face_idx = target.faces.find_index(face);
    if face_idx == 0 {
        return Ok(false);
    }
    if target.face_orientations.get(face_idx - 1) != Some(&face.orientation()) {
        return Ok(false);
    }
    let mut edges = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(face, ShapeEnum::Edge, &mut edges)
        .map_err(|cause| cause.to_string())?;
    for idx in 1..=edges.extent() {
        let edge = edges.find_key(idx).map_err(|cause| cause.to_string())?;
        let target_idx = target.edges.find_index(edge);
        if target_idx == 0 {
            return Ok(false);
        }
        let Some(&prev_tol) = target.edge_tolerances.get(target_idx - 1) else {
            return Ok(false);
        };
        let Ok(e1) = topods::edge(edge) else {
            return Ok(false);
        };
        let Ok(curr_tol) = BRepTool::edge_tolerance(&e1) else {
            return Ok(false);
        };
        if !prev_tol.is_finite() || (curr_tol - prev_tol).abs() > 0.0 {
            return Ok(false);
        }
    }
    let mut vertices = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(face, ShapeEnum::Vertex, &mut vertices)
        .map_err(|cause| cause.to_string())?;
    for idx in 1..=vertices.extent() {
        let vertex = vertices.find_key(idx).map_err(|cause| cause.to_string())?;
        let target_idx = target.vertices.find_index(vertex);
        if target_idx == 0 {
            return Ok(false);
        }
        let Some(&prev_tol) = target.vertex_tolerances.get(target_idx - 1) else {
            return Ok(false);
        };
        let Ok(v1) = topods::vertex(vertex) else {
            return Ok(false);
        };
        let Ok(curr_tol) = BRepTool::vertex_tolerance(&v1) else {
            return Ok(false);
        };
        if !prev_tol.is_finite() || (curr_tol - prev_tol).abs() > 0.0 {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Compute exact analytic volume & centroid incrementally by reusing cached per-face
/// world-XY-plane Gauss-Kronrod integrals for faces unchanged from `target`.
pub(crate) fn incremental_analytic_properties(
    result: &Shape,
    remapped_cache: Option<&FaceVolumeCache>,
    context: &str,
) -> Result<(ReleaseProbeProperties, Arc<FaceVolumeCache>), String> {
    let mut cached_map = IndexedMapOfShape::default();
    let cached_entries: &[FaceVolumeEntry] = match remapped_cache {
        Some(cache) => {
            for entry in &cache.entries {
                cached_map.add(entry.shape.clone());
            }
            &cache.entries
        }
        None => &[],
    };

    let mut result_faces = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(result, ShapeEnum::Face, &mut result_faces)
        .map_err(|cause| format!("{context}: map result faces: {cause}"))?;

    let xy_plane = Plane3::new(
        Point3::new(0.0, 0.0, 0.0),
        Direction3::new(0.0, 0.0, 1.0).map_err(|cause| cause.to_string())?,
    )
    .map_err(|cause| cause.to_string())?;
    let flags = VolumeGKFlags {
        cg_flag: true,
        i_flag: false,
        ..VolumeGKFlags::default()
    };

    let mut total = GProps::with_location(Point3::new(0.0, 0.0, 0.0));
    let mut next_entries = Vec::with_capacity(result_faces.extent());

    for index in 1..=result_faces.extent() {
        let face = result_faces
            .find_key(index)
            .map_err(|cause| format!("{context}: result face {index}: {cause}"))?;
        let orient = face.orientation();
        let cached_idx = cached_map.find_index(face);
        let face_props = if cached_idx > 0
            && cached_entries
                .get(cached_idx - 1)
                .is_some_and(|entry| entry.orientation == orient)
        {
            cached_entries[cached_idx - 1].props
        } else {
            let mut fp = GProps::new();
            let status = BRepGProp::volume_properties_gk_plane(
                face, &mut fp, xy_plane, 1.0e-5, false, flags,
            );
            match status {
                Ok(err) if err >= 0.0 => fp,
                _ => {
                    let full = crate::kernel::checked_shape::analytic_properties(result, context)
                        .map_err(|cause| cause.to_string())?;
                    return Ok((full, Arc::new(FaceVolumeCache::default())));
                }
            }
        };
        total
            .add(&face_props, 1.0)
            .map_err(|cause| format!("{context}: accumulate face volume: {cause}"))?;
        next_entries.push(FaceVolumeEntry {
            shape: face.clone(),
            orientation: orient,
            props: face_props,
        });
    }

    let properties = crate::kernel::analytic_body::geometry_integrals(&total, context)?;
    Ok((
        properties,
        Arc::new(FaceVolumeCache {
            entries: next_entries,
        }),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use martensite_tkbo::brep_algo_api::BRepAlgoAPICut;
    use martensite_tkprim::brep_prim_api::{BRepPrimAPIMakeBox, BRepPrimAPIMakeCylinder};
    use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;

    #[test]
    fn incremental_per_face_volume_matches_full_analytic_properties() {
        let box_shape = BRepPrimAPIMakeBox::from_points(
            Point3::new(-2.0, -3.0, -1.0),
            Point3::new(4.0, 5.0, 7.0),
        )
        .expect("box")
        .shape()
        .expect("box shape")
        .clone();
        let full_box =
            crate::kernel::checked_shape::analytic_properties(&box_shape, "full box").expect("full");
        let (inc_box, cache) =
            incremental_analytic_properties(&box_shape, None, "inc box").expect("inc");
        assert!((inc_box.volume - full_box.volume).abs() < 1e-6);
        for i in 0..3 {
            assert!((inc_box.centroid[i] - full_box.centroid[i]).abs() < 1e-6);
        }

        let cyl = BRepPrimAPIMakeCylinder::new(1.0, 10.0)
            .shape()
            .expect("cyl shape")
            .clone();
        let mut copier = crate::kernel::checked_shape::copy_shape(&box_shape, "copy").expect("copy");
        let remapped = cache.remap_through_copy(&mut copier);
        let copied_box = copier.shape().expect("copied").clone();
        let target_snapshot = TargetTopologySnapshot::capture(&copied_box, "copied").expect("snap");
        let cut = BRepAlgoAPICut::from_shapes(&copied_box, &cyl).expect("cut");
        let cut_shape = cut.shape().to_shape();

        let full_cut =
            crate::kernel::checked_shape::analytic_properties(&cut_shape, "full cut").expect("full cut");
        let (inc_cut, _) = incremental_analytic_properties(&cut_shape, Some(&remapped), "inc cut")
            .expect("inc cut");
        assert!(
            (inc_cut.volume - full_cut.volume).abs() < 1e-4,
            "volume mismatch: inc={} full={}",
            inc_cut.volume,
            full_cut.volume
        );
        for i in 0..3 {
            assert!(
                (inc_cut.centroid[i] - full_cut.centroid[i]).abs() < 1e-4,
                "centroid[{i}] mismatch: inc={} full={}",
                inc_cut.centroid[i],
                full_cut.centroid[i]
            );
        }
        validate_boolean_geometry(&target_snapshot, &cut_shape, "cut geom").expect("valid cut");
    }
}
