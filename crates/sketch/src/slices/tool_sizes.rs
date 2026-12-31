// SPDX-License-Identifier: GPL-2.0-only

//! The dimensions that keep the sizes that the user typed while a tool was drawing (#4308).
//!
//! The shape says which of its points and curves each size measures. Thus the preview, the typed
//! value, and the new dimension use the same definition.

use super::{
    SketchToolKind,
    chamfer_shape::{CREATE_DIMENSIONS, used_text},
    tool_cartesian::distance_sizes,
    tool_fields::{CENTER_ARC_SIZE, fields_for},
    tool_recipe::{SketchToolRecipe, TANGENT_ARC, typed_parts},
    tool_steps::aimed_share,
    transform_stage::is_on,
};
use crate::sketch::{
    PlacedShape, PlanarConstraint, Sketch2D, SketchEntityId, SketchPlacementBinding,
    SketchPlacementRecipe,
};
use oblikovati_api::{types::*, wire::AddDimensionArgs};
use oblikovati_foundation::Dimension;
use std::collections::BTreeMap;

/// The typed sizes of `shape`, as dimensions of the entities that it became.
pub(super) fn typed_sizes(
    recipe: &SketchToolRecipe,
    shape: &SketchPlacementRecipe,
    placed: &PlacedShape,
) -> Vec<AddDimensionArgs> {
    use SketchToolKind as K;
    let mut distances = distance_sizes(recipe, shape, placed);
    if matches!(recipe.kind, K::Line | K::Centerline) {
        distances.extend(line_sizes(recipe, placed));
        return distances;
    }
    let sizes = ["primary", "angle", CENTER_ARC_SIZE, "secondary"]
        .into_iter()
        .filter_map(|id| {
            let typed = typed(recipe, id)?;
            size_of(recipe, id, shape, placed, typed)
        });
    distances.into_iter().chain(sizes).collect()
}

/// Driving dimensions generated automatically on modification commits (Fillet radius, Chamfer
/// distances / angle).
pub(super) fn modification_dimensions(
    recipe: &SketchToolRecipe,
    sketch: &Sketch2D,
    made: &[SketchEntityId],
) -> Vec<AddDimensionArgs> {
    match recipe.kind {
        SketchToolKind::Fillet => fillet_radius(recipe, sketch, made),
        SketchToolKind::Chamfer if is_on(recipe, CREATE_DIMENSIONS) => {
            chamfer_dimensions(recipe, sketch, made)
        }
        _ => Vec::new(),
    }
}

/// The radius of a new fillet arc. The arc needs it also when the user keeps the default value,
/// because no other relation sets the size of the arc.
fn fillet_radius(
    recipe: &SketchToolRecipe,
    sketch: &Sketch2D,
    made: &[SketchEntityId],
) -> Vec<AddDimensionArgs> {
    let radius = recipe.text("primary");
    made.iter()
        .filter(|&&arc| !has_equal_radius(sketch, arc))
        .map(|arc| dimension(&DIM_CONSTRAINT_RADIUS, &[*arc], "", radius))
        .collect()
}

/// Distance and angle dimensions for a committed chamfer bevel line.
fn chamfer_dimensions(
    recipe: &SketchToolRecipe,
    sketch: &Sketch2D,
    made: &[SketchEntityId],
) -> Vec<AddDimensionArgs> {
    let Some(&bevel) = made.first() else {
        return Vec::new();
    };
    let Ok(line) = sketch.line(bevel) else {
        return Vec::new();
    };
    let [p0, p1] = line.endpoints;
    let corners = chamfer_corner_pairs(sketch, bevel, [p0, p1]);
    build_chamfer_dims(recipe, bevel, [p0, p1], corners)
}

fn build_chamfer_dims(
    recipe: &SketchToolRecipe,
    bevel: SketchEntityId,
    [p0, p1]: [SketchEntityId; 2],
    corners: [Option<(SketchEntityId, SketchEntityId)>; 2],
) -> Vec<AddDimensionArgs> {
    let primary = recipe.text("primary");
    let mut dims = Vec::new();
    if let Some((c0, line0)) = corners[0] {
        dims.push(chamfer_dist(c0, p0, primary));
        let angle = used_text(recipe, "angle");
        if !angle.is_empty() {
            dims.push(dimension(&DIM_CONSTRAINT_ANGLE, &[line0, bevel], "", angle));
            return dims;
        }
    }
    dims.extend(second_chamfer_dim(recipe, p1, corners[1], primary));
    dims
}

fn second_chamfer_dim(
    recipe: &SketchToolRecipe,
    p1: SketchEntityId,
    corner: Option<(SketchEntityId, SketchEntityId)>,
    primary: &str,
) -> Option<AddDimensionArgs> {
    let (c1, _) = corner?;
    let second = used_text(recipe, "secondary");
    let expr = if second.is_empty() { primary } else { second };
    Some(chamfer_dist(c1, p1, expr))
}

