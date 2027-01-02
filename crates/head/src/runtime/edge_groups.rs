// SPDX-License-Identifier: GPL-2.0-only
//! One click selects a group of edges for a fillet or a chamfer (#4432).
//!
//! The panel has a "Select" choice (edge, loop, feature, or solid) and the "Automatic Edge Chain"
//! toggle. The runtime keeps the edges without the chain, because the user can clear the toggle.

use super::{DesktopRuntime, part_panel_picks::SelectorField};
use oblikovati_command_core::{PanelControlSpec, SelectorKind};
use oblikovati_workspace::DocumentFiles;

#[derive(Clone, Copy)]
enum PanelFaceChain {
    TangentSameClass,
    ShellTangent,
    Connected,
}

const MODE: &str = "select";
const CHAIN: &str = "chain";
/// The Chamfer panel also has a choice; "Single" takes only the edges that the user clicked.
const CHAIN_CHOICE: &str = "edge_chain";
const SINGLE_EDGES: &str = "Single";
/// The toggle of Boundary Patch. Its field also takes the curves of a sketch.
const BOUNDARY_CHAIN: &str = "automaticEdgeChain";
/// The field of Boundary Patch that the chain is for. A guide rail is one curve, and it can go
/// through the area of the boundary.
const BOUNDARY_FIELD: &str = "edges";
const FACE_CHAIN_TOGGLES: [&str; 4] = [
    "automatic_face_chain",
    "auto_face_chain",
    "auto_chain",
    "chain_faces",
];
const EXTRUDE_COMMAND: &str = "Create.Extrude";
const SURFACE_OUTPUT: &str = "surface";
const SHELL_COMMAND: &str = "Modify.Shell";
const FLANGE_COMMAND: &str = "Surface.RuledSurface";
const CURVE_COMMAND: &str = "Surface.EditCurve";
/// The field of Edit Curve for many curves.
const COPIED_CURVES: &str = "curves";
/// The start of the reference of a curve inside a surface.
const ISO_CURVE: &str = "iso:";
const CONNECTED_CHAIN_COMMANDS: [&str; 2] = ["Modify.Mark", "Create.Unwrap"];

/// The edges that the user clicked, for the selection that the runtime stored last.
#[derive(Default)]
pub(super) struct EdgeClicks {
    clicked: Vec<String>,
    selected: Vec<String>,
    /// No edge continues the clicked edges, thus the chain toggle has no effect.
    ends_alone: bool,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The items that a click selects for `field`: one item, or a group of edges.
    pub(super) fn items_for_click(
        &mut self,
        field: &SelectorField,
        at: [i32; 2],
    ) -> Result<Option<Vec<String>>, String> {
        let Some(rule) = self.edge_group_rule(field) else {
            let item = self.item_for_field(field, at)?;
            return Ok(item.map(|item| vec![item]));
        };
        let Some(hit) = self.pick_surface_at(at)? else {
            return Ok(None);
        };
        let face = format!("face:{}", hit.face_key);
        let group = self.workspace.edge_group(&[face], &rule, hit.point);
        group.map(Some).map_err(|cause| cause.to_string())
    }

    fn item_for_field(
        &mut self,
        field: &SelectorField,
        at: [i32; 2],
    ) -> Result<Option<String>, String> {
        let item = self.cage_vertex_or_item_at(field, at);
        if matches!(item, Ok(Some(_))) {
            return item;
        }
        self.item_beside_profiles(field, at, item)
    }

    /// What the field takes when no item of its own kind is at the cursor.
    fn item_beside_profiles(
        &mut self,
        field: &SelectorField,
        at: [i32; 2],
        item: Result<Option<String>, String>,
    ) -> Result<Option<String>, String> {
        if SelectorKind::takes_surface_points(&field.id) {
            return self.surface_point_at(at);
        }
        if self.takes_iso_curve(field) && matches!(item, Ok(None)) {
            return self.iso_curve_at(at);
        }
        if self.takes_open_curve(field) {
            return self.open_curve_at(at, item);
        }
        self.face_as_profile(field, at).unwrap_or(item)
    }

    /// A sketch with a free end has no certified profile, and the search for one then fails.
    fn open_curve_at(
        &mut self,
        at: [i32; 2],
        item: Result<Option<String>, String>,
    ) -> Result<Option<String>, String> {
        match self.item_at(SelectorKind::SketchEntity, at)? {
            Some(curve) => Ok(Some(curve)),
            None => item,
        }
    }

    /// A flange starts on a curve inside a surface, and Duplicate Curve copies one (#4405).
    fn takes_iso_curve(&self, field: &SelectorField) -> bool {
        let spec = self.shell.property_panel().active_spec();
        match spec.map(|spec| spec.command_id.as_str()) {
            Some(FLANGE_COMMAND) => field.kind == SelectorKind::Edge,
            Some(CURVE_COMMAND) => field.id == COPIED_CURVES && self.copies_curves(),
            _ => false,
        }
    }

