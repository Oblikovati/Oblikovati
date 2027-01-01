// SPDX-License-Identifier: GPL-2.0-only
//! Clicks in the viewport that select items for a Part panel or an Assembly panel (#4308).
//!
//! The active tool owns the selected items. An Assembly panel without a tool keeps them itself. A click finds the item that the window shows at the
//! cursor, and a click that finds nothing changes nothing.

mod end_face;
mod item_sort;

use super::{DesktopRuntime, part_panels::point_hits_any_widget, viewport_pick::ViewLine};
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec, SelectorKind};
use oblikovati_foundation::DocumentKind;
use oblikovati_workspace::DocumentFiles;

/// A click at most this far from an edge, a curve, or a point selects it.
const PICK_RADIUS_PIXELS: i32 = 8;
/// The toggle of a panel that decides if one selected item is enough to go to the next field.
const OPTIMIZE_SINGLE: &str = "optimize_single_selection";

/// One selector control of the open panel.
#[derive(Clone)]
pub(super) struct SelectorField {
    pub(super) id: String,
    pub(super) label: String,
    pub(super) kind: SelectorKind,
    least: usize,
    pub(super) most: Option<usize>,
    count: usize,
}

impl SelectorField {
    fn is_satisfied(&self) -> bool {
        self.count >= self.least
    }

