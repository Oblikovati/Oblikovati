// SPDX-License-Identifier: GPL-2.0-only
//! Sketch2D entity validation, DOF accounting, analytic pick witness, and closed loop extraction.

use crate::model2d::{
    SketchConstraint, SketchConstraintKind, SketchEntity2D, SketchPoint2, SolvedSketchProfile,
};
use oblikovati_foundation::{DomainError, SketchEntityId};
use std::collections::BTreeMap;

pub(crate) fn validate_entity(entity: &SketchEntity2D) -> Result<(), DomainError> {
    match entity {
        SketchEntity2D::Circle { radius, .. } | SketchEntity2D::Arc { radius, .. }
            if !radius.is_finite() || *radius <= 0.0 =>
        {
            Err(DomainError::InvalidQuantity {
                operation: "sketch.addEntity",
                detail: format!("radius {radius}: expected strictly positive finite value"),
            })
        }
        SketchEntity2D::Line { start, end, .. } if start.distance(*end) <= 1e-9 => {
            Err(DomainError::InvalidQuantity {
                operation: "sketch.addEntity",
                detail: "degenerate zero-length sketch line".into(),
            })
        }
        _ => Ok(()),
    }
}

pub(crate) fn entity_dof(entity: &SketchEntity2D) -> usize {
    match entity {
        SketchEntity2D::Point { .. } | SketchEntity2D::Text { .. } => 2,
        SketchEntity2D::Circle { .. } => 3,
        SketchEntity2D::Line { .. } => 4,
        SketchEntity2D::Arc { .. } | SketchEntity2D::Ellipse { .. } => 5,
        SketchEntity2D::Spline { control_points, .. } => control_points.len() * 2,
        SketchEntity2D::ProjectedCurve { .. } => 0,
    }
}

pub(crate) fn constraint_dof(c: &SketchConstraint) -> usize {
    match c.kind {
        SketchConstraintKind::Coincident
        | SketchConstraintKind::Concentric
        | SketchConstraintKind::Fix => 2,
        _ => 1,
    }
}

pub(crate) fn entity_closest_point(
    entity: &SketchEntity2D,
    cursor: SketchPoint2,
) -> Option<(f64, f64, SketchPoint2)> {
    match entity {
        SketchEntity2D::Point { at, .. } | SketchEntity2D::Text { anchor: at, .. } => {
            Some((cursor.distance(*at), 0.0, *at))
        }
        SketchEntity2D::Line { start, end, .. } => {
            let dx = end.x - start.x;
            let dy = end.y - start.y;
            let len2 = dx * dx + dy * dy;
            if len2 <= 1e-18 {
                return None;
            }
            let t =
                (((cursor.x - start.x) * dx + (cursor.y - start.y) * dy) / len2).clamp(0.0, 1.0);
            let pt = SketchPoint2::new(start.x + t * dx, start.y + t * dy);
            Some((cursor.distance(pt), t, pt))
        }
        SketchEntity2D::Circle { center, radius, .. } => {
            let angle = (cursor.y - center.y).atan2(cursor.x - center.x);
            let pt = SketchPoint2::new(
                center.x + radius * angle.cos(),
                center.y + radius * angle.sin(),
            );
            Some((cursor.distance(pt), angle, pt))
        }
        _ => None,
    }
}

pub(crate) fn extract_profiles(
    entities: &BTreeMap<SketchEntityId, SketchEntity2D>,
) -> Vec<SolvedSketchProfile> {
    let mut profiles = Vec::new();
    for (&id, entity) in entities {
        if let SketchEntity2D::Circle {
            center,
            radius,
            construction: false,
        } = entity
        {
            let mut loop_pts = Vec::with_capacity(24);
            for i in 0..24 {
                let theta = (i as f64) * std::f64::consts::TAU / 24.0;
                loop_pts.push(SketchPoint2::new(
                    center.x + radius * theta.cos(),
                    center.y + radius * theta.sin(),
                ));
            }
            profiles.push(SolvedSketchProfile {
                index: profiles.len(),
                entity_ids: vec![id],
                outer_loop: loop_pts,
                area_cm2: std::f64::consts::PI * radius * radius,
            });
        }
    }
    let segments: Vec<(SketchEntityId, SketchPoint2, SketchPoint2)> = entities
        .iter()
        .filter_map(|(&id, ent)| match ent {
            SketchEntity2D::Line {
                start,
                end,
                construction: false,
            } => Some((id, *start, *end)),
            _ => None,
        })
        .collect();
    if let Some((ids, loop_pts)) = trace_closed_line_loop(&segments) {
        let area_cm2 = polygon_area(&loop_pts).abs();
        if area_cm2 > 1e-9 {
            profiles.push(SolvedSketchProfile {
                index: profiles.len(),
                entity_ids: ids,
                outer_loop: loop_pts,
                area_cm2,
            });
        }
    }
    profiles
}

fn trace_closed_line_loop(
    segments: &[(SketchEntityId, SketchPoint2, SketchPoint2)],
) -> Option<(Vec<SketchEntityId>, Vec<SketchPoint2>)> {
    if segments.len() < 3 {
        return None;
    }
    let mut used = vec![false; segments.len()];
    used[0] = true;
    let mut ids = vec![segments[0].0];
    let mut pts = vec![segments[0].1, segments[0].2];
    let origin = segments[0].1;
    while pts.len() <= segments.len() {
        let tip = *pts.last()?;
        if pts.len() >= 4 && tip.distance(origin) < 1e-6 {
            pts.pop();
            return Some((ids, pts));
        }
        let (idx, (id, s, e)) = segments.iter().enumerate().find(|(i, (_, s, e))| {
            !used[*i] && (s.distance(tip) < 1e-6 || e.distance(tip) < 1e-6)
        })?;
        used[idx] = true;
        ids.push(*id);
        let next_pt = if s.distance(tip) < 1e-6 { *e } else { *s };
        pts.push(next_pt);
    }
    if pts.last()?.distance(origin) < 1e-6 {
        pts.pop();
        return Some((ids, pts));
    }
    None
}

fn polygon_area(pts: &[SketchPoint2]) -> f64 {
    let mut sum = 0.0;
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        sum += a.x * b.y - b.x * a.y;
    }
    0.5 * sum
}