    /// The other operations of Edit Curve change a curve, and a surface keeps its inner curves.
    fn copies_curves(&self) -> bool {
        let operation = self.shown_control("operation");
        matches!(operation, Some(PanelControlSpec::EnumChoice { selected, .. }) if selected == "Duplicate")
    }

    fn iso_curve_at(&mut self, at: [i32; 2]) -> Result<Option<String>, String> {
        let Some(hit) = self.pick_surface_at(at)? else {
            return Ok(None);
        };
        let curve = self.workspace.iso_curve_near(&hit);
        curve.map_err(|cause| cause.to_string())
    }

    /// The coordinates of the place on a surface at the cursor (#4405).
    fn surface_point_at(&mut self, at: [i32; 2]) -> Result<Option<String>, String> {
        let hit = self.pick_surface_at(at)?;
        Ok(hit.map(|hit| hit.point.map(|value| value.to_string()).join(",")))
    }

    /// The face at the cursor, when no profile is there and the field has no other item.
    fn face_as_profile(
        &mut self,
        field: &SelectorField,
        at: [i32; 2],
    ) -> Option<Result<Option<String>, String>> {
        let is_free = self.takes_face_profile(field) && self.selected_items(&field.id).is_empty();
        let face = is_free.then(|| self.item_at(SelectorKind::Face, at))?;
        matches!(face, Ok(Some(_))).then_some(face)
    }

    /// Only Extrude draws the boundary of a planar face as its profile (#4432).
    pub(super) fn takes_face_profile(&self, field: &SelectorField) -> bool {
        let spec = self.shell.property_panel().active_spec();
        field.kind == SelectorKind::Profile
            && spec.is_some_and(|spec| spec.command_id == EXTRUDE_COMMAND)
    }

    /// An extruded surface needs no closed profile (#4432).
    fn takes_open_curve(&self, field: &SelectorField) -> bool {
        self.takes_face_profile(field) && self.is_checked(SURFACE_OUTPUT)
    }

    /// "Loop", "Feature", or "Solid"; nothing when a click selects one item.
    pub(super) fn edge_group_rule(&self, field: &SelectorField) -> Option<String> {
        let mode = self.shown_control(MODE).and_then(|control| match control {
            PanelControlSpec::EnumChoice { selected, .. } => Some(selected.clone()),
            _ => None,
        });
        mode.filter(|mode| field.kind == SelectorKind::Edge && mode != "Edge")
    }

    /// Add the edges or the sketch curves that continue `items`, when the panel asks for them.
    pub(super) fn with_edge_chain(
        &mut self,
        field: &SelectorField,
        items: Vec<String>,
    ) -> Result<Vec<String>, String> {
        let chain = match field.kind {
            SelectorKind::Edge if self.edge_chain_is_on() && !has_iso_curve(&items) => {
                self.workspace.edge_group(&items, "Chain", [0.0; 3])
            }
            SelectorKind::AnyEntity if self.has_boundary_chain(field) => {
                self.refuse_inner_curves(field, &items)?;
                if !self.is_checked(BOUNDARY_CHAIN) {
                    return Ok(items);
                }
                self.workspace.boundary_chain(&items)
            }
            _ => return Ok(items),
        };
        chain.map_err(|cause| cause.to_string())
    }

    fn has_boundary_chain(&self, field: &SelectorField) -> bool {
        field.id == BOUNDARY_FIELD && self.shown_control(BOUNDARY_CHAIN).is_some()
    }

    fn refuse_inner_curves(&self, field: &SelectorField, items: &[String]) -> Result<(), String> {
        let mut items = items.iter();
        match items.find(|item| self.workspace.crosses_a_boundary(item)) {
            Some(item) => Err(format!(
                "{}: {item} is inside the boundary. Select a curve of the boundary.",
                field.label
            )),
            None => Ok(()),
        }
    }

    /// Add the faces that continue `items` according to the active panel's face-chain rule.
    pub(super) fn with_face_chain(
        &mut self,
        field: &SelectorField,
        items: Vec<String>,
    ) -> Result<Vec<String>, String> {
        let Some(mode) = self.face_chain_mode(field) else {
            return Ok(items);
        };
        let chain = match mode {
            PanelFaceChain::TangentSameClass => self.workspace.face_chain(&items),
            PanelFaceChain::ShellTangent => self.workspace.face_chain_shell(&items),
            PanelFaceChain::Connected => self.workspace.face_chain_connected(&items),
        };
        chain.map_err(|cause| cause.to_string())
    }

