// SPDX-License-Identifier: GPL-2.0-only

//! The dimensions that keep the sizes that the user typed while a tool was drawing (#4308).
//!
//! The shape says which of its points and curves each size measures. Thus the preview, the typed
//! value, and the new dimension use the same definition.

use super::{
    SketchToolKind,
    tool_fields::fields_for,
    tool_recipe::{SketchToolRecipe, TANGENT_ARC, typed_parts},
    tool_steps::aimed_share,
};
use crate::sketch::{PlacedShape, SketchEntityId, SketchPlacementBinding, SketchPlacementRecipe};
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
    if matches!(recipe.kind, K::Line | K::Centerline) {
        return line_sizes(recipe, placed);
    }
    let sizes = ["primary", "angle", "secondary"]
        .into_iter()
        .filter_map(|id| {
            let typed = typed(recipe, id)?;
            size_of(recipe.kind, id, shape, placed, typed)
        });
    sizes.collect()
}

/// The radius of a new fillet arc. The arc needs it also when the user keeps the default value,
/// because no other relation sets the size of the arc.
pub(super) fn fillet_radius(
    recipe: &SketchToolRecipe,
    made: &[SketchEntityId],
) -> Vec<AddDimensionArgs> {
    if recipe.kind != SketchToolKind::Fillet {
        return Vec::new();
    }
    let radius = recipe.text("primary");
    let arcs = made.iter();
    arcs.map(|arc| dimension(&DIM_CONSTRAINT_RADIUS, &[*arc], "", radius))
        .collect()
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
        .filter(|end| end.starts_with(TANGENT_ARC))
        .count();
    let corners = placed.points.len() - arcs;
    let ends = recipe.points.iter().enumerate().skip(1);
    let mut sizes: BTreeMap<usize, [Option<&str>; 2]> = ends
        .map(|(end, raw)| (end - 1, typed_parts(raw).1))
        .collect();
    if corners == recipe.points.len() {
        let last = sizes.entry(corners - 2).or_default();
        *last = [
            typed(recipe, "primary").or(last[0]),
            typed(recipe, "angle").or(last[1]),
        ];
    }
    sizes
        .into_iter()
        .flat_map(|(line, pair)| line_dimensions(placed, corners, line, pair))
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
    kind: SketchToolKind,
    id: &str,
    shape: &SketchPlacementRecipe,
    placed: &PlacedShape,
    typed: &str,
) -> Option<AddDimensionArgs> {
    use SketchToolKind as K;
    if kind == K::Ellipse && id == "secondary" {
        return Some(dimension(
            &DIM_CONSTRAINT_ELLIPSE_MINOR_RADIUS,
            &[placed.members[0]],
            "",
            typed,
        ));
    }
    if kind == K::ThreePointArc && id == "primary" {
        return bound_dimension(SketchPlacementBinding::Distance([1, 2]), placed, typed);
    }
    let label = size_label(kind, id);
    let field = shape.fields.iter().find(|field| field.label == label)?;
    let measured = match (kind, field.binding) {
        (K::Circle | K::Polygon, SketchPlacementBinding::Diameter(curve)) => {
            SketchPlacementBinding::Radius(curve)
        }
        (_, binding) => binding,
    };
    bound_dimension(measured, placed, typed)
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
    let dist = |pair: [usize; 2], orient| {
        dimension(
            &DIM_CONSTRAINT_DISTANCE,
            &pair.map(|p| placed.points[p]),
            orient,
            typed,
        )
    };
    let curve = |kind, member: usize| dimension(kind, &[placed.members[member]], "", typed);
    Some(match binding {
        B::Distance(pair) => dist(pair, "aligned"),
        B::HorizontalDistance(pair) => dist(pair, "horizontal"),
        B::VerticalDistance(pair) => dist(pair, "vertical"),
        B::Radius(member) => curve(&DIM_CONSTRAINT_RADIUS, member),
        B::Diameter(member) => curve(&DIM_CONSTRAINT_DIAMETER, member),
        B::EllipseRadius(member) => curve(&DIM_CONSTRAINT_ELLIPSE_RADIUS, member),
        B::LineAngle(member) => curve(&DIM_CONSTRAINT_ANGLE, member),
        B::SteeringAngle | B::SteeringLength | B::ArcSweep(_) => return None,
    })
}

fn dimension(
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
