// SPDX-License-Identifier: GPL-2.0-only
//! The groups, color mappers, and legends that the clients sent, one set for each document.

use super::{
    check::check_nodes,
    colors::{ColorSource, GraphicsColors, check_mapper},
    owners::{GraphicsItem, GraphicsOwners},
    shapes::{self, DrawnGraphic, HostShapeKey, HostShapes, Placement},
};
use oblikovati_api::{
    types::{GRAPHICS_LANE_OVERLAY, GRAPHICS_LANE_PERSISTENT, GRAPHICS_LANE_PREVIEW},
    wire::{ClientGraphicsInfo, GraphicsColorMapper, GraphicsNode, ViewportLegendSpec},
};
use oblikovati_foundation::DocumentId;
use std::collections::{BTreeMap, BTreeSet};

const LANES: [&str; 3] = ["persistent", "overlay", "preview"];

/// Who owns a group. The interaction graphics have a lane and no client.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum GroupOwner {
    Client(String),
    Interaction(String),
}

impl GroupOwner {
    /// The client that gets the picks; the interaction graphics have none.
    fn client(&self) -> &str {
        match self {
            Self::Client(client) => client,
            Self::Interaction(_) => "",
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct GraphicsGroup {
    pub(crate) lane: String,
    pub(crate) visible: bool,
    pub(crate) nodes: Vec<GraphicsNode>,
}

impl GraphicsGroup {
    pub(crate) fn node_count(&self) -> i64 {
        i64::try_from(self.nodes.len()).unwrap_or(i64::MAX)
    }

    pub(crate) fn primitive_count(&self) -> i64 {
        let primitives = self.nodes.iter().map(|node| &node.primitives);
        let count: usize = primitives.flatten().map(Vec::len).sum();
        i64::try_from(count).unwrap_or(i64::MAX)
    }
}

/// All client graphics of the session.
#[derive(Default)]
pub(crate) struct ClientGraphicsStore {
    groups: BTreeMap<(DocumentId, GroupOwner), GraphicsGroup>,
    pub(super) mappers: BTreeMap<String, GraphicsColorMapper>,
    pub(super) legends: BTreeMap<DocumentId, Vec<ViewportLegendSpec>>,
    pub(super) revision: u64,
}

impl ClientGraphicsStore {
    pub(crate) fn revision(&self) -> u64 {
        self.revision
    }

    /// Replace the group of `client` in `document`.
    pub(crate) fn set_group(
        &mut self,
        document: DocumentId,
        client: &str,
        group: GraphicsGroup,
    ) -> Result<(), String> {
        if client.trim().is_empty() {
            return Err(format!("clientId {client:?}: expected a nonempty name"));
        }
        let lane = resolve_group_lane(&group.lane)?;
        let owner = GroupOwner::Client(client.to_owned());
        self.put(document, owner, GraphicsGroup { lane, ..group });
        Ok(())
    }

    /// Replace the nodes of an interaction lane.
    pub(crate) fn set_interaction(
        &mut self,
        document: DocumentId,
        lane: &str,
        nodes: Vec<GraphicsNode>,
    ) -> Result<(), String> {
        let lanes = [GRAPHICS_LANE_OVERLAY.0, GRAPHICS_LANE_PREVIEW.0];
        if !lanes.iter().any(|known| known == lane) {
            return Err(format!("lane {lane:?}: expected one of {lanes:?}"));
        }
        let group = GraphicsGroup {
            lane: lane.to_owned(),
            visible: true,
            nodes,
        };
        self.put(document, GroupOwner::Interaction(lane.to_owned()), group);
        Ok(())
    }

    /// Refuse nodes that cannot be drawn. The setters take nodes that passed this check.
    pub(super) fn check(&self, nodes: &[GraphicsNode]) -> Result<(), String> {
        check_nodes(nodes, &|name| self.is_known_mapper(name))
    }

    fn put(&mut self, document: DocumentId, owner: GroupOwner, group: GraphicsGroup) {
        self.groups.insert((document, owner), group);
        self.revision += 1;
    }

    pub(crate) fn clear_interaction(&mut self, document: DocumentId) {
        self.groups.retain(|(of, owner), _| {
            *of != document || !matches!(owner, GroupOwner::Interaction(_))
        });
        self.revision += 1;
    }

    /// Remove a group; the contract makes the removal of an unknown group a success.
    pub(crate) fn delete_group(&mut self, document: DocumentId, client: &str) {
        let key = (document, GroupOwner::Client(client.to_owned()));
        if self.groups.remove(&key).is_some() {
            self.revision += 1;
        }
    }

    pub(crate) fn group_list(&self, document: DocumentId) -> Vec<ClientGraphicsInfo> {
        let own = self.groups_of(document);
        own.filter_map(|(owner, group)| match owner {
            GroupOwner::Client(client) => Some(ClientGraphicsInfo {
                client_id: client.clone(),
                lane: group.lane.clone(),
                visible: group.visible,
                node_count: group.node_count(),
                primitive_count: group.primitive_count(),
            }),
            GroupOwner::Interaction(_) => None,
        })
        .collect()
    }

    fn groups_of(
        &self,
        document: DocumentId,
    ) -> impl Iterator<Item = (&GroupOwner, &GraphicsGroup)> {
        let own = self
            .groups
            .iter()
            .filter(move |((of, _), _)| *of == document);
        own.map(|((_, owner), group)| (owner, group))
    }

    /// Change the group of `client`. The revision grows only when `change` accepts the edit.
    pub(crate) fn change_group<T>(
        &mut self,
        document: DocumentId,
        client: &str,
        change: impl FnOnce(&mut GraphicsGroup) -> Result<T, String>,
    ) -> Result<T, String> {
        let key = (document, GroupOwner::Client(client.to_owned()));
        let group = self.groups.get_mut(&key).ok_or_else(|| {
            format!("clientId {client:?}: expected a client graphics group of the active document")
        })?;
        let changed = change(group)?;
        self.revision += 1;
        Ok(changed)
    }

    pub(crate) fn change_node(
        &mut self,
        document: DocumentId,
        [client, node]: [&str; 2],
        change: impl FnOnce(&mut GraphicsNode) -> Result<(), String>,
    ) -> Result<(), String> {
        self.change_group(document, client, |group| {
            let found = group.nodes.iter_mut().find(|one| one.id == node);
            change(found.ok_or_else(|| {
                format!("nodeId {node:?}: expected a node of the client graphics group {client:?}")
            })?)
        })
    }

    pub(crate) fn set_mapper(
        &mut self,
        name: &str,
        mapper: GraphicsColorMapper,
    ) -> Result<(), String> {
        if name.trim().is_empty() {
            return Err(format!("name {name:?}: expected a nonempty name"));
        }
        check_mapper(&mapper)?;
        self.mappers.insert(name.to_owned(), mapper);
        self.revision += 1;
        Ok(())
    }

    pub(crate) fn mappers(&self) -> &BTreeMap<String, GraphicsColorMapper> {
        &self.mappers
    }

    pub(crate) fn is_known_mapper(&self, name: &str) -> bool {
        super::colors::is_builtin(name) || self.mappers.contains_key(name)
    }

    pub(crate) fn forget_document(&mut self, document: DocumentId) {
        self.groups.retain(|(of, _), _| *of != document);
        self.legends.remove(&document);
        self.revision += 1;
    }

    /// Remove the graphics of clients that are gone from all documents.
    pub(super) fn forget_left<K: PartialEq>(&mut self, left: &GraphicsOwners<K>) {
        for item in left.items() {
            match item {
                GraphicsItem::Group(gone) => self.groups.retain(|(_, owner), _| owner != gone),
                GraphicsItem::Legend(id) => self
                    .legends
                    .values_mut()
                    .for_each(|legends| legends.retain(|legend| legend.id != *id)),
            }
        }
        self.revision += u64::from(!left.is_empty());
    }

    /// The bodies, faces, and edges of the model that the graphics of `document` show.
    pub(super) fn host_shape_keys(&self, document: DocumentId) -> BTreeSet<HostShapeKey> {
        let nodes = self.groups_of(document).flat_map(|(_, group)| &group.nodes);
        shapes::host_shape_keys(nodes)
    }

    pub(super) fn drawn(
        &self,
        document: DocumentId,
        palette: &dyn GraphicsColors,
        host: &HostShapes,
    ) -> Vec<DrawnGraphic> {
        let legends = self.legends.get(&document).map_or(&[][..], Vec::as_slice);
        let mut graphics = Vec::new();
        for (owner, group) in self.groups_of(document).filter(|(_, group)| group.visible) {
            self.append_drawn_group(owner, group, (legends, palette, host), &mut graphics);
        }
        // The view draws in this order, thus a graphic with a high priority covers the others.
        graphics.sort_by_key(|graphic| graphic.priority);
        graphics
    }

    fn append_drawn_group(
        &self,
        owner: &GroupOwner,
        group: &GraphicsGroup,
        (legends, palette, host): (&[ViewportLegendSpec], &dyn GraphicsColors, &HostShapes),
        out: &mut Vec<DrawnGraphic>,
    ) {
        let client = owner.client();
        let colors = self.color_source(client, legends, palette);
        let on_top = group.lane == GRAPHICS_LANE_OVERLAY.0;
        let place = Placement {
            client,
            on_top,
            host,
        };
        let nodes = group.nodes.iter();
        out.extend(nodes.flat_map(|node| place.node(node, &colors)));
    }

    fn color_source<'a>(
        &'a self,
        client: &'a str,
        legends: &'a [ViewportLegendSpec],
        palette: &'a dyn GraphicsColors,
    ) -> ColorSource<'a> {
        ColorSource {
            client,
            mappers: &self.mappers,
            legends,
            palette,
        }
    }
}

fn resolve_group_lane(raw: &str) -> Result<String, String> {
    let lane = if raw.is_empty() {
        GRAPHICS_LANE_PERSISTENT.0.into_owned()
    } else {
        raw.to_owned()
    };
    if !LANES.contains(&lane.as_str()) {
        return Err(format!("lane {lane:?}: expected one of {LANES:?}"));
    }
    Ok(lane)
}
