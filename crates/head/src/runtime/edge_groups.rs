// SPDX-License-Identifier: GPL-2.0-only
//! One click selects a group of edges for a fillet or a chamfer (#4432).
//!
//! The panel has a "Select" choice (edge, loop, feature, or solid) and the "Automatic Edge Chain"
//! toggle. The runtime keeps the edges without the chain, because the user can clear the toggle.

use super::{DesktopRuntime, part_panel_picks::SelectorField};
use oblikovati_command_core::{PanelControlSpec, SelectorKind};
use oblikovati_workspace::DocumentFiles;

const MODE: &str = "select";
const CHAIN: &str = "chain";
const FACE_CHAIN_TOGGLES: [&str; 4] = [
    "automatic_face_chain",
    "auto_face_chain",
    "auto_chain",
    "chain_faces",
];

/// The edges that the user clicked, for the selection that the runtime stored last.
#[derive(Default)]
pub(super) struct EdgeClicks {
    clicked: Vec<String>,
    selected: Vec<String>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The items that a click selects for `field`: one item, or a group of edges.
    pub(super) fn items_for_click(
        &mut self,
        field: &SelectorField,
        at: [i32; 2],
    ) -> Result<Option<Vec<String>>, String> {
        let Some(rule) = self.edge_group_rule(field) else {
            let item = self.item_at(field.kind, at)?;
            return Ok(item.map(|item| vec![item]));
        };
        let Some(hit) = self.pick_surface_at(at)? else {
            return Ok(None);
        };
        let face = format!("face:{}", hit.face_key);
        let group = self.workspace.edge_group(&[face], &rule, hit.point);
        group.map(Some).map_err(|cause| cause.to_string())
    }

    /// "Loop", "Feature", or "Solid"; nothing when a click selects one item.
    pub(super) fn edge_group_rule(&self, field: &SelectorField) -> Option<String> {
        let mode = self.shown_control(MODE).and_then(|control| match control {
            PanelControlSpec::EnumChoice { selected, .. } => Some(selected.clone()),
            _ => None,
        });
        mode.filter(|mode| field.kind == SelectorKind::Edge && mode != "Edge")
    }

    /// Add the edges that continue `items` smoothly, when the panel asks for them.
    pub(super) fn with_edge_chain(
        &mut self,
        field: &SelectorField,
        items: Vec<String>,
    ) -> Result<Vec<String>, String> {
        if field.kind != SelectorKind::Edge || !self.edge_chain_is_on() {
            return Ok(items);
        }
        let chain = self.workspace.edge_group(&items, "Chain", [0.0; 3]);
        chain.map_err(|cause| cause.to_string())
    }

    /// Add the faces that continue `items` smoothly, when the panel asks for Automatic Face Chain.
    pub(super) fn with_face_chain(
        &mut self,
        field: &SelectorField,
        items: Vec<String>,
    ) -> Result<Vec<String>, String> {
        if field.kind != SelectorKind::Face || field.most == Some(1) || !self.face_chain_is_on() {
            return Ok(items);
        }
        let chain = self.workspace.face_chain(&items);
        chain.map_err(|cause| cause.to_string())
    }

    /// Keep the edges that the user clicked apart from the edges that the chain added.
    pub(super) fn note_clicked_edges(
        &mut self,
        before: &[String],
        clicked: &[String],
        now: &[String],
    ) {
        let mut edges = self.clicked_edges(before);
        edges.retain(|edge| !clicked.contains(edge));
        edges.extend_from_slice(clicked);
        edges.retain(|edge| now.contains(edge));
        self.frame.edge_clicks = EdgeClicks {
            clicked: edges,
            selected: now.to_vec(),
        };
    }

    /// The clicked edges of this selection. Another selection is from another panel or an API
    /// call, and it has no clicks.
    fn clicked_edges(&self, selected: &[String]) -> Vec<String> {
        let clicks = &self.frame.edge_clicks;
        match clicks.selected == selected {
            true => clicks.clicked.clone(),
            false => Vec::new(),
        }
    }

    /// Change the selection after the user changed the toggle or the type of the blend.
    pub(super) fn follow_edge_chain(&mut self, changed: &str) {
        if ![CHAIN, "type"].contains(&changed) || self.shown_control(MODE).is_none() {
            return;
        }
        if let Err(reason) = self.refresh_edge_chain_field() {
            self.status_message = reason;
        }
    }

    fn refresh_edge_chain_field(&mut self) -> Result<(), String> {
        let Some(field) = self.edge_field() else {
            return Ok(());
        };
        let selected = self.selected_items(&field.id);
        let mut base = self.clicked_edges(&selected);
        if base.is_empty() {
            // An open feature has edges that nobody clicked in this panel; they stay.
            base.clone_from(&selected);
        }
        let items = self.with_edge_chain(&field, base.clone())?;
        self.note_clicked_edges(&selected, &base, &items);
        self.store_items(&field.id, items)
    }

    fn edge_chain_is_on(&self) -> bool {
        let control = self.shown_control(CHAIN);
        matches!(
            control,
            Some(PanelControlSpec::Toggle { checked: true, .. })
        )
    }

    fn face_chain_is_on(&self) -> bool {
        FACE_CHAIN_TOGGLES.iter().any(|id| {
            matches!(
                self.shown_control(id),
                Some(PanelControlSpec::Toggle { checked: true, .. })
            )
        })
    }

    fn shown_control(&self, id: &str) -> Option<&PanelControlSpec> {
        let spec = self.shell.property_panel().active_spec()?;
        let mut controls = spec.sections.iter().flat_map(|section| &section.controls);
        controls.find(|control| control.id() == id)
    }
}
