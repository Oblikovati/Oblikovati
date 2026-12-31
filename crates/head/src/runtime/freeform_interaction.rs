// SPDX-License-Identifier: GPL-2.0-only
//! Selection syncing, dynamic controls, preview rendering, and commit logic for Freeform panels (#4432).

pub(super) mod preview;
mod view_picks;

use super::{DesktopRuntime, freeform_specs};
use oblikovati_api::wire::{
    METHOD_DOCUMENTS_CLOSE, METHOD_DOCUMENTS_OPEN, METHOD_MODEL_CLEAR_SELECTION,
    METHOD_MODEL_SELECT, SelectionResult,
};
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec, SelectorKind};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn sync_head_contextual_panel_selection(&mut self, method: &str, reply: &[u8]) {
        if matches!(
            method,
            METHOD_MODEL_CLEAR_SELECTION | METHOD_DOCUMENTS_OPEN | METHOD_DOCUMENTS_CLOSE
        ) {
            self.frame.pending_freeform_refs.clear();
            if method != METHOD_MODEL_CLEAR_SELECTION {
                self.frame.analysis_study.reset();
            }
        } else if method == METHOD_MODEL_SELECT
            && let Ok(sel) = serde_json::from_slice::<SelectionResult>(reply)
        {
            let refs = sel.refs.unwrap_or_default();
            if !refs.is_empty() && self.active_sketch_tool().as_deref() == Some("Sketch.Stretch") {
                self.status_message = "Click to continue".into();
            }
            self.record_or_apply_freeform_refs(refs);
        }
    }

    fn record_or_apply_freeform_refs(&mut self, refs: Vec<String>) {
        if !self.is_head_owned_contextual_panel() {
            self.frame.pending_freeform_refs = refs;
            self.frame.freeform_refs_document = None;
            return;
        }
        let known = &mut self.frame.pending_freeform_refs;
        let is_new = |item: &&String| !known.contains(item);
        let new: Vec<String> = refs.iter().filter(is_new).cloned().collect();
        known.extend_from_slice(&new);
        // A Freeform panel adds to its selection, thus an item that it has already counts once.
        let adds = self.active_freeform_command();
        self.give_refs_to_freeform_panel();
        self.apply_refs_to_freeform_panel(if adds { &new } else { &refs });
    }

    /// The refs end when their panel goes away, thus the next panel does not start with them.
    fn give_refs_to_freeform_panel(&mut self) {
        if self.active_freeform_command() {
            self.frame.freeform_refs_document = self.workspace.active_document_id();
        }
    }

    /// Another document has other cages, thus the open panel starts again without items.
    fn drop_refs_of_other_document(&mut self) {
        let owner = self.frame.freeform_refs_document;
        if owner.is_none() || owner == self.workspace.active_document_id() {
            return;
        }
        self.forget_freeform_refs();
        let spec = self.shell.property_panel().active_spec().cloned();
        if let Some(mut spec) = spec.filter(is_freeform) {
            let slots = collect_selectors(&spec).into_iter();
            apply_selector_counts(&mut spec, &slots.map(|slot| (slot.0, 0)).collect());
            self.shell.update_property_panel(spec);
        }
    }

    fn forget_freeform_refs(&mut self) {
        self.frame.pending_freeform_refs.clear();
        self.frame.freeform_refs_document = None;
    }

    fn active_freeform_command(&self) -> bool {
        let spec = self.shell.property_panel().active_spec();
        spec.is_some_and(is_freeform)
    }

    /// Put an item into the selection of the open Freeform panel, or take it out.
    fn toggle_freeform_ref(&mut self, item: String) {
        let known = &mut self.frame.pending_freeform_refs;
        let Some(at) = known.iter().position(|other| *other == item) else {
            return self.record_or_apply_freeform_refs(vec![item]);
        };
        known.remove(at);
        let panel = self.shell.property_panel();
        let Some(mut spec) = panel.active_spec().cloned() else {
            return;
        };
        let slots = collect_selectors(&spec);
        let slot = self.frame.freeform_preview.selector_of(&item);
        let slot = slot.map(str::to_owned).or_else(|| {
            pick_selector_for_ref(&spec.command_id, &slots, panel.active_selector(), &item)
        });
        if let Some(slot) = slot {
            take_from_selector(&mut spec, &slot);
        }
        self.shell.update_property_panel(spec);
    }

    pub(super) fn consume_pending_freeform_refs(&mut self) {
        // An earlier panel took these refs, and it is not open now.
        if self.frame.freeform_refs_document.is_some() {
            self.forget_freeform_refs();
        }
        self.give_refs_to_freeform_panel();
        let refs = self.frame.pending_freeform_refs.clone();
        if !refs.is_empty() {
            self.apply_refs_to_freeform_panel(&refs);
        }
    }

    fn apply_refs_to_freeform_panel(&mut self, refs: &[String]) {
        let Some(mut spec) = self.shell.property_panel().active_spec().cloned() else {
            return;
        };
        let active = self
            .shell
            .property_panel()
            .active_selector()
            .map(str::to_owned);
        self.record_analysis_refs(refs);
        let next_active = self.route_refs(&mut spec, active.as_deref(), refs);
        self.update_freeform_selection_status(&spec);
        self.shell.update_property_panel(spec);
        if let Some(id) = next_active {
            self.shell
                .property_panel_mut()
                .set_active_selector(Some(id));
        }
    }

    /// Count the items in the panel, and give the selection that needs the next item.
    fn route_refs(
        &mut self,
        spec: &mut PropertyPanelSpec,
        active: Option<&str>,
        refs: &[String],
    ) -> Option<String> {
        let taken = route_refs_into_spec(spec, active, refs);
        self.frame.freeform_preview.keep_selectors(taken);
        next_unfilled_selector(spec).filter(|_| !refs.is_empty())
    }

    fn update_freeform_selection_status(&mut self, spec: &PropertyPanelSpec) {
        if spec.command_id == "Freeform.Symmetry"
            && selector_count(spec, "face1") > 0
            && selector_count(spec, "face2") == 0
        {
            self.status_message = "Select a face on the opposite side".into();
        }
    }

    pub(super) fn on_head_contextual_panel_field_changed(
        &mut self,
        field_id: &str,
        value: &PanelValue,
    ) {
        if self.edit_mirror_panel(field_id, value)
            || self.edit_badge_panel(field_id, value)
            || self.edit_locator_panel(field_id, value)
            || self.on_analysis_field_changed(field_id, value)
        {
            return;
        }
        let Some(mut spec) = self.shell.property_panel().active_spec().cloned() else {
            return;
        };
        let mut activate = None;
        if apply_contextual_field_edit(&mut spec, field_id, value, &mut activate) {
            self.finish_contextual_field_edit(spec, field_id, activate);
        }
    }

    fn finish_contextual_field_edit(
        &mut self,
        spec: PropertyPanelSpec,
        field_id: &str,
        activate: Option<String>,
    ) {
        self.shell.update_property_panel(spec);
        if field_id == "edit" {
            self.shell.property_panel_mut().clear_diagnostics();
        }
        if let Some(sel_id) = activate {
            self.shell
                .property_panel_mut()
                .set_active_selector(Some(sel_id));
        }
    }
}

