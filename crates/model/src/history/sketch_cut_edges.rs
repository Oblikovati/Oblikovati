// SPDX-License-Identifier: GPL-2.0-only
//! Atomic history edits and associative synchronization for 2D Sketch Project Cut Edges.
use super::{
    DocumentSnapshot, RecipeReservations,
    create::{create_projected_arc, create_projected_circle, create_projected_line},
};
use crate::{
    document_sketch::{
        CutEdgeCurve2D, DocumentSketchId, SketchGeometryProjection, SketchProjectionSource,
    },
    feature::FeatureId,
    sketch::{Sketch2D, SketchEntityId, SketchPlane, SketchPoint2D},
};

const MATCH_TOL: f64 = 1e-4;

impl DocumentSnapshot {
    /// Project cut-edge curves from solid-plane intersections into `target_sketch`.
    pub fn project_cut_edges_into_sketch(
        &mut self,
        target_sketch: DocumentSketchId,
        curves: &[(FeatureId, CutEdgeCurve2D)],
        ids: &mut RecipeReservations<'_>,
    ) -> Result<Vec<SketchEntityId>, String> {
        if curves.is_empty() {
            return Ok(Vec::new());
        }
        let placed = self
            .sketches
            .get(target_sketch)
            .map_err(|cause| cause.to_string())?;
        let mut dst = placed.geometry().clone();
        let mut projections = placed.geometry_projections().to_vec();
        let mut created = Vec::new();
        let mut next_index = projections
            .iter()
            .filter_map(|p| match p.source {
                SketchProjectionSource::CutEdge { index, .. } => Some(index + 1),
                _ => None,
            })
            .max()
            .unwrap_or(0);
        for &(feature, curve) in curves {
            if has_matching_cut_edge(&dst, &projections, feature, curve) {
                continue;
            }
            let source = SketchProjectionSource::CutEdge {
                feature,
                index: next_index,
            };
            next_index += 1;
            let projection = match curve {
                CutEdgeCurve2D::Line { start, end } => {
                    create_projected_line(&mut dst, target_sketch, start, end, source, ids)?
                }
                CutEdgeCurve2D::Circle { center, radius } => {
                    create_projected_circle(&mut dst, target_sketch, center, radius, source, ids)?
                }
                CutEdgeCurve2D::Arc {
                    center,
                    start,
                    end,
                    counter_clockwise,
                } => create_projected_arc(
                    &mut dst,
                    target_sketch,
                    center,
                    start,
                    end,
                    counter_clockwise,
                    source,
                    ids,
                )?,
            };
            created.push(projection.entity);
            projections.push(projection);
        }
        if !created.is_empty() {
            self.sketches
                .replace_geometry(target_sketch, dst)
                .map_err(|cause| cause.to_string())?;
            self.sketches
                .set_geometry_projections(target_sketch, projections)
                .map_err(|cause| cause.to_string())?;
        }
        Ok(created)
    }

    /// Whether any sketch in this document owns associative `CutEdge` projections.
    pub fn has_cut_edge_projections(&self) -> bool {
        self.sketches.sketches().iter().any(|sk| {
            sk.geometry_projections()
                .iter()
                .any(|p| matches!(p.source, SketchProjectionSource::CutEdge { .. }))
        })
    }

