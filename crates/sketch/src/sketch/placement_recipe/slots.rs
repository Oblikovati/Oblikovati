// SPDX-License-Identifier: GPL-2.0-only
use super::fields::{distance, field};
use super::*;
use crate::sketch::SketchSlotPlacement;
use SketchPlacementBinding::{ArcSweep, Diameter, Distance, LineAngle, Radius, SteeringAngle};
fn straight_slot_base(
    layout_members: [SketchPathMember; 4],
    extra_relations: &[SketchPlacementRelation],
) -> (Vec<SketchPlacementMember>, Vec<SketchPlacementRelation>) {
    let mut members: Vec<_> = layout_members.into_iter().map(boundary).collect();
    members.push(SketchPlacementMember {
        centerline: false,
        geometry: SketchPlacementGeometry::Path(SketchPathMember::Line([5, 4])),
        construction: true,
    });
    let mut relations: Vec<_> = [(0, 1), (2, 1), (2, 3), (0, 3)]
        .into_iter()
        .map(|(line, curve)| SketchPlacementRelation::LineTangent { line, curve })
        .collect();
    relations.extend(extra_relations.iter().copied());
    (members, relations)
}

fn straight_slot_driving_fields(
    span: [[f64; 2]; 2],
    length_binding: SketchPlacementBinding,
    width: f64,
    points: &[[f64; 2]],
) -> Vec<SketchPlacementField> {
    let delta = [span[1][0] - span[0][0], span[1][1] - span[0][1]];
    vec![
        field("Length", distance(span), span, length_binding),
        field("Angle", delta[1].atan2(delta[0]), span, LineAngle(4)),
        field("Width", width, [points[0], points[3]], Diameter(3)),
    ]
}

fn slot_recipe(
    points: Vec<[f64; 2]>,
    members: Vec<SketchPlacementMember>,
    relations: Vec<SketchPlacementRelation>,
    fields: Vec<SketchPlacementField>,
) -> SketchPlacementRecipe {
    SketchPlacementRecipe {
        picked_points: Default::default(),
        circular_checks: Vec::new(),
        points,
        members,
        relations,
        fields,
    }
}