/// Count the items in the selections of the panel. It gives each item with its selection.
fn route_refs_into_spec(
    spec: &mut PropertyPanelSpec,
    active: Option<&str>,
    refs: &[String],
) -> Vec<(String, String)> {
    let slots = collect_selectors(spec);
    let mut counts = selected_before(spec, &slots);
    let mut taken = Vec::new();
    for item in refs {
        if let Some(id) = pick_selector_for_ref(&spec.command_id, &slots, active, item) {
            *counts.entry(id.clone()).or_default() += 1;
            taken.push((item.clone(), id));
        }
    }
    apply_selector_counts(spec, &counts);
    taken
}

fn is_freeform(spec: &PropertyPanelSpec) -> bool {
    spec.command_id.starts_with("Freeform.")
}

/// The numbers to which new items are added. An Analysis panel starts again with each selection.
fn selected_before(
    spec: &PropertyPanelSpec,
    slots: &[(String, SelectorKind, usize, usize)],
) -> std::collections::BTreeMap<String, usize> {
    let kept = slots.iter().filter(|_| is_freeform(spec));
    kept.map(|slot| (slot.0.clone(), slot.3)).collect()
}

/// The selection fields of the panel with the kind of item that each takes.
fn selector_kinds(spec: &PropertyPanelSpec) -> Vec<(String, SelectorKind)> {
    let slots = collect_selectors(spec).into_iter();
    slots.map(|slot| (slot.0, slot.1)).collect()
}

