// SPDX-License-Identifier: GPL-2.0-only
use super::fields::{distance, field};
use super::*;
use crate::sketch::SketchRectangleSeed;
use SketchPlacementBinding::{Distance, HorizontalDistance, LineAngle, VerticalDistance};
impl SketchPlacementRecipe {
    /// Build the two-corner constrained rectangle; example: `SketchPlacementRecipe::rectangle([[0.,0.],[10.,8.]])?`.
    pub fn rectangle([a, c]: [[f64; 2]; 2]) -> Result<Self, SketchError> {
        axis_rectangle(SketchRectangleSeed::Corners([a, c]).vertices()?.to_vec())
    }
    /// Keep the centre on a construction diagonal; example: `SketchPlacementRecipe::center_rectangle([0.,0.],[5.,4.])?`.
    pub fn center_rectangle(center: [f64; 2], corner: [f64; 2]) -> Result<Self, SketchError> {
        let points = SketchRectangleSeed::DirectedCenter([center, corner]).vertices()?;
        let mut recipe = axis_rectangle(points.to_vec())?;
        recipe.points.push(center);
        recipe.members.extend(construction_diagonals());
        recipe
            .relations
            .push(SketchPlacementRelation::Midpoint { point: 4, line: 4 });
        Ok(recipe)
    }
    /// Offset a base by the third point's perpendicular depth; example: `SketchPlacementRecipe::three_point_rectangle([[0.,0.],[10.,0.]],[3.,8.])?`.
    pub fn three_point_rectangle(
        base: [[f64; 2]; 2],
        height: [f64; 2],
    ) -> Result<Self, SketchError> {
        let [a, b, c, d] =
            SketchRectangleSeed::ThreePoints([base[0], base[1], height]).vertices()?;
        let delta = [b[0] - a[0], b[1] - a[1]];
        oriented_rectangle(
            vec![a, b, c, d],
            super::geometry::chain_members(4, true),
            base,
            [b, c],
            delta,
        )
    }
    /// A rectangle from its center, the middle of one side and a third point setting its width,
    /// with construction diagonals crossing at the center.
    /// Example: `SketchPlacementRecipe::three_point_center_rectangle([center, side], third)`.
    pub fn three_point_center_rectangle(
        [center, side]: [[f64; 2]; 2],
        third: [f64; 2],
    ) -> Result<Self, SketchError> {
        let half = [side[0] - center[0], side[1] - center[1]];
        let start = [center[0] - half[0], center[1] - half[1]];
        let [_, _, far, _] = SketchRectangleSeed::ThreePoints([start, side, third]).vertices()?;
        let depth = [far[0] - side[0], far[1] - side[1]];
        let vertices = centered_rect_vertices(center, half, depth);
        let mut members = super::geometry::chain_members(4, true);
        members.extend(construction_diagonals());
        oriented_rectangle(
            vertices.to_vec(),
            members,
            [vertices[0], vertices[1]],
            [vertices[1], vertices[2]],
            half,
        )
    }
}
fn construction_diagonals() -> [SketchPlacementMember; 2] {
    [[0, 2], [1, 3]].map(|points| SketchPlacementMember {
        centerline: false,
        geometry: SketchPlacementGeometry::Path(SketchPathMember::Line(points)),
        construction: true,
    })
}
fn centered_rect_vertices(center: [f64; 2], half: [f64; 2], depth: [f64; 2]) -> [[f64; 2]; 4] {
    [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)].map(|(along, across)| {
        [
            center[0] + along * half[0] + across * depth[0],
            center[1] + along * half[1] + across * depth[1],
        ]
    })
}
fn oriented_rectangle(
    points: Vec<[f64; 2]>,
    members: Vec<SketchPlacementMember>,
    length_span: [[f64; 2]; 2],
    width_span: [[f64; 2]; 2],
    axis: [f64; 2],
) -> Result<SketchPlacementRecipe, SketchError> {
    // Go aa8297d1 (#2014): the fourth perpendicular relation is redundant in a closed loop.
    let relations = [[0, 1], [1, 2], [2, 3]]
        .map(SketchPlacementRelation::Perpendicular)
        .to_vec();
    let fields = oriented_rectangle_fields(length_span, width_span, axis);
    checked_rectangle(build_rectangle_recipe(points, members, relations, fields))
}

fn build_rectangle_recipe(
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

fn oriented_rectangle_fields(
    length_span: [[f64; 2]; 2],
    width_span: [[f64; 2]; 2],
    axis: [f64; 2],
) -> Vec<SketchPlacementField> {
    vec![
        field(
            "Length",
            distance(length_span),
            length_span,
            Distance([0, 1]),
        ),
        field("Angle", axis[1].atan2(axis[0]), length_span, LineAngle(0)),
        field("Width", distance(width_span), width_span, Distance([1, 2])),
    ]
}
fn axis_rectangle(points: Vec<[f64; 2]>) -> Result<SketchPlacementRecipe, SketchError> {
    use SketchPlacementRelation::{LineHorizontal, Parallel, Perpendicular};
    let fields = axis_rectangle_fields([points[0], points[1], points[2]]);
    // The marks beside the edges are Parallel (constraint-glyph-hover, #4430). One horizontal edge
    // and one right angle give the direction of the other three.
    let relations = vec![
        LineHorizontal(0),
        Perpendicular([0, 1]),
        Parallel([0, 2]),
        Parallel([1, 3]),
    ];
    checked_rectangle(SketchPlacementRecipe {
        picked_points: Default::default(),
        circular_checks: Vec::new(),
        points,
        members: super::geometry::chain_members(4, true),
        relations,
        fields,
    })
}
fn axis_rectangle_fields([a, b, c]: [[f64; 2]; 3]) -> Vec<SketchPlacementField> {
    vec![
        field(
            "Width",
            (c[0] - a[0]).abs(),
            [a, b],
            HorizontalDistance([0, 1]),
        ),
        field(
            "Height",
            (c[1] - a[1]).abs(),
            [b, c],
            VerticalDistance([1, 2]),
        ),
    ]
}
fn checked_rectangle(recipe: SketchPlacementRecipe) -> Result<SketchPlacementRecipe, SketchError> {
    recipe.validate()?;
    for i in 0..4 {
        let edge = [recipe.points[i], recipe.points[(i + 1) % 4]];
        let length = distance(edge);
        if !length.is_finite() || length == 0. {
            return Err(SketchError::Definition(format!(
                "rectangle edge {edge:?}: expected a finite nonzero length"
            )));
        }
    }
    Ok(recipe)
}
