// SPDX-License-Identifier: GPL-2.0-only
//! The browser panes of the add-ins: `browser.*` (#4423).

use super::panels::{PanelStore, Reply, named, remove, require_names, upsert};
use crate::host::{decode_wire_arguments as decode, encode_wire_reply as encode};
use oblikovati_api::{Error, wire::*};
use std::collections::BTreeSet;

pub(crate) const BROWSER_METHODS: [&str; 3] = [
    METHOD_BROWSER_LIST_PANES,
    METHOD_BROWSER_SET_PANE,
    METHOD_BROWSER_DELETE_PANE,
];

const BY_USER: &str = "browser pane";

impl PanelStore {
    pub(super) fn change_pane(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Option<Result<(), Error>> {
        Some(match method {
            METHOD_BROWSER_SET_PANE => self.set_pane(request),
            METHOD_BROWSER_DELETE_PANE => decode(method, request).and_then(|args| {
                let args: DeleteBrowserPaneArgs = args;
                self.lit_refs.clear();
                remove(&mut self.specs.browser_panes, method, &args.id)
            }),
            _ => return None,
        })
    }

    pub(super) fn list_panes(&self) -> Reply {
        encode(&ListBrowserPanesResult {
            panes: Some(self.specs.browser_panes.clone()),
        })
    }

    fn set_pane(&mut self, request: &[u8]) -> Result<(), Error> {
        let method = METHOD_BROWSER_SET_PANE;
        let pane = decode::<SetBrowserPaneArgs>(method, request)?.pane;
        require_names(method, &pane.id, &pane.title)?;
        let nodes = pane.nodes.as_deref().unwrap_or_default();
        check_nodes(nodes, &mut BTreeSet::new())?;
        upsert(&mut self.specs.browser_panes, pane);
        Ok(())
    }

    /// Tell the add-in what the person did with a node, and light the objects of the node.
    pub(super) fn use_node(
        &mut self,
        (pane, node): (String, String),
        gesture: &str,
        menu_item: String,
    ) -> Result<(), Error> {
        let found = self.find_pane_node(&pane, &node)?;
        if gesture == "select" {
            self.lit_refs = found.highlight_refs.clone().unwrap_or_default();
        }
        self.tell(BrowserNodeEvent {
            type_: EVENT_BROWSER_NODE.into(),
            pane,
            node,
            gesture: gesture.into(),
            menu_item,
        });
        Ok(())
    }

    fn find_pane_node(&mut self, pane: &str, node: &str) -> Result<BrowserNodeSpec, Error> {
        let shown = named(&mut self.specs.browser_panes, BY_USER, pane)?;
        let nodes = shown.nodes.as_deref().unwrap_or_default();
        find_node(nodes, node).cloned().ok_or_else(|| {
            Error(format!(
                "{BY_USER} {pane:?}: node {node:?}: expected a node of the pane"
            ))
        })
    }
}

fn find_node<'a>(nodes: &'a [BrowserNodeSpec], id: &str) -> Option<&'a BrowserNodeSpec> {
    nodes.iter().find_map(|node| {
        let below = || find_node(node.children.as_deref()?, id);
        (node.id == id).then_some(node).or_else(below)
    })
}

/// The events name a node by its ID, thus two nodes cannot have the same one.
fn check_nodes<'a>(
    nodes: &'a [BrowserNodeSpec],
    known: &mut BTreeSet<&'a str>,
) -> Result<(), Error> {
    for node in nodes {
        if node.id.trim().is_empty() || !known.insert(&node.id) {
            return Err(Error(format!(
                "{METHOD_BROWSER_SET_PANE}: node {:?} with the label {:?}: expected an ID that no \
                 other node of the pane has",
                node.id, node.label
            )));
        }
        check_nodes(node.children.as_deref().unwrap_or_default(), known)?;
    }
    Ok(())
}
