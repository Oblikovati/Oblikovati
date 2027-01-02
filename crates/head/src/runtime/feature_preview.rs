// SPDX-License-Identifier: GPL-2.0-only
//! The preview of the feature that the open part panel makes or changes (#4432).

use super::DesktopRuntime;
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec, ToolLaunchMode};
use oblikovati_foundation::{Defect, DocumentId, Instant};
use oblikovati_workspace::{DocumentFiles, WorkspaceDisplaySnapshot};
use std::{
    collections::{BTreeMap, BTreeSet},
    time::Duration,
};

/// Everything that can change the previewed model.
#[derive(Clone, Debug, PartialEq)]
struct PreviewKey {
    document: (DocumentId, u64),
    clipping: u64,
    command: String,
    mode: ToolLaunchMode,
    values: BTreeMap<String, PanelValue>,
    /// The user wants to see the result in the view.
    is_shown: bool,
}

/// The previewed input, and what the window knows about it.
#[derive(Default)]
pub(super) struct FeaturePreviewState {
    key: Option<PreviewKey>,
    drawn_for: Option<(DocumentId, String, ToolLaunchMode)>,
    /// The drawn faces that the feature makes or changes.
    changed_faces: BTreeSet<usize>,
    changed_at: Option<Instant>,
    is_stale: bool,
    is_drawn: bool,
    /// The time that the last preview needed.
    cost: Duration,
    /// The reason why the values of the panel make no feature.
    refusal: Option<String>,
    /// The selected items that stop the feature in the kernel.
    defects: Vec<Defect>,
    /// What the user must know of the previewed result.
    result_lines: Vec<String>,
    /// The demand of the panel that the previewed result does not obey.
    result_fault: Option<String>,
    /// The fields that are red because of `defects`.
    marked_fields: BTreeSet<String>,
}

