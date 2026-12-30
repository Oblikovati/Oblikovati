// SPDX-License-Identifier: GPL-2.0-only
//! Associative re-projection of 2D sketch-to-sketch `SketchGeometryProjection` entities (#4430).

use super::{DocumentSketchId, DocumentSketches, SketchGeometryProjection, SketchProjectionSource};
use crate::sketch::{
    PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId, SketchError, SketchPlane,
};
use std::collections::BTreeMap;

// tol:geometric — minimum point/radius delta (cm) before rewriting a projected entity.
const REPROJECT_EPS_CM: f64 = 1.0e-9;

impl DocumentSketches {
    /// Re-project all associative `SketchProjectionSource::SketchEntity` records across all
    /// sketches whose source sketch geometry changed (e.g. after a parameter edit).
    ///
    /// Returns the number of destination projected entities whose coordinates or radius updated.
    ///
    /// # Examples
    /// ```
    /// use oblikovati_sketch::DocumentSketches;
    /// use std::collections::BTreeMap;
    /// let mut sketches = DocumentSketches::default();
    /// assert_eq!(sketches.refresh_sketch_entity_projections(&BTreeMap::new()), Ok(0));
    /// ```
    pub fn refresh_sketch_entity_projections(
        &mut self,
        planes: &BTreeMap<DocumentSketchId, SketchPlane>,
    ) -> Result<usize, SketchError> {
        let mut updated_total = 0usize;
        let ids: Vec<DocumentSketchId> = self.sketches.iter().map(|s| s.id()).collect();
        for dst_id in ids {
            updated_total += self.refresh_one_sketch_projections(dst_id, planes)?;
        }
        Ok(updated_total)
    }

    fn refresh_one_sketch_projections(
        &mut self,
        dst_id: DocumentSketchId,
        planes: &BTreeMap<DocumentSketchId, SketchPlane>,
    ) -> Result<usize, SketchError> {
        let dst_idx = self.index(dst_id)?;
        let projections = sketch_entity_projections(&self.sketches[dst_idx].geometry_projections);
        let Some(dst_plane) = (!projections.is_empty())
            .then(|| resolve_plane(self, dst_id, planes))
            .flatten()
        else {
            return Ok(0);
        };
        let updates = collect_updates(self, dst_id, dst_plane, &projections, planes)?;
        apply_updates_to_sketch(&mut self.sketches[dst_idx], updates)
    }
}

fn sketch_entity_projections(all: &[SketchGeometryProjection]) -> Vec<SketchGeometryProjection> {
    all.iter()
        .filter(|p| matches!(p.source, SketchProjectionSource::SketchEntity { .. }))
        .cloned()
        .collect()
}

pub(super) fn apply_updates_to_sketch(
    dst_sketch: &mut super::PlacedSketch,
    updates: Vec<ProjectionUpdate>,
) -> Result<usize, SketchError> {
    let mut changed = 0usize;
    for update in updates {
        if apply_projection_update(&mut dst_sketch.geometry, update)? {
            changed += 1;
        }
    }
    if changed > 0 {
        dst_sketch.evaluation = None;
    }
    Ok(changed)
}

pub(super) enum ProjectionUpdate {
    Points {
        points: Vec<(SketchEntityId, [f64; 2])>,
        ground: Option<SketchConstraintId>,
    },
    Circle {
        entity: SketchEntityId,
        center_id: SketchEntityId,
        center: [f64; 2],
        radius: f64,
        ground: Option<SketchConstraintId>,
    },
}

fn resolve_plane(
    sketches: &DocumentSketches,
    id: DocumentSketchId,
    planes: &BTreeMap<DocumentSketchId, SketchPlane>,
) -> Option<SketchPlane> {
    planes
        .get(&id)
        .copied()
        .or_else(|| sketches.get(id).ok()?.plane(None).ok())
}

