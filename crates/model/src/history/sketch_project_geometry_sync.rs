// SPDX-License-Identifier: GPL-2.0-only
//! Associative synchronization of projected 2D sketch geometry when a source sketch changes.
use super::DocumentSnapshot;
use crate::{
    document_sketch::{DocumentSketchId, SketchGeometryProjection, SketchProjectionSource},
    sketch::{PlanarConstraint, Sketch2D, SketchPlane, SketchPoint2D},
};

impl DocumentSnapshot {
    /// Update all projected entities in other sketches that depend on `source_sketch`.
    pub fn sync_dependent_geometry_projections(
        &mut self,
        source_sketch: DocumentSketchId,
    ) -> Result<bool, String> {
        let Ok(src_placed) = self.sketches.get(source_sketch) else {
            return Ok(false);
        };
        let Ok(src_plane) = self.resolve_sketch_plane(source_sketch) else {
            return Ok(false);
        };
        let src_geo = src_placed.geometry().clone();
        let dependent_ids: Vec<DocumentSketchId> = self
            .sketches
            .sketches()
            .iter()
            .filter(|sk| {
                sk.id() != source_sketch
                    && sk.geometry_projections().iter().any(|proj| {
                        matches!(
                            proj.source,
                            SketchProjectionSource::SketchEntity { sketch, .. }
                                if sketch == source_sketch
                        )
                    })
            })
            .map(|sk| sk.id())
            .collect();
        let mut any_changed = false;
        for dst_id in dependent_ids {
            let Ok(dst_plane) = self.resolve_sketch_plane(dst_id) else {
                continue;
            };
            let dst_placed = self.sketches.get(dst_id).map_err(|e| e.to_string())?;
            let projections = dst_placed.geometry_projections().to_vec();
            let mut dst_geo = dst_placed.geometry().clone();
            let mut changed = false;
            for proj in &projections {
                let SketchProjectionSource::SketchEntity { sketch, entity } = proj.source else {
                    continue;
                };
                if sketch != source_sketch {
                    continue;
                }
                if sync_one_projection(&src_geo, src_plane, entity, &mut dst_geo, dst_plane, proj)?
                {
                    changed = true;
                }
            }
            if changed {
                self.sketches
                    .replace_geometry(dst_id, dst_geo)
                    .map_err(|e| e.to_string())?;
                any_changed = true;
            }
        }
        Ok(any_changed)
    }
}

fn sync_one_projection(
    src: &Sketch2D,
    src_plane: SketchPlane,
    src_entity: crate::sketch::SketchEntityId,
    dst: &mut Sketch2D,
    dst_plane: SketchPlane,
    proj: &SketchGeometryProjection,
) -> Result<bool, String> {
    let Some(cid) = proj.ground_constraint else {
        return Ok(false);
    };
    let map_pt = |pt: [f64; 2]| -> Result<[f64; 2], String> {
        let model = src_plane.to_model(pt).map_err(|e| e.to_string())?;
        dst_plane.to_sketch(model).map_err(|e| e.to_string())
    };
    if let Ok(src_line) = src.line(src_entity)
        && proj.points.len() == 2
    {
        let a = map_pt(
            src.point(src_line.endpoints[0])
                .map_err(|e| e.to_string())?
                .position,
        )?;
        let b = map_pt(
            src.point(src_line.endpoints[1])
                .map_err(|e| e.to_string())?
                .position,
        )?;
        let updated = [
            SketchPoint2D {
                id: proj.points[0],
                position: a,
            },
            SketchPoint2D {
                id: proj.points[1],
                position: b,
            },
        ];
        return update_grounded_points(dst, cid, &updated);
    }
    if let Ok(src_circle) = src.circle(src_entity)
        && proj.points.len() == 1
    {
        let center = map_pt(
            src.point(src_circle.center)
                .map_err(|e| e.to_string())?
                .position,
        )?;
        let radius = src_circle.radius;
        return update_grounded_circle(dst, cid, proj.entity, proj.points[0], center, radius);
    }
    if let Ok(src_arc) = src.arc(src_entity)
        && proj.points.len() == 3
    {
        let c = map_pt(
            src.point(src_arc.center)
                .map_err(|e| e.to_string())?
                .position,
        )?;
        let a = map_pt(
            src.point(src_arc.start)
                .map_err(|e| e.to_string())?
                .position,
        )?;
        let b = map_pt(src.point(src_arc.end).map_err(|e| e.to_string())?.position)?;
        let updated = [
            SketchPoint2D {
                id: proj.points[0],
                position: c,
            },
            SketchPoint2D {
                id: proj.points[1],
                position: a,
            },
            SketchPoint2D {
                id: proj.points[2],
                position: b,
            },
        ];
        return update_grounded_points(dst, cid, &updated);
    }
    if let Ok(src_pt) = src.point(src_entity)
        && proj.points.len() == 1
    {
        let pos = map_pt(src_pt.position)?;
        let updated = [SketchPoint2D {
            id: proj.points[0],
            position: pos,
        }];
        return update_grounded_points(dst, cid, &updated);
    }
    Ok(false)
}

pub(in crate::history) fn update_grounded_circle(
    dst: &mut Sketch2D,
    cid: crate::sketch::SketchConstraintId,
    circle: crate::sketch::SketchEntityId,
    center_id: crate::sketch::SketchEntityId,
    center: [f64; 2],
    radius: f64,
) -> Result<bool, String> {
    dst.set_position(center_id, center)
        .map_err(|e| e.to_string())?;
    dst.set_radius(circle, radius).map_err(|e| e.to_string())?;
    let _ = dst.remove_geometric_constraint(cid);
    dst.add_constraint(
        cid,
        PlanarConstraint::FixCircle {
            circle,
            center,
            radius,
        },
    )
    .map_err(|e| e.to_string())?;
    Ok(true)
}

pub(in crate::history) fn update_grounded_points(
    dst: &mut Sketch2D,
    cid: crate::sketch::SketchConstraintId,
    points: &[SketchPoint2D],
) -> Result<bool, String> {
    for pt in points {
        dst.set_position(pt.id, pt.position)
            .map_err(|e| e.to_string())?;
    }
    let _ = dst.remove_geometric_constraint(cid);
    dst.add_constraint(
        cid,
        PlanarConstraint::Ground {
            points: points.to_vec(),
        },
    )
    .map_err(|e| e.to_string())?;
    Ok(true)
}
