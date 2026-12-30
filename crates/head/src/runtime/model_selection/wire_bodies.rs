// SPDX-License-Identifier: GPL-2.0-only
//! A wire has only edges, thus a click on it selects an edge. The browser marks its body (#4429).

use crate::runtime::DesktopRuntime;
use oblikovati_api::{
    json::EmptyObject,
    wire::{BodyTopology, METHOD_MODEL_REFERENCE_KEYS, ReferenceKeysResult},
};
use oblikovati_command_core::{GeometryKind, ModelItem};
use oblikovati_gui::GuiModelBrowser;
use oblikovati_workspace::DocumentFiles;
use std::collections::BTreeSet;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Find the wires of the selected edges. A part without a wire has no question for the model.
    pub(super) fn note_wire_bodies(&mut self) {
        let browser = self.frame.projection.browser();
        let wires = browser.map(wire_places).unwrap_or_default();
        let edges = edge_keys(self.selected_model_items());
        let found = if wires.is_empty() || edges.is_empty() {
            Vec::new()
        } else {
            self.bodies_with_edge(&edges)
        };
        let chosen = found.into_iter().filter(|body| wires.contains(body));
        self.frame.selection.wire_bodies = chosen.collect();
    }

    fn bodies_with_edge(&mut self, edges: &BTreeSet<String>) -> Vec<i64> {
        let keys = self.read_reply(METHOD_MODEL_REFERENCE_KEYS, &EmptyObject::default());
        // The selection itself is good without the mark of its row.
        let keys: ReferenceKeysResult = keys.unwrap_or_default();
        let has_edge = |body: &BodyTopology| {
            let own = body.edges.iter().flatten();
            own.into_iter().any(|edge| edges.contains(&edge.key))
        };
        let bodies = (0..).zip(keys.bodies.unwrap_or_default());
        let found = bodies.filter(|(_, body)| has_edge(body));
        found.map(|(index, _)| index).collect()
    }
}

fn wire_places(browser: &GuiModelBrowser) -> BTreeSet<i64> {
    browser.curve_bodies.iter().map(|body| body.index).collect()
}

fn edge_keys(items: &[String]) -> BTreeSet<String> {
    let own = items.iter().filter_map(|item| match ModelItem::of(item) {
        ModelItem::Geometry(it) if it.kind == GeometryKind::Edge => Some(it.key.to_owned()),
        _ => None,
    });
    own.collect()
}
