// SPDX-License-Identifier: GPL-2.0-only
//! Which vertices make each triangle, line segment, or point of a primitive.

use oblikovati_api::wire::GraphicsPrimitive;

/// The vertices in the order of the indices. Without indices, each vertex comes one time.
pub(super) fn corner_order(primitive: &GraphicsPrimitive) -> Vec<usize> {
    let indices = primitive.indices.as_deref().unwrap_or_default();
    if indices.is_empty() {
        let cells = primitive.coordinates.as_deref().unwrap_or_default();
        return (0..cells.len() / 3).collect();
    }
    // The store refused each index that is not a vertex.
    let indices = indices.iter();
    indices
        .filter_map(|index| usize::try_from(*index).ok())
        .collect()
}

pub(super) fn triangles(primitive: &GraphicsPrimitive) -> Vec<[usize; 3]> {
    let order = corner_order(primitive);
    match primitive.kind.as_str() {
        "triangleStrip" => strip(&order),
        "triangleFan" => {
            let pairs = order.windows(2).skip(1);
            pairs.map(|pair| [order[0], pair[0], pair[1]]).collect()
        }
        _ => order.as_chunks::<3>().0.to_vec(),
    }
}

/// Each second triangle of a strip changes its direction, so that all have the same front side.
fn strip(order: &[usize]) -> Vec<[usize; 3]> {
    let triples = order.windows(3).enumerate();
    triples
        .map(|(index, corners)| match index % 2 {
            0 => [corners[0], corners[1], corners[2]],
            _ => [corners[1], corners[0], corners[2]],
        })
        .collect()
}

pub(super) fn segments(primitive: &GraphicsPrimitive) -> Vec<[usize; 2]> {
    let order = corner_order(primitive);
    if primitive.kind == "lineStrip" {
        return order.windows(2).map(|pair| [pair[0], pair[1]]).collect();
    }
    order.as_chunks::<2>().0.to_vec()
}

/// The number of triangles, segments, or points of a primitive.
pub(in crate::client_graphics) fn item_count(primitive: &GraphicsPrimitive) -> usize {
    match primitive.kind.as_str() {
        "points" => corner_order(primitive).len(),
        "lines" | "lineStrip" => segments(primitive).len(),
        _ => triangles(primitive).len(),
    }
}
