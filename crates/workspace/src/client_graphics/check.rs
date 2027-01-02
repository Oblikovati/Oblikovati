// SPDX-License-Identifier: GPL-2.0-only
//! Refuse the graphics that cannot be drawn as the client asks, before the store takes them.

use super::{colors::check_mapper, shapes::item_count};
use oblikovati_api::{
    types::{
        FRONT_FACING_AND_PIXEL_SCALING_BEHAVIOR, GRAPHICS_COLOR_OVERALL, GRAPHICS_COLOR_PER_ITEM,
        GRAPHICS_COLOR_PER_VERTEX, SCREEN_SPACE,
    },
    wire::{GraphicsNode, GraphicsPrimitive},
};
use std::collections::BTreeSet;

const GEOMETRY_KINDS: [&str; 6] = [
    "lines",
    "lineStrip",
    "points",
    "triangles",
    "triangleStrip",
    "triangleFan",
];
const LINE_TYPES: [&str; 4] = ["", "continuous", "dashed", "dotted"];
const POINT_STYLES: [&str; 6] = ["", "circle", "cross", "dot", "plus", "square"];

type KnownMapper<'a> = &'a dyn Fn(&str) -> bool;

pub(super) fn check_nodes(nodes: &[GraphicsNode], known: KnownMapper<'_>) -> Result<(), String> {
    let mut names = BTreeSet::new();
    for (index, node) in nodes.iter().enumerate() {
        let named = |cause: String| format!("nodes[{index}] {:?}: {cause}", node.id);
        if !node.id.is_empty() && !names.insert(&node.id) {
            return Err(named("expected a different id for each node".into()));
        }
        check_node(node, known).map_err(named)?;
    }
    Ok(())
}

fn check_node(node: &GraphicsNode, known: KnownMapper<'_>) -> Result<(), String> {
    check_transform(node.transform.as_deref().unwrap_or_default())?;
    check_opacity(node.opacity)?;
    if !node.component_key.is_empty() {
        return Err(format!(
            "componentKey {:?} is not supported yet: expected graphics in document coordinates",
            node.component_key
        ));
    }
    let primitives = node.primitives.iter().flatten();
    for (index, primitive) in primitives.enumerate() {
        check_primitive(primitive, known)
            .map_err(|cause| format!("primitives[{index}] {:?}: {cause}", primitive.kind))?;
    }
    Ok(())
}

/// An empty matrix is the identity.
pub(super) fn check_transform(cells: &[f64]) -> Result<(), String> {
    if cells.is_empty() {
        return Ok(());
    }
    if cells.len() != 16 || cells.iter().any(|cell| !cell.is_finite()) {
        return Err(format!(
            "transform with {} cells: expected 16 finite cells, row by row",
            cells.len()
        ));
    }
    if cells[12..] != [0.0, 0.0, 0.0, 1.0] {
        return Err(format!(
            "transform with the last row {:?}: expected [0, 0, 0, 1]",
            &cells[12..]
        ));
    }
    Ok(())
}

fn check_opacity(opacity: f32) -> Result<(), String> {
    if (0.0..=1.0).contains(&opacity) {
        return Ok(());
    }
    Err(format!("opacity {opacity}: expected 0 to 1"))
}

fn check_primitive(primitive: &GraphicsPrimitive, known: KnownMapper<'_>) -> Result<(), String> {
    check_opacity(primitive.opacity)?;
    check_styles(primitive)?;
    check_colors(primitive.color.as_deref().unwrap_or_default(), &[0, 1])?;
    check_primitive_mapper(primitive, known)?;
    match primitive.kind.as_str() {
        "text" => check_text(primitive),
        "surface" | "curve" => check_body_key(primitive),
        "image" => Err("not supported yet: the view draws no image".into()),
        kind if GEOMETRY_KINDS.contains(&kind) => check_geometry(primitive),
        _ => Err(format!(
            "expected one of {GEOMETRY_KINDS:?}, \"text\", \"surface\", or \"curve\""
        )),
    }
}

fn check_primitive_mapper(
    primitive: &GraphicsPrimitive,
    known: KnownMapper<'_>,
) -> Result<(), String> {
    if let Some(mapper) = &primitive.color_mapper {
        check_mapper(mapper)?;
    }
    if !primitive.mapper_name.is_empty() && !known(&primitive.mapper_name) {
        return Err(format!(
            "mapperName {:?}: expected a registered or built-in color mapper",
            primitive.mapper_name
        ));
    }
    Ok(())
}

fn check_styles(primitive: &GraphicsPrimitive) -> Result<(), String> {
    check_choice("lineType", &primitive.line_type, &LINE_TYPES)?;
    check_choice("pointStyle", &primitive.point_style, &POINT_STYLES)?;
    check_style_sizes(primitive)?;
    let space = &primitive.line_space;
    if space.0 != 0 && *space != SCREEN_SPACE {
        return Err(format!(
            "lineSpace {} is not supported yet: expected screen space {}",
            space.0, SCREEN_SPACE.0
        ));
    }
    if primitive.texture_coords.iter().flatten().next().is_some() {
        return Err("textureCoords are not supported yet: the view draws no image".into());
    }
    Ok(())
}

fn check_style_sizes(primitive: &GraphicsPrimitive) -> Result<(), String> {
    for (name, size) in [
        ("lineWeight", primitive.line_weight),
        ("pointSize", primitive.point_size),
        ("fontSize", primitive.font_size),
    ] {
        if !size.is_finite() || size < 0.0 {
            return Err(format!("{name} {size}: expected 0 or a positive size"));
        }
    }
    Ok(())
}