fn take_from_selector(spec: &mut PropertyPanelSpec, target_id: &str) {
    let left = selector_count(spec, target_id).saturating_sub(1);
    let counts = [(target_id.to_owned(), left)].into();
    apply_selector_counts(spec, &counts);
}

fn collect_selectors(spec: &PropertyPanelSpec) -> Vec<(String, SelectorKind, usize, usize)> {
    spec.sections
        .iter()
        .flat_map(|s| &s.controls)
        .filter_map(|c| match c {
            PanelControlSpec::Selector {
                id,
                kind,
                min_count,
                selected_count,
                ..
            } => Some((id.clone(), *kind, *min_count, *selected_count)),
            _ => None,
        })
        .collect()
}

fn pick_selector_for_ref(
    command_id: &str,
    slots: &[(String, SelectorKind, usize, usize)],
    active: Option<&str>,
    item: &str,
) -> Option<String> {
    if command_id == "Freeform.MatchEdge" {
        let target_id = if item.starts_with("freeform/") {
            "freeform_edge"
        } else {
            "target"
        };
        return slots.iter().find(|s| s.0 == target_id).map(|s| s.0.clone());
    }
    pick_matching_slot(slots, active, infer_ref_kind(item))
}

fn pick_matching_slot(
    slots: &[(String, SelectorKind, usize, usize)],
    active: Option<&str>,
    kind: SelectorKind,
) -> Option<String> {
    if let Some(act) = active
        && slots.iter().any(|s| s.0 == act && kind_matches(s.1, kind))
    {
        return Some(act.to_owned());
    }
    slots
        .iter()
        .find(|s| kind_matches(s.1, kind) && s.3 < s.2.max(1))
        .or_else(|| slots.iter().find(|s| kind_matches(s.1, kind)))
        .map(|s| s.0.clone())
}

fn infer_ref_kind(item: &str) -> SelectorKind {
    if item.starts_with("origin/plane/") || item.starts_with("plane/") {
        SelectorKind::WorkPlane
    } else if item.starts_with("origin/axis/") || item.starts_with("axis/") {
        SelectorKind::Axis
    } else if item.contains("/vertex/") {
        SelectorKind::Vertex
    } else if item.contains("/edge/") {
        SelectorKind::Edge
    } else if item.contains("/face/") {
        SelectorKind::Face
    } else {
        SelectorKind::Body
    }
}

fn kind_matches(slot: SelectorKind, item: SelectorKind) -> bool {
    slot == item
        || (slot == SelectorKind::Face && item == SelectorKind::Edge)
        || (slot == SelectorKind::Edge && item == SelectorKind::Face)
}

fn apply_selector_counts(
    spec: &mut PropertyPanelSpec,
    counts: &std::collections::BTreeMap<String, usize>,
) {
    for section in &mut spec.sections {
        for ctrl in &mut section.controls {
            if let PanelControlSpec::Selector {
                id, selected_count, ..
            } = ctrl
                && let Some(&n) = counts.get(id)
            {
                *selected_count = n;
            }
        }
    }
}

fn next_unfilled_selector(spec: &PropertyPanelSpec) -> Option<String> {
    spec.sections
        .iter()
        .flat_map(|s| &s.controls)
        .find_map(|c| match c {
            PanelControlSpec::Selector {
                id,
                min_count,
                selected_count,
                ..
            } if *selected_count < *min_count => Some(id.clone()),
            _ => None,
        })
}

fn selector_count(spec: &PropertyPanelSpec, target_id: &str) -> usize {
    spec.sections
        .iter()
        .flat_map(|s| &s.controls)
        .find_map(|c| match c {
            PanelControlSpec::Selector {
                id, selected_count, ..
            } if id == target_id => Some(*selected_count),
            _ => None,
        })
        .unwrap_or(0)
}