impl FeaturePreviewState {
    /// The input changed, but the view does not show it yet.
    #[cfg(test)]
    pub(super) fn is_waiting(&self) -> bool {
        self.is_stale
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Draw the model with the feature of the open panel. An input that makes no feature gives the
    /// accepted model again.
    ///
    /// After a slow preview, the next one waits for the same time without a change. Thus the user
    /// can type a value without a stop at each key.
    pub(super) fn refresh_feature_preview(&mut self) -> Result<(), String> {
        if self.refresh_freeform_preview()? {
            return Ok(());
        }
        self.offer_workspace_preview();
        self.refresh_handles();
        self.offer_edge_chain();
        self.refresh_evaluations();
        let drawn = self.refresh_workspace_preview();
        // The panel gets new fields after each change, and these do not have the reason.
        let refusal = self.frame.feature_preview.refusal.as_deref();
        self.shell.property_panel_mut().set_refusal(refusal);
        let fields = self.fields_with_defects();
        let state = &mut self.frame.feature_preview;
        let panel = self.shell.property_panel_mut();
        panel.set_result_lines(&state.result_lines);
        panel.set_result_fault(state.result_fault.as_deref());
        panel.set_defects(&state.defects, fields, &mut state.marked_fields);
        drawn
    }

    /// Measure again what the view shows about the model.
    fn refresh_evaluations(&mut self) {
        self.refresh_badges();
        self.refresh_locators();
        self.refresh_subdiv_check();
        self.refresh_dynamic_section();
        self.refresh_cross_sections();
    }

    /// The edges and the faces that stop the previewed feature. The view draws
    /// them red (#4405).
    pub(super) fn defective_items(&self) -> Vec<String> {
        let defects = self.frame.feature_preview.defects.iter();
        defects.map(|defect| defect.entity.clone()).collect()
    }

    /// The selection fields of the open panel that have one of the defective items.
    fn fields_with_defects(&self) -> BTreeSet<String> {
        let items = self.defective_items();
        let tool = self.workspace.repl().active_tool();
        let Some(tool) = tool.filter(|_| !items.is_empty()) else {
            return BTreeSet::new();
        };
        let has_defect = |value: &PanelValue| match value {
            PanelValue::Selection(all) => all.iter().any(|it| names_one_of(it, &items)),
            _ => false,
        };
        let fields = tool.commit_values().into_iter();
        let marked = fields.filter(|(_, value)| has_defect(value));
        marked.map(|(field, _)| field).collect()
    }

    fn refresh_workspace_preview(&mut self) -> Result<(), String> {
        let key = self.feature_preview_key();
        let state = &mut self.frame.feature_preview;
        if state.key != key {
            state.key = key;
            state.is_stale = true;
            state.changed_at = Some(Instant::now());
        }
        let waits = state.changed_at.is_some_and(|at| at.elapsed() < state.cost);
        if !state.is_stale || (waits && state.key.is_some()) {
            return Ok(());
        }
        state.is_stale = false;
        self.draw_feature_preview()
    }

    fn offer_workspace_preview(&mut self) {
        if self.workspace.panel_changes_bodies() {
            self.shell.property_panel_mut().offer_preview();
            self.show_presets();
        }
    }

    /// `None` when no panel makes a feature.
    fn feature_preview_key(&self) -> Option<PreviewKey> {
        let is_shown = self.shell.property_panel().shows_preview();
        if !is_shown && !self.workspace.panel_changes_bodies() {
            return None;
        }
        let tool = self.workspace.repl().active_tool()?;
        let document = self.workspace.active_document()?;
        Some(PreviewKey {
            document: (document.id(), document.generation()),
            clipping: self.workspace.live_clipping().1,
            command: tool.command_id().to_owned(),
            mode: tool.launch_mode(),
            values: tool.commit_values(),
            is_shown,
        })
    }

    fn draw_feature_preview(&mut self) -> Result<(), String> {
        if let Some(snapshot) = self.evaluate_feature_preview() {
            self.record_drawn_preview(&snapshot);
            return Ok(());
        }
        if self.keeps_preceding_preview() {
            self.dot_preceding_preview();
            return Ok(());
        }
        let was_drawn = std::mem::replace(&mut self.frame.feature_preview.is_drawn, false);
        self.frame.feature_preview.drawn_for = None;
        if was_drawn {
            self.show_accepted_scene()?;
        }
        Ok(())
    }

    fn record_drawn_preview(&mut self, snapshot: &WorkspaceDisplaySnapshot) {
        self.frame.feature_preview.is_drawn = true;
        self.frame.feature_preview.drawn_for = self
            .frame
            .feature_preview
            .key
            .as_ref()
            .map(|k| (k.document.0, k.command.clone(), k.mode));
        self.frame.feature_preview.changed_faces = changed_faces(snapshot);
        self.show_scene_of(snapshot);
    }

    /// The view keeps the last valid result, and its edges are dotted, because the values of the
    /// panel do not make it (#4405).
    fn dot_preceding_preview(&mut self) {
        let old = self.frame.feature_preview.changed_faces.iter();
        self.current_scene.dotted_faces.extend(old);
        self.frame.scene_dirty = true;
    }

    /// Keep the preceding valid preview visible while the same open panel only has a refused
    /// field value (for example, Revolve Angle A set to `0` in `revolve-03`).
    fn keeps_preceding_preview(&self) -> bool {
        if !self.is_same_drawn_panel() || !self.wants_preview() {
            return false;
        }
        self.workspace.repl().active_tool().is_some_and(|tool| {
            let spec = tool.panel_spec();
            !spec.refused_fields.is_empty() && selectors_satisfied(&spec)
        })
    }

    fn is_same_drawn_panel(&self) -> bool {
        let state = &self.frame.feature_preview;
        let (true, Some(key), Some((doc, cmd, mode))) =
            (state.is_drawn, &state.key, &state.drawn_for)
        else {
            return false;
        };
        *doc == key.document.0 && cmd == &key.command && *mode == key.mode
    }

    fn wants_preview(&self) -> bool {
        let key = self.frame.feature_preview.key.as_ref();
        key.is_some_and(|key| key.is_shown)
    }

    fn evaluate_feature_preview(&mut self) -> Option<WorkspaceDisplaySnapshot> {
        let started = Instant::now();
        let preview = match self.wants_preview() {
            true => self.workspace.feature_preview(),
            false => Ok(None),
        };
        self.keep_preview_refusal(preview.is_err());
        self.keep_result(preview.as_ref().ok().and_then(Option::as_ref));
        self.frame.feature_preview.cost = started.elapsed();
        match preview {
            Ok(snapshot) => snapshot,
            Err(cause) => {
                self.status_message = format!("No preview: {cause}");
                None
            }
        }
    }

    /// Keep what the feature measured, and what the view shows beside it.
    fn keep_result(&mut self, shown: Option<&WorkspaceDisplaySnapshot>) {
        let result = shown.map(|it| (it.result_notes.clone(), it.result_display.clone()));
        let (notes, display) = result.unwrap_or_default();
        let state = &mut self.frame.feature_preview;
        (state.result_lines, state.result_fault) = (notes.lines, notes.fault);
        self.show_result_display(display);
    }

    /// Keep why the open panel has no result, and which selected items stop it.
    fn keep_preview_refusal(&mut self, has_failed: bool) {
        // The search for a reason evaluates the part again, and the defects are then gone.
        let defects = match has_failed {
            true => self.workspace.preview_defects(),
            false => Vec::new(),
        };
        let has_reason = has_failed || !self.wants_preview();
        let refusal = has_reason.then(|| self.workspace.panel_refusal());
        let refusal = refusal.flatten();
        // Values that describe no feature did not reach the kernel, thus it named no item.
        self.frame.feature_preview.defects = match refusal.is_none() {
            true => defects,
            false => Vec::new(),
        };
        self.frame.feature_preview.refusal = refusal;
    }

    /// Draw a model that is not accepted yet.
    pub(super) fn show_scene_of(&mut self, snapshot: &WorkspaceDisplaySnapshot) {
        self.current_scene = self.dressed_scene(snapshot);
        self.frame.scene_dirty = true;
    }

    /// Draw the model of the document in place of a preview, or after a change of the view that gives
    /// the document no new generation.
    pub(super) fn show_accepted_scene(&mut self) -> Result<(), String> {
        self.frame.last_scene_stamp = None;
        self.sync_display_from_workspace().map(drop)
    }
}

fn changed_faces(snapshot: &WorkspaceDisplaySnapshot) -> BTreeSet<usize> {
    let faces = snapshot.faces.iter().enumerate();
    let changed = faces.filter(|(_, face)| WorkspaceDisplaySnapshot::is_changed_face(face));
    changed.map(|(index, _)| index).collect()
}

/// A field can have the reference key of an edge with or without the kind before it.
fn names_one_of(item: &str, defective: &[String]) -> bool {
    let key = |text: &str| text.rsplit(':').next().map(str::to_owned);
    defective.iter().any(|it| key(it) == key(item))
}

fn selectors_satisfied(spec: &PropertyPanelSpec) -> bool {
    spec.sections
        .iter()
        .flat_map(|section| &section.controls)
        .all(|control| match control {
            PanelControlSpec::Selector {
                selected_count,
                min_count,
                ..
            } => *selected_count >= *min_count,
            _ => true,
        })
}