    fn is_full(&self) -> bool {
        self.most.is_some_and(|most| self.count >= most)
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Give a click to the active selector of the open panel; false when the click is not for it.
    pub(super) fn try_route_panel_click(&mut self, position: [i32; 2], adds: bool) -> bool {
        if self.view_is_covered(position) {
            return false;
        }
        if self.try_route_assembly_window_click(position) {
            return true;
        }
        if !(self.part_panel_is_open() || self.assembly_panel_takes_items()) {
            return false;
        }
        self.frame.continuous_picks.note_click(adds);
        self.apply_panel_field_click(position);
        true
    }

    /// Whether a menu or a panel is at the pixel, thus the view does not get the click.
    pub(super) fn view_is_covered(&self, position: [i32; 2]) -> bool {
        self.frame.popup_open || point_hits_any_widget(&self.frame.accessible_widgets, position)
    }

    fn try_route_assembly_window_click(&mut self, position: [i32; 2]) -> bool {
        if self.takes_relationship_items() {
            self.pick_relationship_side(position);
        } else if self.takes_pattern_items() {
            self.pick_pattern_item(position);
        } else if self.takes_copy_items() {
            self.pick_copy_item(position);
        } else if self.takes_simplify_items() {
            self.pick_simplify_item(position);
        } else {
            return false;
        }
        true
    }

    fn apply_panel_field_click(&mut self, position: [i32; 2]) {
        if let Ok(Some((field, item))) = self.sorted_item_at(position) {
            self.status_message = self.toggle_item(&field, item);
            return;
        }
        let Some(field) = self.selector_for_click() else {
            let spec = self.shell.property_panel().active_spec();
            let title = spec.map_or("The panel", |spec| spec.title.as_str());
            self.status_message = format!("{title} has no selection field");
            return;
        };
        self.status_message = self.click_field(&field, position);
        self.after_panel_click(&field.id, position);
    }

    fn click_field(&mut self, field: &SelectorField, position: [i32; 2]) -> String {
        match self.items_for_click(field, position) {
            Ok(Some(items)) => match self.finish_feature_before(&field.id, &items) {
                Ok(()) => self.toggle_items(field, items),
                Err(reason) => reason,
            },
            Ok(None) => self.missing_item_message(field),
            Err(reason) => reason,
        }
    }

    fn missing_item_message(&self, field: &SelectorField) -> String {
        let wanted = match self.edge_group_rule(field) {
            Some(_) => "face",
            None => self.wanted_item(field.kind),
        };
        format!(
            "{}: no {wanted} at this point. Select a {wanted}.",
            field.label
        )
    }

    fn has_tool(&self) -> bool {
        self.workspace.repl().active_tool().is_some()
    }

    /// The panel of a new feature, or the panel that changes a feature.
    fn part_panel_is_open(&self) -> bool {
        self.part_panel.is_active() || self.workspace.panel_feature_kind().is_some()
    }

    fn assembly_panel_takes_items(&self) -> bool {
        let is_open = self.assembly_viewport.active_panel().is_some() || self.has_tool();
        is_open && self.is_active_kind(DocumentKind::Assembly)
    }

    /// True when a click on an item puts it into the open panel.
    pub(super) fn panel_takes_items(&self) -> bool {
        (self.part_panel_is_open() && self.has_tool()) || self.assembly_panel_takes_items()
    }

    /// The selector that the user activated, or the first one that needs an item, or the first
    /// one that has room.
    fn selector_for_click(&self) -> Option<SelectorField> {
        let panel = self.shell.property_panel();
        let fields = selector_fields(panel.active_spec()?);
        let chosen = panel.active_selector();
        let by_id = fields
            .iter()
            .find(|field| Some(field.id.as_str()) == chosen);
        let needed = || fields.iter().find(|field| !field.is_satisfied());
        let open = || fields.iter().find(|field| !field.is_full());
        by_id
            .or_else(needed)
            .or_else(open)
            .or_else(|| fields.first())
            .cloned()
    }

    /// Put a browser row into the active selection field of the open panel.
    pub(super) fn offer_row_to_panel(&mut self, row: &str) -> Result<(), String> {
        if let Some((field, item)) = self.sorted_row(row) {
            self.status_message = self.toggle_item(&field, item);
            return Ok(());
        }
        let field = self
            .selector_for_click()
            .ok_or("the open panel has no selection field")?;
        if field.kind == SelectorKind::Profile && self.try_start_sketch_for_profile_plane(row)? {
            return Ok(());
        }
        let item = self.workspace.row_item(field.kind, row);
        let item = item.map_err(|cause| cause.to_string())?;
        self.status_message = self.toggle_item(&field, item);
        self.finish_placement(&field.id);
        Ok(())
    }

    /// Selecting a plane for a Profile selector in a part with no sketches enters 2D sketch
    /// creation on that plane and remembers the panel to reopen on Finish Sketch (#4432).
    fn try_start_sketch_for_profile_plane(&mut self, row: &str) -> Result<bool, String> {
        let Some(plane) = sketch_plane_from_browser_row(row) else {
            return Ok(false);
        };
        let has_no_sketches = self
            .workspace
            .active_document()
            .and_then(|doc| doc.as_part())
            .is_some_and(|part| part.document().sketches().sketches().is_empty());
        if !has_no_sketches {
            return Ok(false);
        }
        let pending = self.active_part_panel();
        let _ = self.cancel_part_panel();
        self.frame.pending_part_panel = pending;
        self.start_sketch_on_plane(plane)?;
        Ok(true)
    }

    /// A new panel starts with the items that were selected before the command. Each item goes to
    /// the first field that takes it and has room.
    pub(super) fn use_selection_in_panel(&mut self) {
        let items = self.selected_model_items().to_vec();
        self.clear_model_items();
        if items.is_empty() {
            return;
        }
        let used = items
            .iter()
            .filter(|item| self.fill_first_field(item))
            .count();
        // The first click after this must go to a field that still needs an item.
        self.shell.property_panel_mut().set_active_selector(None);
        if used > 0 {
            let prompt = self.active_part_prompt();
            let prompt = prompt.or_else(|| self.active_assembly_prompt());
            let prompt = prompt.unwrap_or_default();
            self.status_message = format!("Selected items in the panel: {used}. {prompt}");
        }
    }

    fn fill_first_field(&mut self, item: &str) -> bool {
        let spec = self.shell.property_panel().active_spec();
        let fields = spec.map(selector_fields).unwrap_or_default();
        for field in fields.iter().filter(|field| !field.is_full()) {
            let own = self.workspace.row_item(field.kind, item).ok();
            let of_face = || {
                (item.starts_with("face:") && self.takes_face_profile(field))
                    .then(|| item.to_owned())
            };
            if let Some(item) = own.or_else(of_face) {
                self.toggle_item(field, item);
                return true;
            }
        }
        false
    }

    /// The first field of the open panel that takes items of `kind`.
    pub(super) fn field_of_kind(&self, kind: SelectorKind) -> Option<SelectorField> {
        let spec = self.shell.property_panel().active_spec()?;
        let mut fields = selector_fields(spec).into_iter();
        fields.find(|field| field.kind == kind)
    }

    /// The view line at a pixel, and the pick radius at its start with the growth per centimeter.
    pub(super) fn pick_sight(&self, at: [i32; 2]) -> Result<(ViewLine, [f64; 2]), String> {
        let seen = self.view_line_at(at)?;
        let (beside, _) = self.view_line_at([at[0] + PICK_RADIUS_PIXELS, at[1]])?;
        let aperture = [
            distance(seen.0.origin, beside.origin),
            distance(seen.0.direction, beside.direction),
        ];
        Ok((seen, aperture))
    }

    pub(super) fn item_at(
        &mut self,
        kind: SelectorKind,
        at: [i32; 2],
    ) -> Result<Option<String>, String> {
        self.item_beside(None, kind, at)
    }

    /// The item at the pixel as if the component `other` is not in the assembly.
    pub(super) fn item_beside(
        &mut self,
        other: Option<u64>,
        kind: SelectorKind,
        at: [i32; 2],
    ) -> Result<Option<String>, String> {
        let ((ray, spans), aperture) = self.pick_sight(at)?;
        let line = [ray.origin, ray.direction];
        let found = self
            .workspace
            .pick_item_beside(other, kind, line, &spans, aperture);
        found.map_err(|cause| cause.to_string())
    }

    fn toggle_item(&mut self, field: &SelectorField, item: String) -> String {
        self.toggle_items(field, vec![item])
    }

    /// Select the group, or remove it when all of it is selected already. The answer is the
    /// status text.
    fn toggle_items(&mut self, field: &SelectorField, clicked: Vec<String>) -> String {
        let group = match self.expand_clicked_group(field, clicked.clone()) {
            Ok(group) => group,
            Err(reason) => return reason,
        };
        let before = self.selected_items(&field.id);
        if let Some(refused) = self.refused_pick(field, &group, &before) {
            return refused;
        }
        let mut items = before.clone();
        let verb = toggle_item_group(&mut items, group, field.most);
        self.note_clicked_items(field.kind, &before, &clicked, &items);
        let count = items.len();
        if let Err(reason) = self.store_items(&field.id, items) {
            return reason;
        }
        self.activate_next_selector(&field.id);
        let wanted = self.wanted_item(field.kind);
        format!("{}: {wanted} {verb}, {count} in the selection", field.label)
    }

    /// The status text when the tool can never use one of the new items of `group`.
    fn refused_pick(
        &mut self,
        field: &SelectorField,
        group: &[String],
        before: &[String],
    ) -> Option<String> {
        let mut new = group.to_vec();
        new.retain(|item| !before.contains(item));
        let reason = self.workspace.pick_refusal(&field.id, &new)?;
        Some(format!("{}: refused. {reason}", field.label))
    }

    fn note_clicked_items(
        &mut self,
        kind: SelectorKind,
        before: &[String],
        clicked: &[String],
        now: &[String],
    ) {
        match kind {
            SelectorKind::Edge | SelectorKind::AnyEntity => {
                self.note_clicked_edges(before, clicked, now);
            }
            SelectorKind::Face => self.note_clicked_faces(before, clicked, now),
            _ => {}
        }
    }

    fn expand_clicked_group(
        &mut self,
        field: &SelectorField,
        clicked: Vec<String>,
    ) -> Result<Vec<String>, String> {
        let group = self.with_edge_chain(field, clicked)?;
        let group = self.with_face_chain(field, group)?;
        self.places_of(&field.id, group)
    }

    pub(super) fn store_items(&mut self, field: &str, items: Vec<String>) -> Result<(), String> {
        let value = PanelValue::Selection(items.clone());
        if !self.has_tool() {
            self.assembly_viewport.set_items(field, items);
            let shown = self.shell.property_panel_mut().edit_field(field, value);
            let expected = || format!("field {field:?}: expected a field of the open panel");
            return shown.map(|_| ()).ok_or_else(expected);
        }
        let edited = self.workspace.edit_active_tool_field(field, value);
        if !edited.error.is_empty() {
            return Err(edited.error);
        }
        let noted = self.note_curved_end(field);
        let noted = noted.and(self.note_start_vertex(field));
        self.show_tool_panel();
        noted
    }

    fn wanted_item(&self, kind: SelectorKind) -> &'static str {
        let is_component =
            kind == SelectorKind::Body && self.is_active_kind(DocumentKind::Assembly);
        if is_component {
            "component"
        } else {
            kind_name(kind)
        }
    }

