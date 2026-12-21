// SPDX-License-Identifier: GPL-2.0-only
//! Shell-panel synchronization and workspace-document command helpers for [`crate::GuiFrameEngine`] (#4307).

use super::{
    EngineDeclarativeDocks, PropertyPanelEvent, ShellPanelAction, ShellPanelInteraction,
    ShellPanelKind,
};
use crate::{
    GuiAuthoringContext, GuiCommandState, GuiFrameEngine, GuiFrameOutput, GuiFrameRequest,
    GuiInputEvent, GuiShellAction,
};
use oblikovati_api::{
    types::{DOCUMENT_DRAWING, DOCUMENT_PART, DocumentType},
    wire::DocumentInfo,
};
use oblikovati_command_core::PropertyPanelSpec;
use oblikovati_foundation::{
    ApplicationPrompt, PromptFrequency, PromptPreferences, UiScaleOptions,
};

impl EngineDeclarativeDocks {
    pub(super) fn sync_shell_panel_events(&mut self, panel_events: &[PropertyPanelEvent]) {
        if self.shell_panels.active_panel().is_none() {
            return;
        }
        for ev in panel_events {
            self.apply_shell_panel_event(ev);
        }
        if !self.property_panel.is_open() && self.shell_panels.active_panel().is_some() {
            self.cancel_active_shell_panel();
        }
    }

    fn apply_shell_panel_event(&mut self, ev: &PropertyPanelEvent) {
        match ev {
            PropertyPanelEvent::FieldChanged { .. } => self.shell_panels.mark_dirty(),
            PropertyPanelEvent::Apply | PropertyPanelEvent::Ok => {
                self.last_committed_shell_spec = self.property_panel.spec().cloned();
            }
            PropertyPanelEvent::Cancel => self.cancel_active_shell_panel(),
            PropertyPanelEvent::SelectorActivated { .. }
            | PropertyPanelEvent::PresetSelected(_) => {}
        }
    }

    fn cancel_active_shell_panel(&mut self) {
        if let ShellPanelAction::Cancelled(kind) = self.shell_panels.cancel() {
            self.last_cancelled_shell_panel = kind;
        }
        self.last_committed_shell_spec = None;
        self.property_panel.close();
    }
}

impl GuiFrameEngine {
    /// Open a declarative application shell panel with its populated [`PropertyPanelSpec`].
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_gui::{GuiFrameEngine, ShellPanelKind};
    /// let mut engine = GuiFrameEngine::new().unwrap();
    /// engine.open_shell_panel(ShellPanelKind::ApplicationOptions);
    /// assert_eq!(engine.active_shell_panel(), Some(ShellPanelKind::ApplicationOptions));
    /// ```
    pub fn open_shell_panel(&mut self, kind: ShellPanelKind) {
        self.clear_active_domain_panels();
        self.declarative.shell_panels.open(kind);
        self.declarative.last_committed_shell_spec = None;
        self.declarative.last_cancelled_shell_panel = None;
        self.declarative
            .property_panel
            .open(kind.build_panel_spec());
    }

    /// Take the latest committed shell [`PropertyPanelSpec`] captured on `OK` or `Apply`.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_gui::{GuiFrameEngine, ShellPanelKind};
    /// let mut engine = GuiFrameEngine::new().unwrap();
    /// engine.open_shell_panel(ShellPanelKind::DocumentSettings);
    /// // Nothing is committed until the panel reports OK or Apply.
    /// assert!(engine.take_committed_shell_spec().is_none());
    /// ```
    pub fn take_committed_shell_spec(&mut self) -> Option<PropertyPanelSpec> {
        self.declarative.last_committed_shell_spec.take()
    }

    /// Inspect the latest shell panel kind cancelled during a frame draw without consuming it.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_gui::GuiFrameEngine;
    /// let engine = GuiFrameEngine::new().unwrap();
    /// assert_eq!(engine.peek_cancelled_shell_panel(), None);
    /// ```
    pub fn peek_cancelled_shell_panel(&self) -> Option<ShellPanelKind> {
        self.declarative.last_cancelled_shell_panel
    }

    /// Take the latest shell panel kind cancelled during a frame draw, if any.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_gui::GuiFrameEngine;
    /// let mut engine = GuiFrameEngine::new().unwrap();
    /// assert_eq!(engine.take_cancelled_shell_panel(), None);
    /// ```
    pub fn take_cancelled_shell_panel(&mut self) -> Option<ShellPanelKind> {
        self.declarative.last_cancelled_shell_panel.take()
    }

    /// Close the active declarative application shell panel.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_gui::{GuiFrameEngine, ShellPanelKind};
    /// let mut engine = GuiFrameEngine::new().unwrap();
    /// engine.open_shell_panel(ShellPanelKind::CommandSearch);
    /// engine.close_shell_panel();
    /// assert_eq!(engine.active_shell_panel(), None);
    /// ```
    pub fn close_shell_panel(&mut self) {
        self.declarative.shell_panels.cancel();
        self.declarative.last_committed_shell_spec = None;
        self.declarative.last_cancelled_shell_panel = None;
        self.declarative.property_panel.close();
    }