fn collect_updates(
    sketches: &DocumentSketches,
    dst_id: DocumentSketchId,
    dst_plane: SketchPlane,
    projections: &[SketchGeometryProjection],
    planes: &BTreeMap<DocumentSketchId, SketchPlane>,
) -> Result<Vec<ProjectionUpdate>, SketchError> {
    let dst_geom = sketches.get(dst_id)?.geometry();
    let mut updates = Vec::new();
    for proj in projections {
        if let Some(update) =
            collect_one_update(sketches, (dst_id, dst_geom, dst_plane), proj, planes)?
        {
            updates.push(update);
        }
    }
    Ok(updates)
}

fn collect_one_update(
    sketches: &DocumentSketches,
    dst: (DocumentSketchId, &Sketch2D, SketchPlane),
    proj: &SketchGeometryProjection,
    planes: &BTreeMap<DocumentSketchId, SketchPlane>,
) -> Result<Option<ProjectionUpdate>, SketchError> {
    let SketchProjectionSource::SketchEntity { sketch, entity } = proj.source else {
        return Ok(None);
    };
    if sketch == dst.0 {
        return Ok(None);
    }
    let (Ok(src), Some(src_plane)) = (
        sketches.get(sketch),
        resolve_plane(sketches, sketch, planes),
    ) else {
        return Ok(None);
    };
    build_entity_update((src.geometry(), src_plane, entity), (dst.1, dst.2), proj)
}

fn map_point(
    src_plane: SketchPlane,
    dst_plane: SketchPlane,
    p2: [f64; 2],
) -> Result<[f64; 2], SketchError> {
    dst_plane.to_sketch(src_plane.to_model(p2)?)
}

fn build_entity_update(
    src: (&Sketch2D, SketchPlane, SketchEntityId),
    dst: (&Sketch2D, SketchPlane),
    proj: &SketchGeometryProjection,
) -> Result<Option<ProjectionUpdate>, SketchError> {
    if let Some(up) = build_line_update(src, dst, proj)? {
        return Ok(Some(up));
    }
    if let Some(up) = build_arc_update(src, dst, proj)? {
        return Ok(Some(up));
    }
    if let Some(up) = build_circle_update(src, dst, proj)? {
        return Ok(Some(up));
    }
    build_point_update(src, dst, proj)
}

fn build_line_update(
    (src, sp, eid): (&Sketch2D, SketchPlane, SketchEntityId),
    (dst, dp): (&Sketch2D, SketchPlane),
    proj: &SketchGeometryProjection,
) -> Result<Option<ProjectionUpdate>, SketchError> {
    let (Ok(sl), Ok(dl)) = (src.line(eid), dst.line(proj.entity)) else {
        return Ok(None);
    };
    let p0 = map_point(sp, dp, src.point(sl.endpoints[0])?.position)?;
    let p1 = map_point(sp, dp, src.point(sl.endpoints[1])?.position)?;
    Ok(Some(ProjectionUpdate::Points {
        points: vec![(dl.endpoints[0], p0), (dl.endpoints[1], p1)],
        ground: proj.ground_constraint,
    }))
}

fn build_arc_update(
    (src, sp, eid): (&Sketch2D, SketchPlane, SketchEntityId),
    (dst, dp): (&Sketch2D, SketchPlane),
    proj: &SketchGeometryProjection,
) -> Result<Option<ProjectionUpdate>, SketchError> {
    let (Ok(sa), Ok(da)) = (src.arc(eid), dst.arc(proj.entity)) else {
        return Ok(None);
    };
    let c = map_point(sp, dp, src.point(sa.center)?.position)?;
    let s = map_point(sp, dp, src.point(sa.start)?.position)?;
    let e = map_point(sp, dp, src.point(sa.end)?.position)?;
    Ok(Some(ProjectionUpdate::Points {
        points: vec![(da.center, c), (da.start, s), (da.end, e)],
        ground: proj.ground_constraint,
    }))
}