impl SketchPlacementRecipe {
    /// Build a center-to-center straight slot from two cap centers and a point on its boundary.
    /// Uses tangent and parallel relations and binds Length, Angle, and Width as driving dimensions.
    pub fn center_to_center_slot(
        centers: [[f64; 2]; 2],
        point_on_slot: [f64; 2],
    ) -> Result<Self, SketchError> {
        let width = slot_width_from_point(centers, point_on_slot)?;
        let layout = SketchSlotPlacement::Centers(centers).layout(width)?;
        let (members, relations) =
            straight_slot_base(layout.members, &[SketchPlacementRelation::Parallel([0, 2])]);
        let fields = straight_slot_driving_fields(centers, Distance([5, 4]), width, &layout.points);
        Ok(slot_recipe(layout.points, members, relations, fields))
    }
    /// Build an overall-length straight slot from two outer cap endpoints and a point on its boundary.
    /// Constrains the outer endpoints to the cap arc midpoints so Length drives overall extent.
    pub fn overall_slot(
        endpoints: [[f64; 2]; 2],
        point_on_slot: [f64; 2],
    ) -> Result<Self, SketchError> {
        let width = slot_width_from_point(endpoints, point_on_slot)?;
        let mut layout = SketchSlotPlacement::Overall(endpoints).layout(width)?;
        layout.points.extend(endpoints);
        let extra = [
            SketchPlacementRelation::Parallel([0, 2]),
            SketchPlacementRelation::ArcMidpoint { point: 6, arc: 3 },
            SketchPlacementRelation::ArcMidpoint { point: 7, arc: 1 },
        ];
        let (members, relations) = straight_slot_base(layout.members, &extra);
        let fields =
            straight_slot_driving_fields(endpoints, Distance([6, 7]), width, &layout.points);
        Ok(slot_recipe(layout.points, members, relations, fields))
    }
    /// Build a center-point straight slot from its center, one cap center, and a point on its boundary.
    /// Constrains the center as the midpoint of the construction centerline so Length drives half-length.
    pub fn center_point_slot(
        center: [f64; 2],
        second_point: [f64; 2],
        point_on_slot: [f64; 2],
    ) -> Result<Self, SketchError> {
        let opp = [
            2.0 * center[0] - second_point[0],
            2.0 * center[1] - second_point[1],
        ];
        let width = slot_width_from_point([opp, second_point], point_on_slot)?;
        let mut layout = SketchSlotPlacement::SlotCenter([center, second_point]).layout(width)?;
        layout.points.push(center);
        let (members, relations) = center_point_slot_graph(layout.members);
        let fields = straight_slot_driving_fields(
            [center, second_point],
            Distance([6, 4]),
            width,
            &layout.points,
        );
        Ok(slot_recipe(layout.points, members, relations, fields))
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
        let (members, relations) = shared_center_arc_slot_graph(ccw);
        let fields = curved_fields(center, endpoints, width, points[1]);
        Ok(slot_recipe(points, members, relations, fields))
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
        let frame = ArcSlotFrame::new(center, endpoints, width, ccw)?;
        if frame.inner <= crate::tolerances::DIRECTION_TOL {
            Ok(full_width_center_point_arc_slot(&frame, ccw))
        } else {
            standard_center_point_arc_slot(&frame, endpoints, ccw)
        }
    }
    /// Build a three-point arc slot with its construction center arc and 4 tangent constraints.
    pub fn three_point_arc_slot(
        center: [f64; 2],
        endpoints: [[f64; 2]; 2],
        width: f64,
        ccw: bool,
    ) -> Result<Self, SketchError> {
        let mut recipe = Self::arc_slot(center, endpoints, width, ccw)?;
        recipe.members.push(construction_arc(0, [5, 6], ccw));
        Ok(recipe)
    }
    /// Derive the width of an arc slot from a point on its boundary (twice its distance to the center arc).
    pub fn arc_slot_width_from_point(
        center: [f64; 2],
        endpoints: [[f64; 2]; 2],
        ccw: bool,
        point: [f64; 2],
    ) -> Result<f64, SketchError> {
        let (radius, end) = normalized_arc_end(center, endpoints)?;
        let nearest = arc_slot_nearest_distance(center, endpoints[0], end, radius, ccw, point);
        let width = 2.0 * nearest;
        if !width.is_finite() || width <= 0.0 {
            return Err(SketchError::Definition(format!(
                "arc slot width {width}: expected a point away from the center arc"
            )));
        }
        Ok(width)
    }
}

struct ArcSlotFrame {
    center: [f64; 2],
    start: [f64; 2],
    end_on_radius: [f64; 2],
    from_dir: [f64; 2],
    to_dir: [f64; 2],
    radius: f64,
    width: f64,
    inner: f64,
    start_angle: f64,
    sweep: f64,
}

impl ArcSlotFrame {
    fn new(
        center: [f64; 2],
        endpoints: [[f64; 2]; 2],
        width: f64,
        ccw: bool,
    ) -> Result<Self, SketchError> {
        let (radius, end_on_radius) = normalized_arc_end(center, endpoints)?;
        let inner = validated_arc_slot_inner_radius(radius, width)?;
        let start = endpoints[0];
        let (start_angle, sweep) = arc_angles(center, start, end_on_radius, ccw);
        Ok(Self::from_parts(
            (center, start, end_on_radius),
            (radius, width, inner),
            (start_angle, sweep),
        ))
    }

    fn from_parts(
        (center, start, end_on_radius): ([f64; 2], [f64; 2], [f64; 2]),
        (radius, width, inner): (f64, f64, f64),
        (start_angle, sweep): (f64, f64),
    ) -> Self {
        Self {
            center,
            start,
            end_on_radius,
            from_dir: unit_ray(center, start, radius),
            to_dir: unit_ray(center, end_on_radius, radius),
            radius,
            width,
            inner,
            start_angle,
            sweep,
        }
    }
}