    /// Re-synchronize all associative `CutEdge` projections across every sketch in this snapshot.
    pub fn sync_cut_edge_projections(
        &mut self,
        mut curves_for_sketch: impl FnMut(
            &DocumentSnapshot,
            DocumentSketchId,
            SketchPlane,
        ) -> Result<Vec<(FeatureId, CutEdgeCurve2D)>, String>,
    ) -> Result<bool, String> {
        let targets: Vec<DocumentSketchId> = self
            .sketches
            .sketches()
            .iter()
            .filter(|sk| {
                sk.geometry_projections()
                    .iter()
                    .any(|p| matches!(p.source, SketchProjectionSource::CutEdge { .. }))
            })
            .map(|sk| sk.id())
            .collect();
        let mut any_changed = false;
        for sketch_id in targets {
            let Ok(plane) = self.resolve_sketch_plane(sketch_id) else {
                continue;
            };
            let new_curves = curves_for_sketch(self, sketch_id, plane)?;
            let placed = self
                .sketches
                .get(sketch_id)
                .map_err(|cause| cause.to_string())?;
            let projections = placed.geometry_projections().to_vec();
            let mut dst = placed.geometry().clone();
            let mut changed = false;
            let mut used_new = vec![false; new_curves.len()];
            for proj in &projections {
                let SketchProjectionSource::CutEdge { feature, .. } = proj.source else {
                    continue;
                };
                if let Some(idx) = match_best_new_curve(&dst, proj, feature, &new_curves, &used_new)
                {
                    used_new[idx] = true;
                    if update_cut_edge_projection(&mut dst, proj, new_curves[idx].1)? {
                        changed = true;
                    }
                }
            }
            if changed {
                self.sketches
                    .replace_geometry(sketch_id, dst)
                    .map_err(|cause| cause.to_string())?;
                any_changed = true;
            }
        }
        Ok(any_changed)
    }

    /// Re-synchronize all associative `CutEdge` projections across every sketch using `ids`,
    /// adding newly-appearing segments and removing stale ones when section topology changes.
    pub fn sync_cut_edge_projections_with_ids(
        &mut self,
        datums: Option<&crate::feature::work_geometry::WorkGeometryEvaluation>,
        ids: &mut RecipeReservations<'_>,
        mut curves_for_sketch: impl FnMut(
            &DocumentSnapshot,
            DocumentSketchId,
            SketchPlane,
        ) -> Result<Vec<(FeatureId, CutEdgeCurve2D)>, String>,
    ) -> Result<bool, String> {
        let targets = cut_edge_sketch_ids(self);
        let mut any_changed = false;
        for sketch_id in targets {
            let plane = match datums {
                Some(d) => self
                    .resolve_sketch_plane_with_datums(sketch_id, d)
                    .or_else(|_| self.resolve_sketch_plane(sketch_id)),
                None => self.resolve_sketch_plane(sketch_id),
            };
            let Ok(plane) = plane else {
                continue;
            };
            let new_curves = curves_for_sketch(self, sketch_id, plane)?;
            let placed = self
                .sketches
                .get(sketch_id)
                .map_err(|cause| cause.to_string())?;
            let old_projections = placed.geometry_projections().to_vec();
            let mut dst = placed.geometry().clone();
            let mut used_new = vec![false; new_curves.len()];
            let mut next_projections = Vec::with_capacity(old_projections.len());
            let mut to_delete = Vec::new();
            let mut changed = false;
            for proj in &old_projections {
                let SketchProjectionSource::CutEdge { feature, .. } = proj.source else {
                    next_projections.push(proj.clone());
                    continue;
                };
                if let Some(idx) = match_best_new_curve(&dst, proj, feature, &new_curves, &used_new)
                {
                    used_new[idx] = true;
                    if update_cut_edge_projection(&mut dst, proj, new_curves[idx].1)? {
                        changed = true;
                    }
                    next_projections.push(proj.clone());
                } else {
                    to_delete.push(proj.entity);
                    to_delete.extend_from_slice(&proj.points);
                    changed = true;
                }
            }
            if !to_delete.is_empty() {
                to_delete.sort_by_key(|id| id.0);
                to_delete.dedup();
                let _ = dst.delete_entities(&to_delete);
            }
            let mut next_index = next_projections
                .iter()
                .filter_map(|p| match p.source {
                    SketchProjectionSource::CutEdge { index, .. } => Some(index + 1),
                    _ => None,
                })
                .max()
                .unwrap_or(0);
            for (idx, &(feature, curve)) in new_curves.iter().enumerate() {
                if used_new[idx] {
                    continue;
                }
                let source = SketchProjectionSource::CutEdge {
                    feature,
                    index: next_index,
                };
                next_index += 1;
                let projection = create_cut_edge_curve(&mut dst, sketch_id, curve, source, ids)?;
                next_projections.push(projection);
                changed = true;
            }
            if changed {
                self.sketches
                    .replace_geometry(sketch_id, dst)
                    .map_err(|cause| cause.to_string())?;
                self.sketches
                    .set_geometry_projections(sketch_id, next_projections)
                    .map_err(|cause| cause.to_string())?;
                any_changed = true;
            }
        }
        Ok(any_changed)
    }
}