    pub(super) fn selected_items(&self, field: &str) -> Vec<String> {
        let Some(tool) = self.workspace.repl().active_tool() else {
            return self.assembly_viewport.items(field).to_vec();
        };
        match tool.commit_values().get(field) {
            Some(PanelValue::Selection(items)) => items.clone(),
            _ => Vec::new(),
        }
    }

    pub(super) fn show_tool_panel(&mut self) {
        let tool = self.workspace.repl().active_tool();
        if let Some(spec) = tool.map(|tool| tool.panel_spec()) {
            self.shell.update_property_panel(spec);
        }
    }

    /// The selector that the user activated takes the points of the next line.
    pub(super) fn tell_tool_focus(&mut self) {
        let focus = self.shell.property_panel().active_selector();
        if let Some(tool) = self.workspace.repl_mut().active_tool_mut() {
            tool.focus_selector(focus);
        }
    }

    /// Go to the next field that needs an item, when `field` has the items that it needs. With the
    /// option of the panel off, the clicks stay in `field` until the user selects another one.
    fn activate_next_selector(&mut self, field: &str) {
        let Some(spec) = self.shell.property_panel().active_spec() else {
            return;
        };
        if !goes_to_next_selector(spec) {
            let panel = self.shell.property_panel_mut();
            panel.set_active_selector(Some(field.to_owned()));
            return;
        }
        let fields = selector_fields(spec);
        let done = fields.iter().any(|it| it.id == field && it.is_satisfied());
        let next = fields.into_iter().find(|it| !it.is_satisfied());
        if let Some(next) = next.filter(|_| done) {
            let panel = self.shell.property_panel_mut();
            panel.set_active_selector(Some(next.id));
        }
    }
}