fn update_flatten_spec(
    spec: &mut PropertyPanelSpec,
    field_id: &str,
    value: &PanelValue,
    activate: &mut Option<String>,
) -> bool {
    if field_id != "direction" {
        return false;
    }
    let want_plane = matches!(
        value,
        PanelValue::Choice(s) | PanelValue::Text(s) if s == "Parallel Plane"
    );
    toggle_dynamic_selector(
        spec,
        want_plane,
        ("plane", "Plane", SelectorKind::WorkPlane),
        activate,
    )
}

fn update_thicken_spec(
    spec: &mut PropertyPanelSpec,
    field_id: &str,
    value: &PanelValue,
    activate: &mut Option<String>,
) -> bool {
    if field_id != "direction" {
        return false;
    }
    let want_axis = matches!(
        value,
        PanelValue::Choice(s) | PanelValue::Text(s) if s == "Axis"
    );
    toggle_dynamic_selector(
        spec,
        want_axis,
        ("axis", "Axis", SelectorKind::Axis),
        activate,
    )
}

fn apply_contextual_field_edit(
    spec: &mut PropertyPanelSpec,
    field_id: &str,
    value: &PanelValue,
    activate: &mut Option<String>,
) -> bool {
    match spec.command_id.as_str() {
        "Freeform.Flatten" => update_flatten_spec(spec, field_id, value, activate),
        "Freeform.Thicken" => update_thicken_spec(spec, field_id, value, activate),
        "Freeform.InsertEdge" => update_insert_edge_spec(spec, field_id, value),
        "Freeform.MatchEdge" => update_match_edge_spec(spec, field_id, value),
        "Freeform.Mirror" | "Freeform.WeldVertices" => enable_tolerance(spec, field_id, value),
        _ => false,
    }
}

/// A tolerance has no effect while the field beside it does not ask for a weld with one.
fn enable_tolerance(spec: &mut PropertyPanelSpec, field_id: &str, value: &PanelValue) -> bool {
    let (tolerance, enabled) = match (field_id, value) {
        ("weld", PanelValue::Toggle(welds)) => ("weld_tolerance", *welds),
        ("mode", PanelValue::Choice(mode) | PanelValue::Text(mode)) => {
            ("tolerance", mode == freeform_specs::WELD_TO_TOLERANCE)
        }
        _ => return false,
    };
    spec.set_enabled(tolerance, enabled);
    true
}

fn toggle_dynamic_selector(
    spec: &mut PropertyPanelSpec,
    show: bool,
    (id, label, kind): (&str, &str, SelectorKind),
    activate: &mut Option<String>,
) -> bool {
    let Some(sec) = spec.sections.first_mut() else {
        return false;
    };
    let exists = sec.controls.iter().any(|c| c.id() == id);
    if show && !exists {
        sec.controls
            .push(freeform_specs::selector(id, label, kind, 1));
        *activate = Some(id.to_owned());
    } else if !show && exists {
        sec.controls.retain(|c| c.id() != id);
    }
    show != exists
}

fn update_insert_edge_spec(
    spec: &mut PropertyPanelSpec,
    field_id: &str,
    value: &PanelValue,
) -> bool {
    let PanelValue::Text(loc) = value else {
        return false;
    };
    if field_id != "location" {
        return false;
    }
    set_note_text(spec, "location_readout", format!("Location: {loc}"))
}

fn update_match_edge_spec(
    spec: &mut PropertyPanelSpec,
    field_id: &str,
    _value: &PanelValue,
) -> bool {
    if field_id == "edit" {
        clear_match_edge_failure(spec);
        return true;
    }
    false
}

fn clear_match_edge_failure(spec: &mut PropertyPanelSpec) {
    if let Some(section) = spec.sections.first_mut() {
        section
            .controls
            .retain(|c| c.id() != "match_error" && c.id() != "edit");
    }
}

fn set_note_text(spec: &mut PropertyPanelSpec, target_id: &str, next: String) -> bool {
    for section in &mut spec.sections {
        for ctrl in &mut section.controls {
            if let PanelControlSpec::Note { id, text } = ctrl
                && id == target_id
            {
                *text = next;
                return true;
            }
        }
    }
    false
}
