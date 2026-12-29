// SPDX-License-Identifier: GPL-2.0-only
//! The preview of the feature that the open part panel makes or changes (#4432).

use super::{DesktopRuntime, scene_upload};
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec, ToolLaunchMode};
use oblikovati_foundation::{DocumentId, Instant};
use oblikovati_workspace::{DocumentFiles, WorkspaceDisplaySnapshot};
use std::{collections::BTreeMap, time::Duration};

/// Everything that can change the previewed model.
#[derive(Clone, Debug, PartialEq)]
struct PreviewKey {
    document: (DocumentId, u64),
    clipping: u64,
    command: String,
    mode: ToolLaunchMode,
    values: BTreeMap<String, PanelValue>,
}

/// The previewed input, and what the window knows about it.
#[derive(Default)]
pub(super) struct FeaturePreviewState {
    key: Option<PreviewKey>,
    drawn_for: Option<(DocumentId, String, ToolLaunchMode)>,
    changed_at: Option<Instant>,
    is_stale: bool,
    is_drawn: bool,
    /// The time that the last preview needed.
    cost: Duration,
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

    /// `None` when no panel makes a feature, or when the user turned the preview off.
    fn feature_preview_key(&self) -> Option<PreviewKey> {
        if !self.shell.property_panel().shows_preview() {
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
        })
    }

    fn draw_feature_preview(&mut self) -> Result<(), String> {
        if let Some(snapshot) = self.evaluate_feature_preview() {
            self.record_drawn_preview(&snapshot);
            return Ok(());
        }
        if self.keeps_preceding_preview() {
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
        self.show_scene_of(snapshot);
    }

    /// Keep the preceding valid preview visible while the same open panel only has a refused
    /// field value (for example, Revolve Angle A set to `0` in `revolve-03`).
    fn keeps_preceding_preview(&self) -> bool {
        if !self.is_same_drawn_panel() {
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

    fn evaluate_feature_preview(&mut self) -> Option<WorkspaceDisplaySnapshot> {
        let started = Instant::now();
        let preview = match self.frame.feature_preview.key {
            Some(_) => self.workspace.feature_preview(),
            None => Ok(None),
        };
        self.frame.feature_preview.cost = started.elapsed();
        match preview {
            Ok(snapshot) => snapshot,
            Err(cause) => {
                self.status_message = format!("No preview: {cause}");
                None
            }
        }
    }

    /// Draw a model that is not accepted yet.
    pub(super) fn show_scene_of(&mut self, snapshot: &WorkspaceDisplaySnapshot) {
        let scene = scene_upload::build_viewport_scene(snapshot);
        self.current_scene = self.clip_display_scene(scene);
        self.frame.scene_dirty = true;
    }

    /// Draw the model of the document in place of a preview, or after a change of the view that gives
    /// the document no new generation.
    pub(super) fn show_accepted_scene(&mut self) -> Result<(), String> {
        self.frame.last_scene_stamp = None;
        self.sync_display_from_workspace().map(drop)
    }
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