fn toggle_item_group(
    items: &mut Vec<String>,
    group: Vec<String>,
    most: Option<usize>,
) -> &'static str {
    let all_present = group.iter().all(|item| items.contains(item));
    items.retain(|item| !group.contains(item));
    if all_present {
        return "removed";
    }
    // A full selector takes the new items in place of its newest ones.
    items.truncate(most.unwrap_or(usize::MAX).saturating_sub(group.len()));
    items.extend(group);
    "selected"
}

/// Sweep has an option for this step (#4430). A panel without the option always goes on.
fn goes_to_next_selector(spec: &PropertyPanelSpec) -> bool {
    let mut controls = spec.sections.iter().flat_map(|section| &section.controls);
    controls
        .find_map(|control| match control {
            PanelControlSpec::Toggle { id, checked, .. } if id == OPTIMIZE_SINGLE => Some(*checked),
            _ => None,
        })
        .unwrap_or(true)
}

pub(super) fn selector_fields(spec: &PropertyPanelSpec) -> Vec<SelectorField> {
    spec.sections
        .iter()
        .flat_map(|section| &section.controls)
        .filter_map(selector_field_from_control)
        .collect()
}

fn selector_field_from_control(control: &PanelControlSpec) -> Option<SelectorField> {
    match control {
        PanelControlSpec::Selector {
            id,
            label,
            kind,
            min_count,
            max_count,
            selected_count,
        } => Some(SelectorField {
            id: id.clone(),
            label: label.clone(),
            kind: *kind,
            least: *min_count,
            most: *max_count,
            count: *selected_count,
        }),
        _ => None,
    }
}

pub(super) const fn kind_name(kind: SelectorKind) -> &'static str {
    match kind {
        SelectorKind::Face => "face",
        SelectorKind::Edge => "edge",
        SelectorKind::Vertex => "point",
        SelectorKind::Body => "body",
        SelectorKind::Profile => "closed profile",
        SelectorKind::SketchEntity => "sketch curve",
        SelectorKind::Axis => "work axis or sketch line",
        SelectorKind::WorkPlane => "work plane or planar face",
        SelectorKind::AnyEntity => "curve, edge, or face",
        SelectorKind::Boundary => "face, work plane, or point",
        SelectorKind::Place => "point or work plane",
        SelectorKind::Occurrence => "occurrence of the pattern",
    }
}

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    let [x, y, z] = std::array::from_fn(|i| a[i] - b[i]);
    x.hypot(y).hypot(z)
}

fn sketch_plane_from_browser_row(row: &str) -> Option<&str> {
    match row.trim() {
        "origin/plane/xy" | "XY Plane" | "XY" => Some("XY"),
        "origin/plane/xz" | "XZ Plane" | "XZ" => Some("XZ"),
        "origin/plane/yz" | "YZ Plane" | "YZ" => Some("YZ"),
        other if other.starts_with("plane/") => Some(other),
        other if other.starts_with("ucs/") && other.contains("/plane/") => Some(other),
        _ => None,
    }
}