fn cut_edge_sketch_ids(snapshot: &DocumentSnapshot) -> Vec<DocumentSketchId> {
    snapshot
        .sketches
        .sketches()
        .iter()
        .filter(|sk| {
            sk.geometry_projections()
                .iter()
                .any(|p| matches!(p.source, SketchProjectionSource::CutEdge { .. }))
        })
        .map(|sk| sk.id())
        .collect()
}

fn create_cut_edge_curve(
    dst: &mut Sketch2D,
    target_sketch: DocumentSketchId,
    curve: CutEdgeCurve2D,
    source: SketchProjectionSource,
    ids: &mut RecipeReservations<'_>,
) -> Result<SketchGeometryProjection, String> {
    match curve {
        CutEdgeCurve2D::Line { start, end } => {
            create_projected_line(dst, target_sketch, start, end, source, ids)
        }
        CutEdgeCurve2D::Circle { center, radius } => {
            create_projected_circle(dst, target_sketch, center, radius, source, ids)
        }
        CutEdgeCurve2D::Arc {
            center,
            start,
            end,
            counter_clockwise,
        } => create_projected_arc(
            dst,
            target_sketch,
            center,
            start,
            end,
            counter_clockwise,
            source,
            ids,
        ),
    }
}

fn has_matching_cut_edge(
    sketch: &Sketch2D,
    projections: &[SketchGeometryProjection],
    feature: FeatureId,
    curve: CutEdgeCurve2D,
) -> bool {
    projections.iter().any(|proj| {
        if !matches!(proj.source, SketchProjectionSource::CutEdge { feature: f, .. } if f == feature)
        {
            return false;
        }
        match curve {
            CutEdgeCurve2D::Line { start, end } => sketch.line(proj.entity).ok().is_some_and(|l| {
                let Ok(a) = sketch.point(l.endpoints[0]) else {
                    return false;
                };
                let Ok(b) = sketch.point(l.endpoints[1]) else {
                    return false;
                };
                (pt_close(a.position, start) && pt_close(b.position, end))
                    || (pt_close(a.position, end) && pt_close(b.position, start))
            }),
            CutEdgeCurve2D::Circle { center, radius } => {
                sketch.circle(proj.entity).ok().is_some_and(|c| {
                    sketch
                        .point(c.center)
                        .ok()
                        .is_some_and(|p| pt_close(p.position, center))
                        && (c.radius - radius).abs() < MATCH_TOL
                })
            }
            CutEdgeCurve2D::Arc {
                center, start, end, ..
            } => sketch.arc(proj.entity).ok().is_some_and(|a| {
                let (Ok(c), Ok(s), Ok(e)) = (
                    sketch.point(a.center),
                    sketch.point(a.start),
                    sketch.point(a.end),
                ) else {
                    return false;
                };
                pt_close(c.position, center)
                    && pt_close(s.position, start)
                    && pt_close(e.position, end)
            }),
        }
    })
}

fn match_best_new_curve(
    sketch: &Sketch2D,
    proj: &SketchGeometryProjection,
    feature: FeatureId,
    new_curves: &[(FeatureId, CutEdgeCurve2D)],
    used: &[bool],
) -> Option<usize> {
    let mut best: Option<(usize, f64)> = None;
    for (i, &(f, curve)) in new_curves.iter().enumerate() {
        if used[i] || f != feature {
            continue;
        }
        let Some(score) = curve_distance_score(sketch, proj.entity, curve) else {
            continue;
        };
        if best.is_none_or(|(_, best_score)| score < best_score) {
            best = Some((i, score));
        }
    }
    best.map(|(i, _)| i)
}

