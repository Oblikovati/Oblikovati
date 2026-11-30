// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Part Modify Copy Object Properties and Composite Redefine panel (#3918).
mod controls;
mod types;
pub use types::{
    GuiCopyObjectAction, GuiCopyObjectEditSeed, GuiCopyObjectPick, GuiCopyObjectPickMode,
    GuiCopyObjectPreview, GuiCopyObjectPreviewState, GuiCopyObjectRequest,
};

use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::icons::GuiRibbonIcons;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
use controls::{CopyObjectControlsState, draw_controls};
use imgui::Ui;
use oblikovati_model::feature::{
    FeatureId,
    copy_object::{CopyObjectMethod, CopyObjectOutput},
};

const WINDOW_TITLE: &str = "Copy Object";

/// Dockable Copy Object Properties panel (also serves Composite Redefine).
pub(crate) struct CopyObjectDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    generation: u64,
    feature: Option<FeatureId>,
    redefine_title: Option<String>,
    source_bodies: Vec<Vec<u8>>,
    method: CopyObjectMethod,
    output: CopyObjectOutput,
    existing_target: Option<Vec<u8>>,
    delete_original: bool,
    pick_mode: GuiCopyObjectPickMode,
    preview_hidden: bool,
    presets_shown: bool,
    last_pick_sequence: u64,
    last_preview_request: Option<GuiCopyObjectRequest>,
}

impl Default for CopyObjectDialog {
    fn default() -> Self {
        Self {
            dock: Default::default(),
            document: None,
            generation: 0,
            feature: None,
            redefine_title: None,
            source_bodies: Vec::new(),
            method: CopyObjectMethod::CreateObject,
            output: CopyObjectOutput::Surface,
            existing_target: None,
            delete_original: true,
            pick_mode: GuiCopyObjectPickMode::Bodies,
            preview_hidden: false,
            presets_shown: false,
            last_pick_sequence: 0,
            last_preview_request: None,
        }
    }
}

impl DockableWindow for CopyObjectDialog {}