    /// Return the currently open declarative application shell panel, if any.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_gui::GuiFrameEngine;
    /// let engine = GuiFrameEngine::new().unwrap();
    /// assert_eq!(engine.active_shell_panel(), None);
    /// ```
    pub fn active_shell_panel(&self) -> Option<ShellPanelKind> {
        self.declarative.shell_panels.active_panel()
    }

    /// Borrow the shell-panel tab, filter, and dirty state that this engine owns.
    ///
    /// The engine is the single owner so the desktop runtime and the ImGui
    /// frame never disagree about which shell panel is open (PR #4375 review).
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_gui::GuiFrameEngine;
    /// let engine = GuiFrameEngine::new().unwrap();
    /// assert_eq!(engine.shell_panel_interaction().filter_query(), "");
    /// ```
    pub fn shell_panel_interaction(&self) -> &ShellPanelInteraction {
        &self.declarative.shell_panels
    }

    /// Mutably borrow the shell-panel tab, filter, and dirty state that this engine owns.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_gui::{GuiFrameEngine, ShellPanelKind};
    /// let mut engine = GuiFrameEngine::new().unwrap();
    /// engine.open_shell_panel(ShellPanelKind::MaterialAppearanceBrowser);
    /// engine.shell_panel_interaction_mut().set_filter("Steel");
    /// assert_eq!(engine.shell_panel_interaction().filter_query(), "Steel");
    /// ```
    pub fn shell_panel_interaction_mut(&mut self) -> &mut ShellPanelInteraction {
        &mut self.declarative.shell_panels
    }

    /// Persist a prompt-frequency choice so subsequent frames keep it instead of resetting.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_foundation::{ApplicationPrompt, PromptFrequency};
    /// # use oblikovati_gui::GuiFrameEngine;
    /// let mut engine = GuiFrameEngine::new().unwrap();
    /// engine.set_prompt_frequency(
    ///     ApplicationPrompt::SaveChanges,
    ///     PromptFrequency::OncePerOperation,
    /// );
    /// assert_eq!(
    ///     engine.prompt_preferences().save_changes,
    ///     PromptFrequency::OncePerOperation,
    /// );
    /// ```
    pub fn set_prompt_frequency(&mut self, prompt: ApplicationPrompt, frequency: PromptFrequency) {
        self.declarative.prompts = self.declarative.prompts.with(prompt, frequency);
    }

    /// Replace the persisted prompt-frequency preferences applied to each GUI frame.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_foundation::PromptPreferences;
    /// # use oblikovati_gui::GuiFrameEngine;
    /// let mut engine = GuiFrameEngine::new().unwrap();
    /// engine.set_prompt_preferences(PromptPreferences::default());
    /// ```
    pub fn set_prompt_preferences(&mut self, prompts: PromptPreferences) {
        self.declarative.prompts = prompts;
    }

    /// Return the persisted prompt-frequency preferences applied to each GUI frame.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_foundation::PromptFrequency;
    /// # use oblikovati_gui::GuiFrameEngine;
    /// let engine = GuiFrameEngine::new().unwrap();
    /// assert_eq!(
    ///     engine.prompt_preferences().save_changes,
    ///     PromptFrequency::AlwaysShow,
    /// );
    /// ```
    pub fn prompt_preferences(&self) -> PromptPreferences {
        self.declarative.prompts
    }

