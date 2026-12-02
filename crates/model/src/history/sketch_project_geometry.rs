// SPDX-License-Identifier: GPL-2.0-only
//! Atomic history edits for 2D Sketch Project Geometry, Break Link, and Replace Reference.
#[path = "sketch_project_geometry_create.rs"]
mod create;
#[path = "sketch_cut_edges.rs"]
mod cut_edges;
#[path = "sketch_flat_pattern.rs"]
mod flat_pattern;
use super::{DocumentSnapshot, RecipeReservations};
use crate::{
    document_sketch::{DocumentSketchId, SketchGeometryProjection, SketchProjectionSource},
    feature::{FeatureId, work_axis::WorkAxisReference},
    sketch::{Sketch2D, SketchEntityId, SketchPlane},
};
use create::{create_projected_line, create_projected_point, project_source_entity};

const ORIGIN_AXIS_HALF_EXTENT_CM: f64 = 5.0;

impl DocumentSnapshot {
    /// Project one entity from another 2D sketch into `target_sketch` with associative tracking.
    pub fn project_sketch_entity_into_sketch(
        &mut self,
        source_sketch: DocumentSketchId,
        source_entity: SketchEntityId,
        target_sketch: DocumentSketchId,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<Option<SketchEntityId>, String> {
        if source_sketch == target_sketch {
            return Ok(None);
        }
        let source = SketchProjectionSource::SketchEntity {
            sketch: source_sketch,
            entity: source_entity,
        };
        let target_placed = self
            .sketches
            .get(target_sketch)
            .map_err(|cause| cause.to_string())?;
        if target_placed
            .geometry_projections()
            .iter()
            .any(|proj| proj.source == source)
        {
            return Ok(None);
        }
        let src_plane = self
            .resolve_sketch_plane(source_sketch)
            .map_err(|cause| cause.to_string())?;
        let dst_plane = self
            .resolve_sketch_plane(target_sketch)
            .map_err(|cause| cause.to_string())?;
        let src = self
            .sketches
            .get(source_sketch)
            .map_err(|cause| cause.to_string())?
            .geometry()
            .clone();
        let mut dst = target_placed.geometry().clone();
        let mut projections = target_placed.geometry_projections().to_vec();
        let map_pt = |pt: [f64; 2]| -> Result<[f64; 2], String> {
            let model = src_plane.to_model(pt).map_err(|cause| cause.to_string())?;
            dst_plane
                .to_sketch(model)
                .map_err(|cause| cause.to_string())
        };
        let created = project_source_entity(
            &src,
            source_entity,
            &mut dst,
            target_sketch,
            &map_pt,
            source,
            ids,
        )?;
        let Some(projection) = created else {
            return Ok(None);
        };
        let created_id = projection.entity;
        projections.push(projection);
        self.commit_sketch_projections(target_sketch, dst, projections)?;
        Ok(Some(created_id))
    }

    fn commit_sketch_projections(
        &mut self,
        sketch: DocumentSketchId,
        geometry: Sketch2D,
        projections: Vec<SketchGeometryProjection>,
    ) -> Result<(), String> {
        self.sketches
            .replace_geometry(sketch, geometry)
            .map_err(|cause| cause.to_string())?;
        self.sketches
            .set_geometry_projections(sketch, projections)
            .map_err(|cause| cause.to_string())
    }

    fn project_new_source(
        &mut self,
        target_sketch: DocumentSketchId,
        source: SketchProjectionSource,
        build: impl FnOnce(
            &mut Sketch2D,
            SketchProjectionSource,
        ) -> Result<SketchGeometryProjection, String>,
    ) -> Result<Option<SketchEntityId>, String> {
        let placed = self
            .sketches
            .get(target_sketch)
            .map_err(|cause| cause.to_string())?;
        if placed
            .geometry_projections()
            .iter()
            .any(|proj| proj.source == source)
        {
            return Ok(None);
        }
        let mut dst = placed.geometry().clone();
        let mut projections = placed.geometry_projections().to_vec();
        let projection = build(&mut dst, source)?;
        let created_id = projection.entity;
        projections.push(projection);
        self.commit_sketch_projections(target_sketch, dst, projections)?;
        Ok(Some(created_id))
    }

    /// Project a canonical Origin work axis into `target_sketch`.
    pub fn project_origin_axis_into_sketch(
        &mut self,
        axis: WorkAxisReference,
        target_sketch: DocumentSketchId,
        target_plane: SketchPlane,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<Option<SketchEntityId>, String> {
        let dir = match axis {
            WorkAxisReference::OriginX => [1.0, 0.0, 0.0],
            WorkAxisReference::OriginY => [0.0, 1.0, 0.0],
            WorkAxisReference::OriginZ => [0.0, 0.0, 1.0],
            WorkAxisReference::Feature(_) => return Ok(None),
        };
        let source = SketchProjectionSource::OriginAxis(axis);
        self.project_new_source(target_sketch, source, |dst, source| {
            let p0 = target_plane
                .to_sketch(dir.map(|v| -v * ORIGIN_AXIS_HALF_EXTENT_CM))
                .map_err(|cause| cause.to_string())?;
            let p1 = target_plane
                .to_sketch(dir.map(|v| v * ORIGIN_AXIS_HALF_EXTENT_CM))
                .map_err(|cause| cause.to_string())?;
            if (p1[0] - p0[0]).hypot(p1[1] - p0[1]) < 1e-6 {
                let center = target_plane
                    .to_sketch([0.0, 0.0, 0.0])
                    .map_err(|cause| cause.to_string())?;
                create_projected_point(dst, target_sketch, center, source, ids)
            } else {
                create_projected_line(dst, target_sketch, p0, p1, source, ids)
            }
        })
    }

    /// Project the canonical Origin center point into `target_sketch`.
    pub fn project_origin_center_point_into_sketch(
        &mut self,
        target_sketch: DocumentSketchId,
        target_plane: SketchPlane,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<Option<SketchEntityId>, String> {
        self.project_new_source(
            target_sketch,
            SketchProjectionSource::OriginCenterPoint,
            |dst, source| {
                let center = target_plane
                    .to_sketch([0.0, 0.0, 0.0])
                    .map_err(|cause| cause.to_string())?;
                create_projected_point(dst, target_sketch, center, source, ids)
            },
        )
    }

    /// Project a named solid edge into `target_sketch`.
    pub fn project_solid_edge_into_sketch(
        &mut self,
        feature: FeatureId,
        key: Vec<u8>,
        segments: &[[[f64; 3]; 2]],
        target_sketch: DocumentSketchId,
        target_plane: SketchPlane,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<Option<SketchEntityId>, String> {
        let (Some(first), Some(last)) = (segments.first(), segments.last()) else {
            return Ok(None);
        };
        let source = SketchProjectionSource::SolidEdge { feature, key };
        self.project_new_source(target_sketch, source, |dst, source| {
            let p0 = target_plane
                .to_sketch(first[0])
                .map_err(|cause| cause.to_string())?;
            let p1 = target_plane
                .to_sketch(last[1])
                .map_err(|cause| cause.to_string())?;
            if (p1[0] - p0[0]).hypot(p1[1] - p0[1]) < 1e-6 {
                create_projected_point(dst, target_sketch, p0, source, ids)
            } else {
                create_projected_line(dst, target_sketch, p0, p1, source, ids)
            }
        })
    }

    /// Project a named solid vertex into `target_sketch`.
    pub fn project_solid_vertex_into_sketch(
        &mut self,
        feature: FeatureId,
        key: Vec<u8>,
        point_3d: [f64; 3],
        target_sketch: DocumentSketchId,
        target_plane: SketchPlane,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<Option<SketchEntityId>, String> {
        let source = SketchProjectionSource::SolidVertex { feature, key };
        self.project_new_source(target_sketch, source, |dst, source| {
            let pt = target_plane
                .to_sketch(point_3d)
                .map_err(|cause| cause.to_string())?;
            create_projected_point(dst, target_sketch, pt, source, ids)
        })
    }

    fn edit_sketch_projection(
        &mut self,
        sketch: DocumentSketchId,
        entity: SketchEntityId,
        mutate: impl FnOnce(&mut Sketch2D, &mut Vec<SketchGeometryProjection>, usize) -> bool,
    ) -> Result<bool, String> {
        let placed = self
            .sketches
            .get(sketch)
            .map_err(|cause| cause.to_string())?;
        let Some(index) = placed
            .geometry_projections()
            .iter()
            .position(|proj| proj.entity == entity || proj.points.contains(&entity))
        else {
            return Ok(false);
        };
        let mut projections = placed.geometry_projections().to_vec();
        let mut geometry = placed.geometry().clone();
        if !mutate(&mut geometry, &mut projections, index) {
            return Ok(false);
        }
        self.commit_sketch_projections(sketch, geometry, projections)?;
        Ok(true)
    }

    /// Break the associative projection link for `entity`, releasing its grounded lock.
    pub fn break_sketch_projection_link(
        &mut self,
        sketch: DocumentSketchId,
        entity: SketchEntityId,
    ) -> Result<bool, String> {
        self.edit_sketch_projection(sketch, entity, |geometry, projections, index| {
            let removed = projections.remove(index);
            if let Some(cid) = removed.ground_constraint {
                let _ = geometry.remove_geometric_constraint(cid);
            }
            true
        })
    }

    /// Replace an Origin work-axis projection reference with an alternate Origin work axis.
    pub fn replace_sketch_projection_axis(
        &mut self,
        sketch: DocumentSketchId,
        entity: SketchEntityId,
        new_axis: WorkAxisReference,
    ) -> Result<bool, String> {
        self.edit_sketch_projection(sketch, entity, |geometry, projections, index| {
            let SketchProjectionSource::OriginAxis(current_axis) = projections[index].source else {
                return false;
            };
            if current_axis == new_axis {
                return false;
            }
            if let Some(cid) = projections[index].ground_constraint.take() {
                let _ = geometry.remove_geometric_constraint(cid);
            }
            projections[index].source = SketchProjectionSource::OriginAxis(new_axis);
            true
        })
    }
}