impl CopyObjectDialog {
    /// Register the Copy Object dockable window with the lifecycle owner.
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>(WINDOW_TITLE, &self.dock)
    }

    /// Open Copy Object in create mode or Redefine mode for an existing composite/copy feature.
    pub(crate) fn open(
        &mut self,
        state: &GuiCommandState,
        redefine: Option<FeatureId>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(document) = state.document else {
            return;
        };
        let generation = state.document_generation.unwrap_or(0);
        self.document = Some(document);
        self.generation = generation;
        self.feature = redefine;
        self.source_bodies.clear();
        self.existing_target = None;
        self.delete_original = true;
        self.pick_mode = GuiCopyObjectPickMode::Bodies;
        self.preview_hidden = false;
        self.last_preview_request = None;
        self.last_pick_sequence = state
            .copy_object_pick
            .as_ref()
            .map_or(0, |pick| pick.sequence);

        if let Some(feature_id) = redefine {
            let seed = state
                .browser
                .as_ref()
                .and_then(|browser| browser.copy_object_edits.get(&feature_id));
            self.redefine_title = Some(
                seed.map(|s| s.feature_name.clone())
                    .unwrap_or_else(|| WINDOW_TITLE.to_string()),
            );
            self.method = seed.map_or(CopyObjectMethod::CreateObject, |s| s.method);
            self.output = seed.map_or(CopyObjectOutput::Composite, |s| s.output);
            actions.push(GuiShellAction::CopyObject(
                GuiCopyObjectAction::OpenRedefine(feature_id),
            ));
        } else {
            self.redefine_title = None;
            self.method = CopyObjectMethod::CreateObject;
            self.output = CopyObjectOutput::Surface;
            actions.push(GuiShellAction::CopyObject(GuiCopyObjectAction::Open));
        }
        self.dock.set_open(true);
    }

    /// Close Copy Object and clear any active owner preview state.
    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.document.take().is_some() {
            self.feature = None;
            self.redefine_title = None;
            self.source_bodies.clear();
            self.existing_target = None;
            self.last_preview_request = None;
            self.dock.set_open(false);
            actions.push(GuiShellAction::CopyObject(GuiCopyObjectAction::Clear));
        }
    }

    /// Synchronize Copy Object draft state with document changes and incoming viewport picks.
    pub(crate) fn synchronize(
        &mut self,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(document) = self.document else {
            return;
        };
        if state.document != Some(document) || state.authoring != GuiAuthoringContext::Part {
            self.close(actions);
            return;
        }
        if let Some(generation) = state.document_generation
            && generation != self.generation
        {
            self.generation = generation;
            self.last_preview_request = None;
        }
        if let Some(pick) = &state.copy_object_pick
            && pick.document == document
            && pick.generation == self.generation
            && pick.sequence > self.last_pick_sequence
        {
            self.last_pick_sequence = pick.sequence;
            self.apply_pick(pick.body.clone());
        }
    }

    /// Render the dockable Copy Object / Redefine Properties panel.
    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        (area, icons): (
            crate::application::document_creation::workspaces::WorkspaceArea,
            &GuiRibbonIcons,
        ),
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.synchronize(state, actions);
        let Some(document) = self.document else {
            return;
        };
        let title = self
            .redefine_title
            .clone()
            .unwrap_or_else(|| WINDOW_TITLE.to_string());
        let is_redefine = self.redefine_title.is_some();
        let height = if is_redefine { 230.0_f32 } else { 320.0_f32 }
            .min((area.bottom - area.top) - 24.0)
            .max(180.0);
        let width = if is_redefine { 280.0_f32 } else { 360.0_f32 };
        widget_abi::fit_viewport_properties(ui, &title, area, [width, height]);
        let _border = crate::theme::property_window_border(ui);

        let mut open = true;
        let mut accepted = false;
        let mut cancelled = false;

        Self::dockable_window(ui, &title, &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            let toggled = draw_properties_header(
                ui,
                icons,
                &title,
                "##copy-object-adv",
                &mut self.presets_shown,
                Some((!self.preview_hidden, !self.source_bodies.is_empty())),
                |_| {},
            );
            if toggled.toggle_preview {
                self.preview_hidden = !self.preview_hidden;
            }
            ui.separator();

            let mut ctrl = CopyObjectControlsState {
                source_bodies: &mut self.source_bodies,
                method: &mut self.method,
                output: &mut self.output,
                existing_target: &mut self.existing_target,
                delete_original: &mut self.delete_original,
                pick_mode: &mut self.pick_mode,
                is_redefine,
            };
            draw_controls(ui, &mut ctrl, actions);

            let request = self.current_request(document);
            if self.last_preview_request.as_ref() != Some(&request) {
                self.last_preview_request = Some(request.clone());
                actions.push(GuiShellAction::CopyObject(GuiCopyObjectAction::Preview(
                    Box::new(request.clone()),
                )));
            }

            if let Some(GuiCopyObjectPreviewState {
                request: prev_req,
                result: GuiCopyObjectPreview::Failed(msg),
            }) = &state.copy_object_preview
                && *prev_req == request
            {
                let _err = widget_abi::push_style_color(
                    ui,
                    imgui::StyleColor::Text,
                    [0.95, 0.32, 0.32, 1.0],
                );
                ui.text_wrapped(msg);
            }

            ui.separator();
            let commit_action =
                GuiShellAction::CopyObject(GuiCopyObjectAction::Commit(Box::new(request)));
            let can_accept = commit_action.enabled(state);
            if crate::theme::property_accept(ui, can_accept) && can_accept {
                actions.push(commit_action);
                accepted = true;
            }
            ui.same_line_with_spacing(0.0, 6.0);
            if crate::theme::property_cancel(ui) || ui.is_key_pressed_no_repeat(imgui::Key::Escape)
            {
                cancelled = true;
            }
        });

        if accepted {
            self.document = None;
            self.feature = None;
            self.redefine_title = None;
            self.source_bodies.clear();
            self.existing_target = None;
            self.last_preview_request = None;
            self.dock.set_open(false);
        } else if cancelled || !open {
            self.close(actions);
        }
    }

    fn apply_pick(&mut self, body: Vec<u8>) {
        match self.pick_mode {
            GuiCopyObjectPickMode::Bodies => {
                if self.existing_target.as_deref() == Some(body.as_slice()) {
                    return;
                }
                if !self.source_bodies.iter().any(|existing| existing == &body) {
                    self.source_bodies.push(body);
                }
            }
            GuiCopyObjectPickMode::Existing => {
                if self.source_bodies.iter().any(|source| source == &body) {
                    return;
                }
                self.existing_target = Some(body);
            }
        }
    }

    fn current_request(&self, document: u64) -> GuiCopyObjectRequest {
        GuiCopyObjectRequest {
            document,
            generation: self.generation,
            feature: self.feature,
            source_bodies: self.source_bodies.clone(),
            method: self.method,
            output: self.output,
            existing_target: match self.method {
                CopyObjectMethod::CreateObject => None,
                CopyObjectMethod::JoinExisting => self.existing_target.clone(),
            },
            delete_original: self.delete_original,
            preview_hidden: self.preview_hidden,
        }
    }
}