fn validated_arc_slot_inner_radius(radius: f64, width: f64) -> Result<f64, SketchError> {
    let inner = radius - width / 2.0;
    if inner < -crate::tolerances::DIRECTION_TOL {
        return Err(SketchError::Definition(format!(
            "arc slot radius {radius}, width {width}: width exceeds twice the center arc radius"
        )));
    }
    Ok(inner)
}

fn unit_ray(center: [f64; 2], point: [f64; 2], radius: f64) -> [f64; 2] {
    [
        (point[0] - center[0]) / radius,
        (point[1] - center[1]) / radius,
    ]
}

fn normalized_arc_end(
    center: [f64; 2],
    endpoints: [[f64; 2]; 2],
) -> Result<(f64, [f64; 2]), SketchError> {
    let [start, raw_end] = endpoints;
    let (radius, end_dist) = (distance([center, start]), distance([center, raw_end]));
    if !radius.is_finite() || radius <= 0.0 || !end_dist.is_finite() || end_dist <= 0.0 {
        return Err(SketchError::Definition(format!(
            "arc slot center {center:?}, endpoints {endpoints:?}: expected positive finite radii"
        )));
    }
    let end = [
        center[0] + (raw_end[0] - center[0]) / end_dist * radius,
        center[1] + (raw_end[1] - center[1]) / end_dist * radius,
    ];
    Ok((radius, end))
}

fn arc_angles(center: [f64; 2], start: [f64; 2], end: [f64; 2], ccw: bool) -> (f64, f64) {
    let start_angle = (start[1] - center[1]).atan2(start[0] - center[0]);
    let end_angle = (end[1] - center[1]).atan2(end[0] - center[0]);
    let delta = if ccw {
        end_angle - start_angle
    } else {
        start_angle - end_angle
    };
    (start_angle, delta.rem_euclid(std::f64::consts::TAU))
}

fn arc_slot_nearest_distance(
    center: [f64; 2],
    start: [f64; 2],
    end: [f64; 2],
    radius: f64,
    ccw: bool,
    point: [f64; 2],
) -> f64 {
    let p_dist = distance([center, point]);
    if p_dist <= crate::tolerances::PARAMETRIC_TOL {
        return radius;
    }
    if within_arc_sweep(center, start, end, ccw, point) {
        (p_dist - radius).abs()
    } else {
        distance([point, start]).min(distance([point, end]))
    }
}

fn within_arc_sweep(
    center: [f64; 2],
    start: [f64; 2],
    end: [f64; 2],
    ccw: bool,
    point: [f64; 2],
) -> bool {
    let (from, sweep) = arc_angles(center, start, end, ccw);
    let angle = (point[1] - center[1]).atan2(point[0] - center[0]);
    let delta = if ccw { angle - from } else { from - angle };
    delta.rem_euclid(std::f64::consts::TAU) <= sweep
}

fn center_point_slot_graph(
    members: [SketchPathMember; 4],
) -> (Vec<SketchPlacementMember>, Vec<SketchPlacementRelation>) {
    let extra = [
        SketchPlacementRelation::Parallel([0, 2]),
        SketchPlacementRelation::Midpoint { point: 6, line: 4 },
    ];
    straight_slot_base(members, &extra)
}

fn shared_center_arc_slot_graph(
    ccw: bool,
) -> (Vec<SketchPlacementMember>, Vec<SketchPlacementRelation>) {
    // Go aa8297d1: one shared center removes the need for a concentric relation.
    let members = [
        arc(0, [1, 2], ccw),
        arc(6, [2, 3], ccw),
        arc(0, [3, 4], !ccw),
        arc(5, [4, 1], ccw),
    ]
    .map(boundary)
    .to_vec();
    let relations = [[0, 1], [0, 3], [2, 1], [2, 3]]
        .map(SketchPlacementRelation::CircularTangent)
        .to_vec();
    (members, relations)
}