fn curve_distance_score(
    sketch: &Sketch2D,
    entity: SketchEntityId,
    curve: CutEdgeCurve2D,
) -> Option<f64> {
    match curve {
        CutEdgeCurve2D::Line { start, end } => {
            let line = sketch.line(entity).ok()?;
            let a = sketch.point(line.endpoints[0]).ok()?.position;
            let b = sketch.point(line.endpoints[1]).ok()?.position;
            let d_same = dist(a, start) + dist(b, end);
            let d_flip = dist(a, end) + dist(b, start);
            let u_old = unit_dir(a, b);
            let u_new = unit_dir(start, end);
            let parallel_penalty = (1.0 - (u_old[0] * u_new[0] + u_old[1] * u_new[1]).abs()) * 1e4;
            Some(d_same.min(d_flip) + parallel_penalty)
        }
        CutEdgeCurve2D::Circle { center, radius } => {
            let circle = sketch.circle(entity).ok()?;
            let c = sketch.point(circle.center).ok()?.position;
            Some(dist(c, center) + (circle.radius - radius).abs())
        }
        CutEdgeCurve2D::Arc {
            center, start, end, ..
        } => {
            let arc = sketch.arc(entity).ok()?;
            let c = sketch.point(arc.center).ok()?.position;
            let s = sketch.point(arc.start).ok()?.position;
            let e = sketch.point(arc.end).ok()?.position;
            Some(dist(c, center) + dist(s, start) + dist(e, end))
        }
    }
}

fn update_cut_edge_projection(
    dst: &mut Sketch2D,
    proj: &SketchGeometryProjection,
    curve: CutEdgeCurve2D,
) -> Result<bool, String> {
    let Some(cid) = proj.ground_constraint else {
        return Ok(false);
    };
    match curve {
        CutEdgeCurve2D::Line { start, end } if proj.points.len() == 2 => {
            let cur_a = dst
                .point(proj.points[0])
                .map_err(|e| e.to_string())?
                .position;
            let cur_b = dst
                .point(proj.points[1])
                .map_err(|e| e.to_string())?
                .position;
            let (new_a, new_b) =
                if dist(cur_a, start) + dist(cur_b, end) <= dist(cur_a, end) + dist(cur_b, start) {
                    (start, end)
                } else {
                    (end, start)
                };
            let points = [
                SketchPoint2D {
                    id: proj.points[0],
                    position: new_a,
                },
                SketchPoint2D {
                    id: proj.points[1],
                    position: new_b,
                },
            ];
            update_grounded(dst, cid, &points)
        }
        CutEdgeCurve2D::Circle { center, radius } if proj.points.len() == 1 => {
            crate::history::sketch_spline_edit::sketch_project_geometry_sync::update_grounded_circle(
                dst,
                cid,
                proj.entity,
                proj.points[0],
                center,
                radius,
            )
        }
        CutEdgeCurve2D::Arc {
            center, start, end, ..
        } if proj.points.len() == 3 => {
            let points = [
                SketchPoint2D {
                    id: proj.points[0],
                    position: center,
                },
                SketchPoint2D {
                    id: proj.points[1],
                    position: start,
                },
                SketchPoint2D {
                    id: proj.points[2],
                    position: end,
                },
            ];
            crate::history::sketch_spline_edit::sketch_project_geometry_sync::update_grounded_points(
                dst, cid, &points,
            )
        }
        _ => Ok(false),
    }
}

fn update_grounded(
    dst: &mut Sketch2D,
    cid: crate::sketch::SketchConstraintId,
    points: &[SketchPoint2D],
) -> Result<bool, String> {
    crate::history::sketch_spline_edit::sketch_project_geometry_sync::update_grounded_points(
        dst, cid, points,
    )
}

fn pt_close(a: [f64; 2], b: [f64; 2]) -> bool {
    dist(a, b) < MATCH_TOL
}

fn dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn unit_dir(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len = dx.hypot(dy);
    if len < 1e-12 {
        [0.0, 0.0]
    } else {
        [dx / len, dy / len]
    }
}