    /// Face-chain expansion mode for `field`, or `None` when chaining is inactive for it.
    fn face_chain_mode(&self, field: &SelectorField) -> Option<PanelFaceChain> {
        if field.kind != SelectorKind::Face {
            return None;
        }
        let command = self
            .shell
            .property_panel()
            .active_spec()
            .map(|spec| spec.command_id.as_str());
        if command == Some(SHELL_COMMAND) && field.id == "remove_faces" {
            return Some(PanelFaceChain::ShellTangent);
        }
        if !self.face_chain_is_on() {
            return None;
        }
        if command.is_some_and(|id| CONNECTED_CHAIN_COMMANDS.contains(&id)) {
            return Some(PanelFaceChain::Connected);
        }
        (field.most != Some(1)).then_some(PanelFaceChain::TangentSameClass)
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
            ends_alone: self.edges_end_alone(&edges),
            clicked: edges,
            selected: now.to_vec(),
        };
    }

    fn edges_end_alone(&mut self, edges: &[String]) -> bool {
        if edges.is_empty() || self.shown_control(CHAIN).is_none() {
            return false;
        }
        let chain = self.workspace.edge_group(edges, "Chain", [0.0; 3]);
        chain.is_ok_and(|chain| chain.len() == edges.len())
    }

    /// The user can change "Automatic Edge Chain" only while it has an effect on the clicked edges
    /// (`fillet-02`). The panel gets new fields after each change, thus this runs in each frame.
    pub(super) fn offer_edge_chain(&mut self) {
        if self.shown_control(CHAIN).is_none() {
            return;
        }
        let clicks = &self.frame.edge_clicks;
        let field = self.field_of_kind(SelectorKind::Edge);
        let has_no_effect = clicks.ends_alone
            && field.is_some_and(|field| self.selected_items(&field.id) == clicks.selected);
        let panel = self.shell.property_panel_mut();
        panel.set_field_enabled(CHAIN, !has_no_effect);
    }

    /// Keep the faces that the user clicked apart from the faces that Automatic Face Chain added.
    pub(super) fn note_clicked_faces(
        &mut self,
        before: &[String],
        clicked: &[String],
        now: &[String],
    ) {
        let mut faces = self.clicked_faces(before);
        faces.retain(|face| !clicked.contains(face));
        faces.extend_from_slice(clicked);
        faces.retain(|face| now.contains(face));
        self.frame.face_clicks = EdgeClicks {
            clicked: faces,
            selected: now.to_vec(),
            ends_alone: false,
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

    fn clicked_faces(&self, selected: &[String]) -> Vec<String> {
        let clicks = &self.frame.face_clicks;
        match clicks.selected == selected {
            true => clicks.clicked.clone(),
            false => Vec::new(),
        }
    }

    /// Change the edge or face selection after the user changes a chain toggle or blend type.
    pub(super) fn follow_chain_toggles(&mut self, changed: &str) {
        self.follow_edge_chain(changed);
        self.follow_face_chain(changed);
    }

    fn follow_edge_chain(&mut self, changed: &str) {
        let kind = match changed {
            BOUNDARY_CHAIN => SelectorKind::AnyEntity,
            CHAIN | CHAIN_CHOICE | "type" if self.shown_control(MODE).is_some() => {
                SelectorKind::Edge
            }
            _ => return,
        };
        if let Err(reason) = self.refresh_edge_chain_field(kind) {
            self.status_message = reason;
        }
    }

    /// Re-evaluate the face selector when the user toggles Automatic Face Chain.
    fn follow_face_chain(&mut self, changed: &str) {
        if !FACE_CHAIN_TOGGLES.contains(&changed) {
            return;
        }
        if let Err(reason) = self.refresh_face_chain_field() {
            self.status_message = reason;
        }
    }

    fn refresh_edge_chain_field(&mut self, kind: SelectorKind) -> Result<(), String> {
        let Some(field) = self.field_of_kind(kind) else {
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

    fn refresh_face_chain_field(&mut self) -> Result<(), String> {
        let Some(field) = self.field_of_kind(SelectorKind::Face) else {
            return Ok(());
        };
        let selected = self.selected_items(&field.id);
        if selected.is_empty() {
            return Ok(());
        }
        let mut base = self.clicked_faces(&selected);
        if base.is_empty() {
            base.clone_from(&selected);
        }
        let items = self.with_face_chain(&field, base.clone())?;
        self.note_clicked_faces(&selected, &base, &items);
        self.store_items(&field.id, items)
    }

    fn edge_chain_is_on(&self) -> bool {
        let takes_single_edges = matches!(
            self.shown_control(CHAIN_CHOICE),
            Some(PanelControlSpec::EnumChoice { selected, .. }) if selected == SINGLE_EDGES
        );
        !takes_single_edges && self.is_checked(CHAIN)
    }

    fn face_chain_is_on(&self) -> bool {
        FACE_CHAIN_TOGGLES.iter().any(|id| self.is_checked(id))
    }

    fn is_checked(&self, toggle: &str) -> bool {
        let shown = self.shown_control(toggle);
        matches!(shown, Some(PanelControlSpec::Toggle { checked: true, .. }))
    }

    fn shown_control(&self, id: &str) -> Option<&PanelControlSpec> {
        let spec = self.shell.property_panel().active_spec()?;
        let mut controls = spec.sections.iter().flat_map(|section| &section.controls);
        controls.find(|control| control.id() == id)
    }
}

fn has_iso_curve(items: &[String]) -> bool {
    items.iter().any(|item| item.starts_with(ISO_CURVE))
}