fn build_circle_update(
    (src, sp, eid): (&Sketch2D, SketchPlane, SketchEntityId),
    (dst, dp): (&Sketch2D, SketchPlane),
    proj: &SketchGeometryProjection,
) -> Result<Option<ProjectionUpdate>, SketchError> {
    let (Ok(sc), Ok(dc)) = (src.circle(eid), dst.circle(proj.entity)) else {
        return Ok(None);
    };
    let c = map_point(sp, dp, src.point(sc.center)?.position)?;
    Ok(Some(ProjectionUpdate::Circle {
        entity: proj.entity,
        center_id: dc.center,
        center: c,
        radius: sc.radius,
        ground: proj.ground_constraint,
    }))
}

fn build_point_update(
    (src, sp, eid): (&Sketch2D, SketchPlane, SketchEntityId),
    (dst, dp): (&Sketch2D, SketchPlane),
    proj: &SketchGeometryProjection,
) -> Result<Option<ProjectionUpdate>, SketchError> {
    let (Ok(spt), Ok(_)) = (src.point(eid), dst.point(proj.entity)) else {
        return Ok(None);
    };
    let p = map_point(sp, dp, spt.position)?;
    Ok(Some(ProjectionUpdate::Points {
        points: vec![(proj.entity, p)],
        ground: proj.ground_constraint,
    }))
}

fn apply_projection_update(
    dst: &mut Sketch2D,
    update: ProjectionUpdate,
) -> Result<bool, SketchError> {
    match update {
        ProjectionUpdate::Points { points, ground } => apply_points_update(dst, points, ground),
        ProjectionUpdate::Circle {
            entity,
            center_id,
            center,
            radius,
            ground,
        } => apply_circle_update(dst, (entity, center_id), (center, radius), ground),
    }
}

fn apply_points_update(
    dst: &mut Sketch2D,
    points: Vec<(SketchEntityId, [f64; 2])>,
    ground: Option<SketchConstraintId>,
) -> Result<bool, SketchError> {
    let mut changed = false;
    let mut grounded = Vec::with_capacity(points.len());
    for (pid, pos) in points {
        changed |= move_point_if_needed(dst, pid, pos)?;
        grounded.push(*dst.point(pid)?);
    }
    if changed {
        replace_ground(dst, ground, PlanarConstraint::Ground { points: grounded })?;
    }
    Ok(changed)
}

fn apply_circle_update(
    dst: &mut Sketch2D,
    (circle, center_id): (SketchEntityId, SketchEntityId),
    (center, radius): ([f64; 2], f64),
    ground: Option<SketchConstraintId>,
) -> Result<bool, SketchError> {
    let moved = move_point_if_needed(dst, center_id, center)?;
    let resized = resize_circle_if_needed(dst, circle, radius)?;
    if moved || resized {
        replace_ground(dst, ground, fix_circle(circle, center, radius))?;
    }
    Ok(moved || resized)
}

fn resize_circle_if_needed(
    dst: &mut Sketch2D,
    circle: SketchEntityId,
    radius: f64,
) -> Result<bool, SketchError> {
    if (dst.circle(circle)?.radius - radius).abs() <= REPROJECT_EPS_CM {
        return Ok(false);
    }
    dst.set_radius(circle, radius)?;
    Ok(true)
}

fn fix_circle(circle: SketchEntityId, center: [f64; 2], radius: f64) -> PlanarConstraint {
    PlanarConstraint::FixCircle {
        circle,
        center,
        radius,
    }
}

fn move_point_if_needed(
    dst: &mut Sketch2D,
    pid: SketchEntityId,
    pos: [f64; 2],
) -> Result<bool, SketchError> {
    let prev = dst.point(pid)?.position;
    if (prev[0] - pos[0]).hypot(prev[1] - pos[1]) <= REPROJECT_EPS_CM {
        return Ok(false);
    }
    dst.set_position(pid, pos)?;
    Ok(true)
}

fn replace_ground(
    dst: &mut Sketch2D,
    ground: Option<SketchConstraintId>,
    rel: PlanarConstraint,
) -> Result<(), SketchError> {
    if let Some(cid) = ground {
        let _ = dst.remove_geometric_constraint(cid);
        dst.add_constraint(cid, rel)?;
    }
    Ok(())
}
