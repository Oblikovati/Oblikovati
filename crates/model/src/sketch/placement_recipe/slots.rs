// SPDX-License-Identifier: GPL-2.0-only
use super::fields::{distance, field};
use super::*;
use crate::sketch::SketchSlotPlacement;
use SketchPlacementBinding::{ArcSweep, Diameter, Distance, LineAngle, Radius, SteeringAngle};
impl SketchPlacementRecipe {
    /// Build the constrained straight-slot graph; example: `SketchPlacementRecipe::straight_slot([[0.0,0.0],[10.0,0.0]],2.0)?`.
    pub fn straight_slot(centers: [[f64; 2]; 2], width: f64) -> Result<Self, SketchError> {
        let layout = SketchSlotPlacement::Centers(centers).layout(width)?;
        let mut members: Vec<_> = layout.members.into_iter().map(boundary).collect();
        members.push(SketchPlacementMember {
            centerline: false,
            geometry: SketchPlacementGeometry::Path(SketchPathMember::Line([5, 4])),
            construction: true,
        });
        let mut relations: Vec<_> = [(0, 1), (2, 1), (2, 3), (0, 3)]
            .into_iter()
            .map(|(line, curve)| SketchPlacementRelation::LineTangent { line, curve })
            .collect();
        relations.push(SketchPlacementRelation::EqualRadius([1, 3]));
        let fields = straight_fields(centers, width, &layout.points);
        Ok(Self {
            picked_points: Default::default(),
            circular_checks: Vec::new(),
            points: layout.points,
            members,
            relations,
            fields,
        })
    }
    /// Build a center-to-center straight slot from two cap centers and a point on its boundary.
    /// Uses tangent and parallel relations and binds Length, Angle, and Width as driving dimensions.
    pub fn center_to_center_slot(
        centers: [[f64; 2]; 2],
        point_on_slot: [f64; 2],
    ) -> Result<Self, SketchError> {
        let width = slot_width_from_point(centers, point_on_slot)?;
        let layout = SketchSlotPlacement::Centers(centers).layout(width)?;
        let mut members: Vec<_> = layout.members.into_iter().map(boundary).collect();
        members.push(SketchPlacementMember {
            centerline: false,
            geometry: SketchPlacementGeometry::Path(SketchPathMember::Line([5, 4])),
            construction: true,
        });
        let mut relations: Vec<_> = [(0, 1), (2, 1), (2, 3), (0, 3)]
            .into_iter()
            .map(|(line, curve)| SketchPlacementRelation::LineTangent { line, curve })
            .collect();
        relations.push(SketchPlacementRelation::Parallel([0, 2]));
        let delta = [centers[1][0] - centers[0][0], centers[1][1] - centers[0][1]];
        let fields = vec![
            field("Length", distance(centers), centers, Distance([5, 4])),
            field("Angle", delta[1].atan2(delta[0]), centers, LineAngle(4)),
            field(
                "Width",
                width,
                [layout.points[0], layout.points[3]],
                Diameter(3),
            ),
        ];
        Ok(Self {
            picked_points: Default::default(),
            circular_checks: Vec::new(),
            points: layout.points,
            members,
            relations,
            fields,
        })
    }
    /// Build an overall-length straight slot from two outer cap endpoints and a point on its boundary.
    /// Constrains the outer endpoints to the cap arc midpoints so Length drives overall extent.
    pub fn overall_slot(
        endpoints: [[f64; 2]; 2],
        point_on_slot: [f64; 2],
    ) -> Result<Self, SketchError> {
        let width = slot_width_from_point(endpoints, point_on_slot)?;
        let mut layout = SketchSlotPlacement::Overall(endpoints).layout(width)?;
        layout.points.push(endpoints[0]);
        layout.points.push(endpoints[1]);
        let mut members: Vec<_> = layout.members.into_iter().map(boundary).collect();
        members.push(SketchPlacementMember {
            centerline: false,
            geometry: SketchPlacementGeometry::Path(SketchPathMember::Line([5, 4])),
            construction: true,
        });
        let mut relations: Vec<_> = [(0, 1), (2, 1), (2, 3), (0, 3)]
            .into_iter()
            .map(|(line, curve)| SketchPlacementRelation::LineTangent { line, curve })
            .collect();
        relations.push(SketchPlacementRelation::Parallel([0, 2]));
        relations.push(SketchPlacementRelation::ArcMidpoint { point: 6, arc: 3 });
        relations.push(SketchPlacementRelation::ArcMidpoint { point: 7, arc: 1 });
        let delta = [
            endpoints[1][0] - endpoints[0][0],
            endpoints[1][1] - endpoints[0][1],
        ];
        let fields = vec![
            field("Length", distance(endpoints), endpoints, Distance([6, 7])),
            field("Angle", delta[1].atan2(delta[0]), endpoints, LineAngle(4)),
            field(
                "Width",
                width,
                [layout.points[0], layout.points[3]],
                Diameter(3),
            ),
        ];
        Ok(Self {
            picked_points: Default::default(),
            circular_checks: Vec::new(),
            points: layout.points,
            members,
            relations,
            fields,
        })
    }
    /// Build a center-point straight slot from its center, one cap center, and a point on its boundary.
    /// Constrains the center as the midpoint of the construction centerline so Length drives half-length.
    pub fn center_point_slot(
        center: [f64; 2],
        second_point: [f64; 2],
        point_on_slot: [f64; 2],
    ) -> Result<Self, SketchError> {
        let opposite = [
            2.0 * center[0] - second_point[0],
            2.0 * center[1] - second_point[1],
        ];
        let width = slot_width_from_point([opposite, second_point], point_on_slot)?;
        let mut layout = SketchSlotPlacement::SlotCenter([center, second_point]).layout(width)?;
        layout.points.push(center);
        let mut members: Vec<_> = layout.members.into_iter().map(boundary).collect();
        members.push(SketchPlacementMember {
            centerline: false,
            geometry: SketchPlacementGeometry::Path(SketchPathMember::Line([5, 4])),
            construction: true,
        });
        let mut relations: Vec<_> = [(0, 1), (2, 1), (2, 3), (0, 3)]
            .into_iter()
            .map(|(line, curve)| SketchPlacementRelation::LineTangent { line, curve })
            .collect();
        relations.push(SketchPlacementRelation::Parallel([0, 2]));
        relations.push(SketchPlacementRelation::Midpoint { point: 6, line: 4 });
        let delta = [second_point[0] - center[0], second_point[1] - center[1]];
        let fields = vec![
            field(
                "Length",
                distance([center, second_point]),
                [center, second_point],
                Distance([6, 4]),
            ),
            field(
                "Angle",
                delta[1].atan2(delta[0]),
                [center, second_point],
                LineAngle(4),
            ),
            field(
                "Width",
                width,
                [layout.points[0], layout.points[3]],
                Diameter(3),
            ),
        ];
        Ok(Self {
            picked_points: Default::default(),
            circular_checks: Vec::new(),
            points: layout.points,
            members,
            relations,
            fields,
        })
    }
    /// Build a shared-center arc slot without a redundant centerline arc; example: `SketchPlacementRecipe::arc_slot(center,[start,end],2.0,true)?`.
    pub fn arc_slot(
        center: [f64; 2],
        endpoints: [[f64; 2]; 2],
        width: f64,
        ccw: bool,
    ) -> Result<Self, SketchError> {
        let layout = SketchSlotPlacement::Arc {
            center,
            endpoints,
            counter_clockwise: ccw,
        }
        .layout(width)?;
        let points: Vec<_> = [4, 0, 2, 3, 1, 7, 6]
            .map(|index| layout.points[index])
            .to_vec();
        // Go aa8297d1: one shared center removes the need for a concentric relation.
        let members = [
            arc(0, [1, 2], ccw),
            arc(6, [2, 3], ccw),
            arc(0, [3, 4], !ccw),
            arc(5, [4, 1], ccw),
        ]
        .map(boundary)
        .to_vec();
        // Four pinned tangencies are independent; cap equality and a centerline arc add redundant equations.
        let relations = [[0, 1], [0, 3], [2, 1], [2, 3]]
            .map(SketchPlacementRelation::CircularTangent)
            .to_vec();
        let fields = curved_fields(center, endpoints, width, points[1]);
        Ok(Self {
            picked_points: Default::default(),
            circular_checks: Vec::new(),
            points,
            members,
            relations,
            fields,
        })
    }
    /// Build a center-point arc slot with a construction center arc and driving Radius, Sweep, and Width fields.
    /// Supports both normal slots (`width < 2 * radius`) and full-width slots (`width == 2 * radius`) where the inner arc collapses to the center.
    pub fn center_point_arc_slot(
        center: [f64; 2],
        endpoints: [[f64; 2]; 2],
        point_on_slot: [f64; 2],
        ccw: bool,
    ) -> Result<Self, SketchError> {
        let width = Self::arc_slot_width_from_point(center, endpoints, ccw, point_on_slot)?;
        let [start, raw_end] = endpoints;
        let radius = distance([center, start]);
        let end_dist = distance([center, raw_end]);
        if !radius.is_finite() || radius <= 0.0 || !end_dist.is_finite() || end_dist <= 0.0 {
            return Err(SketchError::Definition(format!(
                "arc slot center {center:?}, endpoints {endpoints:?}: expected positive finite radii"
            )));
        }
        let from_dir = [
            (start[0] - center[0]) / radius,
            (start[1] - center[1]) / radius,
        ];
        let to_dir = [
            (raw_end[0] - center[0]) / end_dist,
            (raw_end[1] - center[1]) / end_dist,
        ];
        let end_on_radius = [
            center[0] + to_dir[0] * radius,
            center[1] + to_dir[1] * radius,
        ];
        let half = width / 2.0;
        let inner = radius - half;
        if inner < -1e-9 {
            return Err(SketchError::Definition(format!(
                "arc slot radius {radius}, width {width}: width exceeds twice the center arc radius"
            )));
        }
        let start_angle = (start[1] - center[1]).atan2(start[0] - center[0]);
        let end_angle = (end_on_radius[1] - center[1]).atan2(end_on_radius[0] - center[0]);
        let sweep = (if ccw {
            end_angle - start_angle
        } else {
            start_angle - end_angle
        })
        .rem_euclid(std::f64::consts::TAU);
        if inner <= 1e-9 {
            let outer = radius + half;
            let outer_start = [
                center[0] + from_dir[0] * outer,
                center[1] + from_dir[1] * outer,
            ];
            let outer_end = [center[0] + to_dir[0] * outer, center[1] + to_dir[1] * outer];
            let points = vec![center, outer_start, outer_end, start, end_on_radius];
            let mut members = vec![
                boundary(arc(0, [1, 2], ccw)),
                boundary(arc(4, [2, 0], ccw)),
                boundary(arc(3, [0, 1], ccw)),
            ];
            members.push(SketchPlacementMember {
                centerline: false,
                geometry: SketchPlacementGeometry::Path(arc(0, [3, 4], ccw)),
                construction: true,
            });
            let relations = [[0, 1], [0, 2]]
                .map(SketchPlacementRelation::CircularTangent)
                .to_vec();
            let fields = vec![
                field("Radius", radius, [center, start], Radius(3)),
                field("Start angle", start_angle, [center, start], SteeringAngle),
                field("Sweep", sweep, [start, end_on_radius], ArcSweep(3)),
                field("Width", width, [outer_start, center], Diameter(2)),
            ];
            return Ok(Self {
                picked_points: Default::default(),
                circular_checks: Vec::new(),
                points,
                members,
                relations,
                fields,
            });
        }
        let layout = SketchSlotPlacement::Arc {
            center,
            endpoints,
            counter_clockwise: ccw,
        }
        .layout(width)?;
        let points: Vec<_> = [4, 0, 2, 3, 1, 7, 6]
            .map(|index| layout.points[index])
            .to_vec();
        let mut members: Vec<_> = [
            arc(0, [1, 2], ccw),
            arc(6, [2, 3], ccw),
            arc(0, [3, 4], !ccw),
            arc(5, [4, 1], ccw),
        ]
        .map(boundary)
        .to_vec();
        members.push(SketchPlacementMember {
            centerline: false,
            geometry: SketchPlacementGeometry::Path(arc(0, [5, 6], ccw)),
            construction: true,
        });
        let relations = [[0, 1], [0, 3], [2, 1], [2, 3]]
            .map(SketchPlacementRelation::CircularTangent)
            .to_vec();
        let fields = vec![
            field("Radius", radius, [center, start], Radius(4)),
            field("Start angle", start_angle, [center, start], SteeringAngle),
            field("Sweep", sweep, [start, end_on_radius], ArcSweep(4)),
            field("Width", width, [points[1], points[4]], Diameter(3)),
        ];
        Ok(Self {
            picked_points: Default::default(),
            circular_checks: Vec::new(),
            points,
            members,
            relations,
            fields,
        })
    }
    /// Build a three-point arc slot with its construction center arc and 4 tangent constraints.
    pub fn three_point_arc_slot(
        center: [f64; 2],
        endpoints: [[f64; 2]; 2],
        width: f64,
        ccw: bool,
    ) -> Result<Self, SketchError> {
        let mut recipe = Self::arc_slot(center, endpoints, width, ccw)?;
        recipe.members.push(SketchPlacementMember {
            centerline: false,
            geometry: SketchPlacementGeometry::Path(arc(0, [5, 6], ccw)),
            construction: true,
        });
        Ok(recipe)
    }
    /// Derive the width of an arc slot from a point on its boundary (twice its distance to the center arc).
    pub fn arc_slot_width_from_point(
        center: [f64; 2],
        endpoints: [[f64; 2]; 2],
        ccw: bool,
        point: [f64; 2],
    ) -> Result<f64, SketchError> {
        let [start, raw_end] = endpoints;
        let radius = distance([center, start]);
        let end_dist = distance([center, raw_end]);
        if !radius.is_finite() || radius <= 0.0 || !end_dist.is_finite() || end_dist <= 0.0 {
            return Err(SketchError::Definition(format!(
                "arc slot center {center:?}, endpoints {endpoints:?}: expected distinct finite radii"
            )));
        }
        let end = [
            center[0] + (raw_end[0] - center[0]) / end_dist * radius,
            center[1] + (raw_end[1] - center[1]) / end_dist * radius,
        ];
        let p_dist = distance([center, point]);
        let nearest_dist = if p_dist <= 1e-12 {
            radius
        } else {
            let from = (start[1] - center[1]).atan2(start[0] - center[0]);
            let to = (end[1] - center[1]).atan2(end[0] - center[0]);
            let angle = (point[1] - center[1]).atan2(point[0] - center[0]);
            let sweep = (if ccw { to - from } else { from - to }).rem_euclid(std::f64::consts::TAU);
            let offset =
                (if ccw { angle - from } else { from - angle }).rem_euclid(std::f64::consts::TAU);
            if offset <= sweep {
                (p_dist - radius).abs()
            } else {
                distance([point, start]).min(distance([point, end]))
            }
        };
        let width = 2.0 * nearest_dist;
        if !width.is_finite() || width <= 0.0 {
            return Err(SketchError::Definition(format!(
                "arc slot width {width}: expected a point away from the center arc"
            )));
        }
        Ok(width)
    }
}
fn boundary(path: SketchPathMember) -> SketchPlacementMember {
    SketchPlacementMember {
        centerline: false,
        geometry: SketchPlacementGeometry::Path(path),
        construction: false,
    }
}
fn arc(center: usize, endpoints: [usize; 2], counter_clockwise: bool) -> SketchPathMember {
    SketchPathMember::Arc {
        center,
        endpoints,
        counter_clockwise,
    }
}
fn straight_fields(
    centers: [[f64; 2]; 2],
    width: f64,
    points: &[[f64; 2]],
) -> Vec<SketchPlacementField> {
    let delta = [centers[1][0] - centers[0][0], centers[1][1] - centers[0][1]];
    vec![
        field("Length", distance(centers), centers, Distance([5, 4])),
        field("Angle", delta[1].atan2(delta[0]), centers, SteeringAngle),
        field("Width", width, [points[0], points[3]], Diameter(3)),
    ]
}
fn curved_fields(
    center: [f64; 2],
    [start, end]: [[f64; 2]; 2],
    width: f64,
    outer_start: [f64; 2],
) -> Vec<SketchPlacementField> {
    vec![
        field(
            "Radius",
            distance([center, start]),
            [center, start],
            Distance([0, 5]),
        ),
        super::fields::sweep_field(center, [start, end]),
        field("Width", width, [start, outer_start], Diameter(3)),
    ]
}
fn slot_width_from_point(centers: [[f64; 2]; 2], point: [f64; 2]) -> Result<f64, SketchError> {
    let [first, last] = centers;
    let dx = last[0] - first[0];
    let dy = last[1] - first[1];
    let len_sq = dx * dx + dy * dy;
    if !len_sq.is_finite() || len_sq <= 0.0 {
        return Err(SketchError::Definition(format!(
            "slot centers {centers:?}: expected distinct finite centers"
        )));
    }
    let t = (((point[0] - first[0]) * dx + (point[1] - first[1]) * dy) / len_sq).clamp(0.0, 1.0);
    let nearest = [first[0] + t * dx, first[1] + t * dy];
    let width = 2.0 * (point[0] - nearest[0]).hypot(point[1] - nearest[1]);
    if !width.is_finite() || width <= 0.0 {
        return Err(SketchError::Definition(format!(
            "slot width {width}: expected a point away from the centerline"
        )));
    }
    Ok(width)
}