fn construction_arc(center: usize, endpoints: [usize; 2], ccw: bool) -> SketchPlacementMember {
    SketchPlacementMember {
        centerline: false,
        geometry: SketchPlacementGeometry::Path(arc(center, endpoints, ccw)),
        construction: true,
    }
}

fn full_width_center_point_arc_slot(frame: &ArcSlotFrame, ccw: bool) -> SketchPlacementRecipe {
    let outer = frame.radius + frame.width / 2.0;
    let outer_start = offset_ray(frame.center, frame.from_dir, outer);
    let outer_end = offset_ray(frame.center, frame.to_dir, outer);
    let points = vec![
        frame.center,
        outer_start,
        outer_end,
        frame.start,
        frame.end_on_radius,
    ];
    let (members, relations) = full_width_arc_slot_graph(ccw);
    let fields = center_point_arc_fields(frame, 3, [outer_start, frame.center], 2);
    slot_recipe(points, members, relations, fields)
}

fn full_width_arc_slot_graph(
    ccw: bool,
) -> (Vec<SketchPlacementMember>, Vec<SketchPlacementRelation>) {
    let members = vec![
        boundary(arc(0, [1, 2], ccw)),
        boundary(arc(4, [2, 0], ccw)),
        boundary(arc(3, [0, 1], ccw)),
        construction_arc(0, [3, 4], ccw),
    ];
    let relations = [[0, 1], [0, 2]]
        .map(SketchPlacementRelation::CircularTangent)
        .to_vec();
    (members, relations)
}

fn offset_ray(center: [f64; 2], dir: [f64; 2], radius: f64) -> [f64; 2] {
    [center[0] + dir[0] * radius, center[1] + dir[1] * radius]
}

fn standard_center_point_arc_slot(
    frame: &ArcSlotFrame,
    endpoints: [[f64; 2]; 2],
    ccw: bool,
) -> Result<SketchPlacementRecipe, SketchError> {
    let layout = SketchSlotPlacement::Arc {
        center: frame.center,
        endpoints,
        counter_clockwise: ccw,
    }
    .layout(frame.width)?;
    let points: Vec<_> = [4, 0, 2, 3, 1, 7, 6]
        .map(|index| layout.points[index])
        .to_vec();
    let (mut members, relations) = shared_center_arc_slot_graph(ccw);
    members.push(construction_arc(0, [5, 6], ccw));
    let fields = center_point_arc_fields(frame, 4, [points[1], points[4]], 3);
    Ok(slot_recipe(points, members, relations, fields))
}

fn center_point_arc_fields(
    frame: &ArcSlotFrame,
    center_arc_idx: usize,
    width_span: [[f64; 2]; 2],
    width_arc_idx: usize,
) -> Vec<SketchPlacementField> {
    let radial = [frame.center, frame.start];
    let chord = [frame.start, frame.end_on_radius];
    vec![
        field("Radius", frame.radius, radial, Radius(center_arc_idx)),
        field("Start angle", frame.start_angle, radial, SteeringAngle),
        field("Sweep", frame.sweep, chord, ArcSweep(center_arc_idx)),
        field("Width", frame.width, width_span, Diameter(width_arc_idx)),
    ]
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
    let (dx, dy) = (last[0] - first[0], last[1] - first[1]);
    let len_sq = dx * dx + dy * dy;
    if !len_sq.is_finite() || len_sq <= 0.0 {
        return Err(SketchError::Definition(format!(
            "slot centers {centers:?}: expected distinct finite centers"
        )));
    }
    let t = (((point[0] - first[0]) * dx + (point[1] - first[1]) * dy) / len_sq).clamp(0.0, 1.0);
    let width = 2.0 * (point[0] - (first[0] + t * dx)).hypot(point[1] - (first[1] + t * dy));
    if !width.is_finite() || width <= 0.0 {
        return Err(SketchError::Definition(format!(
            "slot width {width}: expected a point away from the centerline"
        )));
    }
    Ok(width)
}