fn chamfer_dist(a: SketchEntityId, b: SketchEntityId, expr: &str) -> AddDimensionArgs {
    dimension(&DIM_CONSTRAINT_DISTANCE, &[a, b], "aligned", expr)
}

fn chamfer_corner_pairs(
    sketch: &Sketch2D,
    bevel: SketchEntityId,
    [p0, p1]: [SketchEntityId; 2],
) -> [Option<(SketchEntityId, SketchEntityId)>; 2] {
    let mut pairs = [None; 2];
    for rel in sketch.relations_owned_by(bevel) {
        if let PlanarConstraint::PointOnLine { point, line } = *rel
            && let Ok(host) = sketch.line(line)
        {
            if pairs[0].is_none() && host.endpoints.contains(&p0) {
                pairs[0] = Some((point, line));
            } else if pairs[1].is_none() && host.endpoints.contains(&p1) {
                pairs[1] = Some((point, line));
            }
        }
    }
    pairs
}

fn has_equal_radius(sketch: &Sketch2D, arc: SketchEntityId) -> bool {
    sketch.constraints().iter().any(|c| {
        matches!(
            c.relation,
            PlanarConstraint::EqualRadius { curves: [_, b] } if b == arc
        )
    })
}

/// A field that still has its default value is not a size that the user typed.
fn typed<'a>(recipe: &'a SketchToolRecipe, id: &str) -> Option<&'a str> {
    let field = fields_for(recipe.kind)
        .iter()
        .find(|field| field.id == id)?;
    let text = recipe.text(id);
    let is_size = matches!(field.dimension, Dimension::Length | Dimension::Angle);
    (is_size && text != field.default).then_some(text)
}

/// The typed length and the typed angle of each line.
fn line_sizes(recipe: &SketchToolRecipe, placed: &PlacedShape) -> Vec<AddDimensionArgs> {
    let arcs = recipe
        .points
        .iter()
        .filter(|e| e.starts_with(TANGENT_ARC))
        .count();
    let corners = placed.points.len() - arcs;
    let mut sizes = collected_line_sizes(recipe);
    if corners == recipe.points.len() {
        let last = sizes.entry(corners - 2).or_default();
        *last = [
            typed(recipe, "primary").or(last[0]),
            typed(recipe, "angle").or(last[1]),
        ];
    }
    sizes
        .into_iter()
        .flat_map(|(l, p)| line_dimensions(placed, corners, l, p))
        .collect()
}

fn collected_line_sizes(recipe: &SketchToolRecipe) -> BTreeMap<usize, [Option<&str>; 2]> {
    recipe
        .points
        .iter()
        .enumerate()
        .skip(1)
        .map(|(end, raw)| (end - 1, typed_parts(raw).1))
        .collect()
}

fn line_dimensions(
    placed: &PlacedShape,
    corners: usize,
    line: usize,
    [length, angle]: [Option<&str>; 2],
) -> impl Iterator<Item = AddDimensionArgs> {
    let ends = [placed.points[line], placed.points[(line + 1) % corners]];
    let length = length.map(|typed| dimension(&DIM_CONSTRAINT_DISTANCE, &ends, "aligned", typed));
    let along = [placed.members[line]];
    let angle = angle.map(|typed| dimension(&DIM_CONSTRAINT_ANGLE, &along, "", typed));
    length.into_iter().chain(angle)
}

fn size_of(
    recipe: &SketchToolRecipe,
    id: &str,
    shape: &SketchPlacementRecipe,
    placed: &PlacedShape,
    typed: &str,
) -> Option<AddDimensionArgs> {
    if let Some(special) = special_size_of(recipe, id, placed, typed) {
        return Some(special);
    }
    let field = shape
        .fields
        .iter()
        .find(|f| f.label == size_label(recipe.kind, id))?;
    let measured = normalize_size_binding(recipe.kind, field.binding);
    bound_dimension(measured, placed, typed)
}

fn special_size_of(
    recipe: &SketchToolRecipe,
    id: &str,
    placed: &PlacedShape,
    typed: &str,
) -> Option<AddDimensionArgs> {
    use SketchToolKind as K;
    let minor = &DIM_CONSTRAINT_ELLIPSE_MINOR_RADIUS;
    match (recipe.kind, id) {
        (K::Ellipse, "secondary") => Some(curve_dim(minor, placed, 0, typed)),
        (K::ThreePointArc, "primary") => Some(point_pair_dim(placed, [1, 2], "aligned", typed)),
        (K::CenterPointArc, _) => center_arc_size(id, placed, typed),
        (K::ArcSlot | K::SlotCenterPointArc, _) => arc_slot_size(recipe.kind, id, placed, typed),
        (K::Polygon, "primary") if recipe.circumscribed => {
            let entities = [*placed.points.last()?, placed.members[0]];
            Some(dimension(&DIM_CONSTRAINT_OFFSET, &entities, "", typed))
        }
        _ => None,
    }
}