    /// Return the human-readable frequency label for a guarded-close prompt title.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_gui::GuiFrameEngine;
    /// let engine = GuiFrameEngine::new().unwrap();
    /// assert_eq!(engine.close_prompt_frequency_label("Save changes"), "Always show this message");
    /// ```
    pub fn close_prompt_frequency_label(&self, prompt_title: &str) -> &'static str {
        let prompt = if prompt_title == "Exit environment" {
            ApplicationPrompt::ExitEnvironment
        } else {
            ApplicationPrompt::SaveChanges
        };
        self.declarative.prompts.frequency(prompt).label()
    }

    /// Compile one canonical `GuiFrameEngine` frame with a caller-built [`GuiCommandState`].
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_api::types::ZERO_DOC_RIBBON;
    /// # use oblikovati_command_core::{CommandCatalog, CommandRepl, KeyboardRouter};
    /// # use oblikovati_gui::{DeclarativeFrameContext, GuiCommandState, GuiFrameEngine};
    /// let mut engine = GuiFrameEngine::new().unwrap();
    /// let (catalog, repl, router) = (
    ///     CommandCatalog::new(),
    ///     CommandRepl::new(CommandCatalog::new()),
    ///     KeyboardRouter::default(),
    /// );
    /// let ctx = DeclarativeFrameContext {
    ///     document_title: "Home",
    ///     ribbon_key: &ZERO_DOC_RIBBON,
    ///     catalog: &catalog,
    ///     repl: &repl,
    ///     router: &router,
    ///     browser_rows: &[],
    /// };
    /// let _ = engine.frame_with_declarative_commands(
    ///     ([1280, 720], [1.0, 1.0], 1.0 / 60.0),
    ///     &[],
    ///     None,
    ///     &ctx,
    ///     GuiCommandState::default(),
    /// );
    /// ```
    pub fn frame_with_declarative_commands(
        &mut self,
        (extent, framebuffer_scale, delta_seconds): ([u32; 2], [f32; 2], f32),
        events: &[GuiInputEvent],
        status: Option<&str>,
        ctx: &super::DeclarativeFrameContext<'_>,
        commands: GuiCommandState,
    ) -> Result<GuiFrameOutput, String> {
        let request = GuiFrameRequest {
            extent,
            events: events.to_vec(),
            commands,
            status: status.map(str::to_owned),
            delta_seconds: delta_seconds.clamp(1.0 / 240.0, 0.25),
            framebuffer_scale: sanitize_scale(framebuffer_scale),
        };
        self.frame_with_context(&request, Some(ctx))
    }
    /// Build the canonical [`GuiCommandState`] for workspace documents and declarative prompt state.
    ///
    /// # Example
    /// ```no_run
    /// # use std::collections::BTreeMap;
    /// # use oblikovati_api::types::DOCUMENT_PART;
    /// # use oblikovati_gui::{GuiAuthoringContext, GuiFrameEngine};
    /// let engine = GuiFrameEngine::new().unwrap();
    /// let cmd = engine.build_workspace_commands(Some((1, DOCUMENT_PART)), Vec::new(), BTreeMap::new(), false);
    /// assert_eq!(cmd.authoring, GuiAuthoringContext::Part);
    /// ```
    pub fn build_workspace_commands(
        &self,
        active_document: Option<(u64, DocumentType)>,
        open_documents: Vec<DocumentInfo>,
        document_storage: std::collections::BTreeMap<u64, crate::GuiDocumentStorage>,
        sketch_active: bool,
    ) -> GuiCommandState {
        let prompts = self.declarative.prompts;
        build_workspace_commands_with_prompts(
            active_document,
            open_documents,
            document_storage,
            sketch_active,
            prompts,
        )
    }
}

impl GuiCommandState {
    /// Set the uniform UI font and icon scale factor, clamping finite floats to
    /// [`UiScaleOptions`] bounds (`font` `0.5..=2.0`, `icon` `0.5..=2.5`) and clearing
    /// `ui_scale` on non-finite values (`NaN` / infinity).
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::GuiCommandState;
    /// let mut commands = GuiCommandState::default();
    /// commands.set_ui_scale_factor(1.25);
    /// assert!(commands.ui_scale.is_some());
    /// ```
    pub fn set_ui_scale_factor(&mut self, factor: f32) {
        if let Ok(options) = UiScaleOptions::new(factor, factor) {
            self.ui_scale = Some(options);
        } else {
            self.ui_scale = None;
        }
    }
}

impl GuiShellAction {
    /// Extract the icon scale factor from a `SetUiScale` action, if applicable.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::GuiShellAction;
    /// assert_eq!(GuiShellAction::Exit.ui_scale_factor(), None);
    /// ```
    pub fn ui_scale_factor(&self) -> Option<f32> {
        let Self::SetUiScale(options) = self else {
            return None;
        };
        let factor = options.icon();
        Some(factor)
    }
}

pub(super) fn build_workspace_commands_with_prompts(
    active_document: Option<(u64, DocumentType)>,
    open_documents: Vec<DocumentInfo>,
    document_storage: std::collections::BTreeMap<u64, crate::GuiDocumentStorage>,
    sketch_active: bool,
    prompts: PromptPreferences,
) -> GuiCommandState {
    let mut commands = GuiCommandState {
        documents: open_documents,
        document_storage,
        prompts,
        ..GuiCommandState::default()
    };
    if let Some((doc_id, doc_type)) = active_document {
        populate_active_document_commands(&mut commands, doc_id, doc_type, sketch_active);
    }
    commands
}

fn populate_active_document_commands(
    commands: &mut GuiCommandState,
    doc_id: u64,
    doc_type: DocumentType,
    sketch_active: bool,
) {
    commands.document = Some(doc_id);
    commands.document_type = Some(doc_type);
    commands.authoring = if sketch_active {
        GuiAuthoringContext::Sketch
    } else if doc_type == DOCUMENT_PART {
        GuiAuthoringContext::Part
    } else {
        GuiAuthoringContext::OtherDocument
    };
    if doc_type == DOCUMENT_DRAWING {
        commands.drawing_documents.entry(doc_id).or_default();
    }
}

pub(super) fn sanitize_scale(scale: [f32; 2]) -> [f32; 2] {
    [
        if scale[0].is_finite() && scale[0] > 0.0 {
            scale[0]
        } else {
            1.0
        },
        if scale[1].is_finite() && scale[1] > 0.0 {
            scale[1]
        } else {
            1.0
        },
    ]
}
