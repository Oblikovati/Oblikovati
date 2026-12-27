// SPDX-License-Identifier: GPL-2.0-only
//! Small changes of a stored group: the scalars of a primitive and the place of a node.

use super::{
    check::{check_scalars, check_transform},
    store::{ClientGraphicsStore, GraphicsGroup},
};
use oblikovati_api::wire::{GraphicsNode, GraphicsPrimitive, UpdateClientGraphicsScalarsArgs};
use oblikovati_foundation::DocumentId;

impl ClientGraphicsStore {
    /// Move a node; an empty matrix puts it back at its own coordinates.
    pub(crate) fn move_node(
        &mut self,
        document: DocumentId,
        name: [&str; 2],
        cells: Vec<f64>,
    ) -> Result<(), String> {
        check_transform(&cells)?;
        self.change_node(document, name, |node| {
            node.transform = (!cells.is_empty()).then_some(cells);
            Ok(())
        })
    }

    pub(crate) fn update_scalars(
        &mut self,
        document: DocumentId,
        args: UpdateClientGraphicsScalarsArgs,
    ) -> Result<(), String> {
        let mapper = args.mapper_name.clone();
        if !mapper.is_empty() && !self.is_known_mapper(&mapper) {
            return Err(format!(
                "mapperName {mapper:?}: expected a registered or built-in color mapper"
            ));
        }
        self.change_group(document, &args.client_id, |group| {
            let primitive = scalar_target(group, &args.node_id, args.primitive_index)?;
            apply_primitive_scalars(primitive, args.scalars, mapper)
        })
    }
}

fn apply_primitive_scalars(
    primitive: &mut GraphicsPrimitive,
    scalars: Option<Vec<f64>>,
    mapper: String,
) -> Result<(), String> {
    let vertices = primitive.coordinates.as_ref().map_or(0, Vec::len) / 3;
    check_scalars(scalars.as_deref().unwrap_or_default(), vertices)?;
    primitive.scalars = scalars;
    if !mapper.is_empty() {
        primitive.mapper_name = mapper;
        // An inline mapper wins over a name, thus it must not hide the new one.
        primitive.color_mapper = None;
    }
    Ok(())
}

/// An empty node name means the first node.
fn scalar_target<'a>(
    group: &'a mut GraphicsGroup,
    name: &str,
    index: i64,
) -> Result<&'a mut GraphicsPrimitive, String> {
    let mut nodes = group.nodes.iter_mut();
    let node: Option<&mut GraphicsNode> = nodes.find(|node| name.is_empty() || node.id == name);
    let node = node.ok_or_else(|| format!("nodeId {name:?}: expected a node of the group"))?;
    let primitives = node.primitives.as_deref_mut().unwrap_or_default();
    let count = primitives.len();
    let place = usize::try_from(index).ok();
    place
        .and_then(|place| primitives.get_mut(place))
        .ok_or_else(|| format!("primitiveIndex {index}: expected 0 to {count}, exclusive"))
}