fn center_arc_size(id: &str, placed: &PlacedShape, typed: &str) -> Option<AddDimensionArgs> {
    match id {
        "primary" => Some(curve_dim(&DIM_CONSTRAINT_RADIUS, placed, 0, typed)),
        "secondary" => Some(sweep_dim(placed, [0, 1, 2], typed)),
        _ => None,
    }
}

/// The angle between two ends of an arc about its center; `points` has the center first.
fn sweep_dim(placed: &PlacedShape, points: [usize; 3], typed: &str) -> AddDimensionArgs {
    let points = points.map(|index| placed.points[index]);
    dimension(&DIM_CONSTRAINT_THREE_POINT_ANGLE, &points, "", typed)
}

/// The sizes of the center arc, which is the last curve of the slot and has the last two points as
/// its ends. The width has its own binding.
fn arc_slot_size(
    kind: SketchToolKind,
    id: &str,
    placed: &PlacedShape,
    typed: &str,
) -> Option<AddDimensionArgs> {
    let (arc, end) = (placed.members.len() - 1, placed.points.len() - 1);
    let radius = || curve_dim(&DIM_CONSTRAINT_RADIUS, placed, arc, typed);
    match (kind, id) {
        (SketchToolKind::ArcSlot, "primary") => {
            Some(point_pair_dim(placed, [end - 1, end], "aligned", typed))
        }
        (SketchToolKind::ArcSlot, CENTER_ARC_SIZE) | (_, "primary") => Some(radius()),
        (_, CENTER_ARC_SIZE) => Some(sweep_dim(placed, [0, end - 1, end], typed)),
        _ => None,
    }
}

fn normalize_size_binding(
    kind: SketchToolKind,
    binding: SketchPlacementBinding,
) -> SketchPlacementBinding {
    match (kind, binding) {
        (SketchToolKind::Circle | SketchToolKind::Polygon, SketchPlacementBinding::Diameter(c)) => {
            SketchPlacementBinding::Radius(c)
        }
        (_, other) => other,
    }
}

fn size_label(kind: SketchToolKind, id: &str) -> &'static str {
    use SketchToolKind as K;
    match (kind, id) {
        (K::Circle | K::Polygon, _) => "Diameter",
        (K::Ellipse, _) => "Major",
        (K::ThreePointArc, "secondary") => "Radius",
        (_, "angle") => "Angle",
        (kind, "primary") if aimed_share(kind).is_some() => "Length",
        (K::Rectangle | K::CenterRectangle, "secondary") => "Height",
        _ => "Width",
    }
}

fn bound_dimension(
    binding: SketchPlacementBinding,
    placed: &PlacedShape,
    typed: &str,
) -> Option<AddDimensionArgs> {
    use SketchPlacementBinding as B;
    match binding {
        B::Distance(pair) => Some(point_pair_dim(placed, pair, "aligned", typed)),
        B::HorizontalDistance(pair) => Some(point_pair_dim(placed, pair, "horizontal", typed)),
        B::VerticalDistance(pair) => Some(point_pair_dim(placed, pair, "vertical", typed)),
        B::Radius(m) => Some(curve_dim(&DIM_CONSTRAINT_RADIUS, placed, m, typed)),
        B::Diameter(m) => Some(curve_dim(&DIM_CONSTRAINT_DIAMETER, placed, m, typed)),
        B::EllipseRadius(m) => Some(curve_dim(&DIM_CONSTRAINT_ELLIPSE_RADIUS, placed, m, typed)),
        B::LineAngle(m) => Some(curve_dim(&DIM_CONSTRAINT_ANGLE, placed, m, typed)),
        B::SteeringAngle | B::SteeringLength | B::ArcSweep(_) => None,
    }
}

fn point_pair_dim(
    placed: &PlacedShape,
    pair: [usize; 2],
    orientation: &str,
    typed: &str,
) -> AddDimensionArgs {
    dimension(
        &DIM_CONSTRAINT_DISTANCE,
        &pair.map(|i| placed.points[i]),
        orientation,
        typed,
    )
}

fn curve_dim(
    kind: &DimensionConstraintKind,
    placed: &PlacedShape,
    member: usize,
    typed: &str,
) -> AddDimensionArgs {
    dimension(kind, &[placed.members[member]], "", typed)
}

pub(super) fn dimension(
    kind: &DimensionConstraintKind,
    entities: &[SketchEntityId],
    orientation: &str,
    expression: &str,
) -> AddDimensionArgs {
    AddDimensionArgs {
        kind: kind.0.clone().into_owned(),
        entities: Some(entities.iter().map(|id| id.0).collect()),
        orientation: orientation.into(),
        expression: expression.into(),
        ..Default::default()
    }
}