fn check_choice(name: &str, value: &str, known: &[&str]) -> Result<(), String> {
    if known.contains(&value) {
        return Ok(());
    }
    Err(format!("{name} {value:?}: expected one of {known:?}"))
}

/// `counts` are the permitted numbers of colors.
fn check_colors(cells: &[f32], counts: &[usize]) -> Result<(), String> {
    let count = cells.len() / 4;
    if !cells.len().is_multiple_of(4) || !counts.contains(&count) {
        return Err(format!(
            "{} color cells: expected 4 for each color and {counts:?} colors",
            cells.len()
        ));
    }
    match cells.iter().find(|cell| !(0.0..=1.0).contains(*cell)) {
        Some(cell) => Err(format!("color cell {cell}: expected 0 to 1")),
        None => Ok(()),
    }
}

/// A label always faces the person and has a size in pixels.
fn check_text(primitive: &GraphicsPrimitive) -> Result<(), String> {
    let behavior = &primitive.behavior;
    if behavior.0 != 0 && *behavior != FRONT_FACING_AND_PIXEL_SCALING_BEHAVIOR {
        return Err(format!(
            "behavior {} is not supported yet: expected {}, a label that faces the view with a size in pixels",
            behavior.0, FRONT_FACING_AND_PIXEL_SCALING_BEHAVIOR.0
        ));
    }
    let anchor = primitive.anchor.as_deref().unwrap_or_default();
    if anchor.len() == 3 && anchor.iter().all(|cell| cell.is_finite()) {
        return Ok(());
    }
    Err(format!("anchor {anchor:?}: expected 3 finite coordinates"))
}

fn check_body_key(primitive: &GraphicsPrimitive) -> Result<(), String> {
    if primitive.transient_key != 0 {
        return Err(format!(
            "transientKey {} is not supported yet: expected a bodyKey",
            primitive.transient_key
        ));
    }
    if primitive.body_key.is_empty() {
        return Err("bodyKey \"\": expected the reference key of a part of the model".into());
    }
    Ok(())
}

fn check_geometry(primitive: &GraphicsPrimitive) -> Result<(), String> {
    let vertices = check_coordinates(primitive.coordinates.as_deref().unwrap_or_default())?;
    let indices = primitive.indices.as_deref().unwrap_or_default();
    if let Some(index) = indices.iter().find(|i| {
        usize::try_from(**i).is_err_and(|_| true)
            || usize::try_from(**i).is_ok_and(|i| i >= vertices)
    }) {
        return Err(format!(
            "index {index}: expected 0 to {vertices}, exclusive"
        ));
    }
    check_list_length(primitive.kind.as_str(), indices.len(), vertices)?;
    check_normals(primitive, vertices)?;
    check_scalars(primitive.scalars.as_deref().unwrap_or_default(), vertices)?;
    check_vertex_colors(primitive, vertices)
}

fn check_coordinates(cells: &[f64]) -> Result<usize, String> {
    if !cells.len().is_multiple_of(3) || cells.iter().any(|cell| !cell.is_finite()) {
        return Err(format!(
            "{} coordinates: expected 3 finite numbers for each vertex",
            cells.len()
        ));
    }
    Ok(cells.len() / 3)
}

fn check_list_length(kind: &str, indices: usize, vertices: usize) -> Result<(), String> {
    let corners = match kind {
        "lines" => 2,
        "triangles" => 3,
        _ => return Ok(()),
    };
    let used = if indices == 0 { vertices } else { indices };
    if used.is_multiple_of(corners) {
        return Ok(());
    }
    Err(format!("{used} corners: expected a multiple of {corners}"))
}

fn check_normals(primitive: &GraphicsPrimitive, vertices: usize) -> Result<(), String> {
    let cells = primitive.normals.as_deref().unwrap_or_default().len();
    // One normal is for all vertices.
    if [0, 3, vertices * 3].contains(&cells) {
        return Ok(());
    }
    Err(format!(
        "{cells} normal cells: expected 3, or 3 for each of the {vertices} vertices"
    ))
}

pub(super) fn check_scalars(scalars: &[f64], vertices: usize) -> Result<(), String> {
    let finite = scalars.iter().all(|value| value.is_finite());
    if finite && [0, vertices].contains(&scalars.len()) {
        return Ok(());
    }
    Err(format!(
        "{} scalars: expected one finite number for each of the {vertices} vertices",
        scalars.len()
    ))
}

fn check_vertex_colors(primitive: &GraphicsPrimitive, vertices: usize) -> Result<(), String> {
    let colors = primitive.colors.as_deref().unwrap_or_default();
    let binding = primitive.color_binding.as_str();
    if binding == GRAPHICS_COLOR_OVERALL.0 {
        return check_colors(colors, &[0, 1, vertices]);
    }
    if binding == GRAPHICS_COLOR_PER_ITEM.0 {
        return check_colors(colors, &[0, item_count(primitive)]);
    }
    if binding.is_empty() || binding == GRAPHICS_COLOR_PER_VERTEX.0 {
        return check_colors(colors, &[0, vertices]);
    }
    Err(format!(
        "colorBinding {binding:?}: expected \"overall\", \"perVertex\", or \"perItem\""
    ))
}
