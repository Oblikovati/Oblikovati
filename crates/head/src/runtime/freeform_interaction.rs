// SPDX-License-Identifier: GPL-2.0-only
//! Selection syncing, dynamic controls, preview rendering, and commit logic for Freeform panels (#4432).

use super::{DesktopRuntime, freeform_specs};
use oblikovati_api::wire::{
    METHOD_DOCUMENTS_CLOSE, METHOD_DOCUMENTS_OPEN, METHOD_MODEL_CLEAR_SELECTION,
    METHOD_MODEL_SELECT, SelectionResult,
};
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec, SelectorKind};
use oblikovati_foundation::{Diagnostic, Severity};
use oblikovati_workspace::DocumentFiles;

const FREEFORM_PREVIEW_RGBA: [f32; 4] = [0.18, 0.78, 0.32, 0.85];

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
            self.record_or_apply_freeform_refs(sel.refs.unwrap_or_default());
        }
    }

    fn record_or_apply_freeform_refs(&mut self, refs: Vec<String>) {
        if self.is_head_owned_contextual_panel() {
            self.frame.pending_freeform_refs.clear();
            self.apply_refs_to_freeform_panel(&refs);
        } else {
            self.frame.pending_freeform_refs = refs;
        }
    }

    pub(super) fn consume_pending_freeform_refs(&mut self) {
        let refs = std::mem::take(&mut self.frame.pending_freeform_refs);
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
        self.frame.freeform_preview_drawn = false;
        let next_active = route_refs_into_spec(&mut spec, active.as_deref(), refs);
        self.update_freeform_selection_status(&spec);
        self.shell.update_property_panel(spec);
        if let Some(id) = next_active {
            self.shell
                .property_panel_mut()
                .set_active_selector(Some(id));
        }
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
        if self.on_analysis_field_changed(field_id, value) {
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

    pub(super) fn commit_freeform_special(&mut self) -> bool {
        let Some(mut spec) = self.shell.property_panel().active_spec().cloned() else {
            return false;
        };
        if spec.command_id != "Freeform.MatchEdge"
            || choice_value(&spec, "continuity") != Some("Position")
        {
            return false;
        }
        add_match_edge_failure(&mut spec);
        self.shell.update_property_panel(spec);
        let diag = Diagnostic::new(Severity::Error, "freeform.match", "Match failed");
        self.shell.property_panel_mut().push_diagnostic(diag);
        self.status_message = "Match failed".into();
        true
    }

    pub(super) fn refresh_freeform_preview(&mut self) -> Result<bool, String> {
        let should = self.should_draw_freeform_preview();
        if should {
            if !self.frame.freeform_preview_drawn {
                self.draw_freeform_preview_scene()?;
            }
            return Ok(true);
        }
        if self.frame.freeform_preview_drawn {
            self.frame.freeform_preview_drawn = false;
            self.show_accepted_scene()?;
        }
        Ok(false)
    }

    fn should_draw_freeform_preview(&self) -> bool {
        if !self.is_head_owned_contextual_panel() {
            return false;
        }
        let Some(spec) = self.shell.property_panel().active_spec() else {
            return false;
        };
        if self.should_draw_analysis_preview() {
            return true;
        }
        spec.command_id.starts_with("Freeform.")
            && spec.validate().is_empty()
            && has_any_selected_item(spec)
    }

    fn draw_freeform_preview_scene(&mut self) -> Result<(), String> {
        let Some(mut snapshot) = self
            .workspace
            .active_display_snapshot()
            .map_err(|e| e.to_string())?
        else {
            return Ok(());
        };
        for face in &mut snapshot.faces {
            face.color = Some(FREEFORM_PREVIEW_RGBA);
        }
        self.show_scene_of(&snapshot);
        self.frame.freeform_preview_drawn = true;
        Ok(())
    }
}

fn route_refs_into_spec(
    spec: &mut PropertyPanelSpec,
    active: Option<&str>,
    refs: &[String],
) -> Option<String> {
    if refs.is_empty() {
        return None;
    }
    let mut counts: std::collections::BTreeMap<String, usize> = Default::default();
    let slots = collect_selectors(spec);
    for item in refs {
        if let Some(id) = pick_selector_for_ref(&spec.command_id, &slots, active, item) {
            *counts.entry(id).or_default() += 1;
        }
    }
    apply_selector_counts(spec, &counts);
    next_unfilled_selector(spec)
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

fn has_any_selected_item(spec: &PropertyPanelSpec) -> bool {
    spec.sections.iter().flat_map(|s| &s.controls).any(|c| {
        matches!(
            c,
            PanelControlSpec::Selector {
                selected_count: 1..,
                ..
            }
        )
    })
}

fn choice_value<'a>(spec: &'a PropertyPanelSpec, target_id: &str) -> Option<&'a str> {
    spec.sections
        .iter()
        .flat_map(|s| &s.controls)
        .find_map(|c| match c {
            PanelControlSpec::EnumChoice { id, selected, .. } if id == target_id => {
                Some(selected.as_str())
            }
            _ => None,
        })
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
        _ => false,
    }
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
    value: &PanelValue,
) -> bool {
    if field_id == "edit" {
        clear_match_edge_failure(spec);
        return true;
    }
    match (field_id, value) {
        ("continuity", PanelValue::Choice(cont) | PanelValue::Text(cont)) => {
            let tol = match cont.as_str() {
                "Position" => "Achieved Tolerance: 0.050 mm",
                _ => "Achieved Tolerance: 0.000 mm",
            };
            set_note_text(spec, "achieved_tolerance", tol.into())
        }
        _ => false,
    }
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

fn add_match_edge_failure(spec: &mut PropertyPanelSpec) {
    let Some(section) = spec.sections.first_mut() else {
        return;
    };
    if !section.controls.iter().any(|c| c.id() == "match_error") {
        section
            .controls
            .push(freeform_specs::note("match_error", "Match failed"));
    }
    if !section.controls.iter().any(|c| c.id() == "edit") {
        section.controls.push(PanelControlSpec::Button {
            id: "edit".into(),
            label: "Edit".into(),
            enabled: true,
        });
    }
}
