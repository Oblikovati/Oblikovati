// SPDX-License-Identifier: GPL-2.0-only
//! Clicks in the viewport that select items for a Part panel (#4308).
//!
//! The active tool owns the selected items. A click finds the item that the window shows at the
//! cursor, and a click that finds nothing changes nothing.

use super::{
    DesktopRuntime,
    part_panels::{point_hits_any_widget, sliceless_commit_refusal},
};
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec, SelectorKind};
use oblikovati_workspace::DocumentFiles;

/// A click at most this far from an edge, a curve, or a point selects it.
const PICK_RADIUS_PIXELS: i32 = 8;

/// One selector control of the open panel.
#[derive(Clone)]
struct SelectorField {
    id: String,
    label: String,
    kind: SelectorKind,
    least: usize,
    most: Option<usize>,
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
    /// Give a click to the active selector of the Part panel; false when the click is not for it.
    pub(super) fn try_route_part_viewport_click(&mut self, position: [i32; 2]) -> bool {
        let over_ui = self.frame.popup_open
            || point_hits_any_widget(&self.frame.accessible_widgets, position);
        let Some(kind) = self.part_panel.active_panel().filter(|_| !over_ui) else {
            return false;
        };
        if self.workspace.repl().active_tool().is_none() {
            self.status_message = sliceless_commit_refusal(kind);
            return true;
        }
        let Some(field) = self.selector_for_click() else {
            self.status_message = format!("{} has no selection field", kind.title());
            return true;
        };
        self.status_message = match self.item_at(field.kind, position) {
            Ok(Some(item)) => self.toggle_item(&field, item),
            Ok(None) => {
                let wanted = kind_name(field.kind);
                format!(
                    "{}: no {wanted} at this point. Select a {wanted}.",
                    field.label
                )
            }
            Err(reason) => reason,
        };
        true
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

    fn item_at(&mut self, kind: SelectorKind, at: [i32; 2]) -> Result<Option<String>, String> {
        let (ray, spans) = self.view_line_at(at)?;
        let (beside, _) = self.view_line_at([at[0] + PICK_RADIUS_PIXELS, at[1]])?;
        let aperture = [
            distance(ray.origin, beside.origin),
            distance(ray.direction, beside.direction),
        ];
        let line = [ray.origin, ray.direction];
        let found = self
            .workspace
            .pick_active_item(kind, line, &spans, aperture);
        found.map_err(|cause| cause.to_string())
    }

    /// Select `item`, or remove it when it is selected already. The answer is the status text.
    fn toggle_item(&mut self, field: &SelectorField, item: String) -> String {
        let mut items = self.selected_items(&field.id);
        let verb = match items.iter().position(|selected| *selected == item) {
            Some(index) => {
                items.remove(index);
                "removed"
            }
            None => {
                // A full selector takes the new item in place of its newest one.
                items.truncate(field.most.unwrap_or(usize::MAX).saturating_sub(1));
                items.push(item);
                "selected"
            }
        };
        let count = items.len();
        let edited = self
            .workspace
            .edit_active_tool_field(&field.id, PanelValue::Selection(items));
        if !edited.error.is_empty() {
            return edited.error;
        }
        self.show_tool_panel();
        self.activate_next_selector(&field.id);
        let wanted = kind_name(field.kind);
        format!("{}: {wanted} {verb}, {count} in the selection", field.label)
    }

    fn selected_items(&self, field: &str) -> Vec<String> {
        let tool = self.workspace.repl().active_tool();
        let values = tool.map(|tool| tool.commit_values()).unwrap_or_default();
        match values.get(field) {
            Some(PanelValue::Selection(items)) => items.clone(),
            _ => Vec::new(),
        }
    }

    fn show_tool_panel(&mut self) {
        let tool = self.workspace.repl().active_tool();
        if let Some(spec) = tool.map(|tool| tool.panel_spec()) {
            self.shell.update_property_panel(spec);
        }
    }

    /// Go to the next field that needs an item, when `field` has the items that it needs.
    fn activate_next_selector(&mut self, field: &str) {
        let panel = self.shell.property_panel();
        let fields = panel.active_spec().map(selector_fields).unwrap_or_default();
        let done = fields.iter().any(|it| it.id == field && it.is_satisfied());
        let next = fields.into_iter().find(|it| !it.is_satisfied());
        if let Some(next) = next.filter(|_| done) {
            let panel = self.shell.property_panel_mut();
            panel.set_active_selector(Some(next.id));
        }
    }
}

fn selector_fields(spec: &PropertyPanelSpec) -> Vec<SelectorField> {
    let controls = spec.sections.iter().flat_map(|section| &section.controls);
    let field = |control: &PanelControlSpec| match control {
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
    };
    controls.filter_map(field).collect()
}

const fn kind_name(kind: SelectorKind) -> &'static str {
    match kind {
        SelectorKind::Face => "face",
        SelectorKind::Edge => "edge",
        SelectorKind::Vertex => "point",
        SelectorKind::Body => "body",
        SelectorKind::Profile => "closed profile",
        SelectorKind::SketchEntity => "sketch curve",
        SelectorKind::Axis => "sketch line",
        SelectorKind::WorkPlane => "planar face",
        SelectorKind::AnyEntity => "curve, edge, or face",
    }
}

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    let [x, y, z] = std::array::from_fn(|i| a[i] - b[i]);
    x.hypot(y).hypot(z)
}
