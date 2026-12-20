// SPDX-License-Identifier: GPL-2.0-only
//! Host integration binding M50/M51 declarative surfaces directly into the single canonical
//! [`crate::GuiFrameEngine`] shell (`#4326`, `#4315`).

use super::{
    BrowserFeatureRow, CatalogCommandSearch, DeclarativeCommandWindow, DeclarativeCustomize,
    DeclarativeGuiEvent, DeclarativeModelBrowser, DeclarativeQuickAccess, DeclarativeRibbon,
    DeclarativeSoftwareUpdate, EngineDeclarativeDocks, GenericPropertyPanel, PartPanelKind,
    PropertyPanelEvent, ShellPanelInteraction, SketchPanelInteraction, SoftwareUpdateSnapshot,
    SurfacingPanelKind,
    assembly_panels::AssemblyPanelKind,
    engine_host_shell::{build_workspace_commands, sanitize_scale},
    sketch3d_panels::Sketch3DPanelKind,
};
use crate::{GuiFrameEngine, GuiFrameOutput, GuiFrameRequest, GuiInputEvent};
use imgui::{Key, Ui};
use oblikovati_api::{
    types::{DocumentType, RibbonKey},
    wire::DocumentInfo,
};
use oblikovati_command_core::{
    CommandCatalog, CommandRepl, KeyboardRouter, PropertyPanelSpec, RouteDecision,
};

/// Optional `Workspace`-backed declarative context rendered inside [`GuiFrameEngine`].
pub struct DeclarativeFrameContext<'a> {
    pub document_title: &'a str,
    pub ribbon_key: &'a RibbonKey,
    pub catalog: &'a CommandCatalog,
    pub repl: &'a CommandRepl,
    pub router: &'a KeyboardRouter,
    pub browser_rows: &'a [BrowserFeatureRow],
}

impl EngineDeclarativeDocks {
    /// Construct declarative docks with sensible defaults for [`GuiFrameEngine`].
    pub(crate) fn for_engine() -> Self {
        Self {
            property_panel: GenericPropertyPanel::default(),
            command_window: closed_command_window(),
            model_browser: closed_model_browser(),
            software_update: DeclarativeSoftwareUpdate::default(),
            command_search: CatalogCommandSearch::default(),
            quick_access: default_quick_access(),
            ribbon: DeclarativeRibbon::default(),
            customize: DeclarativeCustomize::default(),
            sketch_panels: SketchPanelInteraction::default(),
            show_key_tips: false,
            customize_open: false,
            shell_panels: ShellPanelInteraction::default(),
            last_committed_shell_spec: None,
            last_cancelled_shell_panel: None,
            active_assembly_panel: None,
            active_part_panel: None,
            active_sketch3d_panel: None,
            active_surfacing_panel: None,
            prompts: oblikovati_model::application_prompts::PromptPreferences::default(),
            standalone_repl: CommandRepl::new(CommandCatalog::new()),
            pending_events: Vec::new(),
        }
    }

    /// Return the current status-bar update badge text when an update is available.
    pub(crate) fn status_bar_update_badge(&self) -> Option<String> {
        self.software_update.snapshot().status_bar_badge()
    }

    /// Handle global `Ctrl+Shift+U` / `Cmd+Shift+U` shortcut and File-menu update trigger.
    pub(crate) fn handle_update_triggers(
        &mut self,
        ui: &Ui,
        menu_requested: bool,
        badge_clicked: bool,
    ) {
        let shortcut = is_update_shortcut(ui);
        if menu_requested || badge_clicked || shortcut {
            self.software_update.set_open(true);
            self.pending_events
                .push(DeclarativeGuiEvent::OpenSoftwareUpdate);
        }
    }

    /// Render all embedded M50/M51 declarative surfaces and optional workspace overlays.
    pub(crate) fn draw_frame_surfaces(
        &mut self,
        ui: &Ui,
        ctx: Option<&DeclarativeFrameContext<'_>>,
    ) -> Vec<DeclarativeGuiEvent> {
        let mut events = Vec::new();
        self.draw_embedded_surfaces(ui, ctx.map(|c| c.repl), &mut events);
        if let Some(workspace_ctx) = ctx {
            self.draw_workspace_overlays(ui, workspace_ctx, &mut events);
        }
        events
    }

    /// Render active M50/M51 declarative surfaces inside the canonical `GuiFrameEngine` ImGui frame.
    pub(crate) fn draw_embedded_surfaces(
        &mut self,
        ui: &Ui,
        repl_override: Option<&CommandRepl>,
        events: &mut Vec<DeclarativeGuiEvent>,
    ) {
        events.append(&mut self.pending_events);
        let mut panel_events = Vec::new();
        self.property_panel.draw(ui, None, &mut panel_events);
        self.sync_shell_panel_events(&panel_events);
        self.sketch_panels.sync_panel_events(&panel_events);
        if !self.property_panel.is_open() {
            self.active_part_panel = None;
        }
        forward_panel_events(panel_events, events);
        let active_repl = repl_override.unwrap_or(&self.standalone_repl);
        self.command_window.draw(ui, active_repl, events);
        self.software_update.draw(ui, events);
    }

    /// Render optional `Workspace`-backed declarative chrome (`Customize`) when opened.
    pub(crate) fn draw_workspace_overlays(
        &mut self,
        ui: &Ui,
        ctx: &DeclarativeFrameContext<'_>,
        events: &mut Vec<DeclarativeGuiEvent>,
    ) {
        if self.model_browser.is_open() {
            self.model_browser
                .draw(ui, ctx.document_title, ctx.browser_rows, events);
        }
        if self.customize_open {
            self.draw_customize_window(ui, ctx.router, events);
        }
    }

    fn draw_customize_window(
        &mut self,
        ui: &Ui,
        router: &KeyboardRouter,
        events: &mut Vec<DeclarativeGuiEvent>,
    ) {
        let mut open = true;
        crate::widget_abi::window_size(ui, [420., 360.], imgui::Condition::FirstUseEver);
        ui.window("Customize Commands")
            .opened(&mut open)
            .collapsible(false)
            .build(|| {
                record_customize_dialog(ui);
                self.customize.draw(ui, router, &self.quick_access, events);
            });
        self.customize_open = open;
    }
}

fn closed_command_window() -> DeclarativeCommandWindow {
    let mut w = DeclarativeCommandWindow::default();
    w.set_open(false);
    w
}

fn closed_model_browser() -> DeclarativeModelBrowser {
    let mut b = DeclarativeModelBrowser::default();
    b.set_open(false);
    b
}

fn default_quick_access() -> DeclarativeQuickAccess {
    DeclarativeQuickAccess::with_commands(["Create.Extrude", "Modify.Fillet", "Modify.Chamfer"])
}

fn record_customize_dialog(ui: &Ui) {
    crate::accessibility::record_current_window(
        ui,
        crate::GuiAccessibleRole::Dialog,
        "Customize Commands",
    );
}

fn is_update_shortcut(ui: &Ui) -> bool {
    let mod_down = ui.io().key_ctrl || ui.io().key_super;
    mod_down
        && ui.io().key_shift
        && !ui.io().want_text_input
        && !crate::widget_abi::any_popup_open(ui)
        && ui.is_key_pressed_no_repeat(Key::U)
}

fn forward_panel_events(
    panel_events: Vec<PropertyPanelEvent>,
    events: &mut Vec<DeclarativeGuiEvent>,
) {
    for ev in panel_events {
        events.push(DeclarativeGuiEvent::PropertyPanel(ev));
    }
}

impl GuiFrameEngine {
    pub fn open_property_panel(&mut self, spec: PropertyPanelSpec) {
        self.clear_active_domain_panels();
        self.declarative.property_panel.open(spec);
    }

    pub(super) fn clear_active_domain_panels(&mut self) {
        // The shell panels share the one property panel with the domain
        // panels, so opening any panel must also close the shell state.
        self.declarative.shell_panels.cancel();
        drop(self.declarative.sketch_panels.cancel());
        self.declarative.last_committed_shell_spec = None;
        self.declarative.last_cancelled_shell_panel = None;
        self.declarative.active_assembly_panel = None;
        self.declarative.active_part_panel = None;
        self.declarative.active_sketch3d_panel = None;
        self.declarative.active_surfacing_panel = None;
    }

    /// Open a declarative Part feature or datum property panel and record its [`PartPanelKind`].
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_gui::{GuiFrameEngine, PartPanelKind};
    /// let mut engine = GuiFrameEngine::new().unwrap();
    /// let spec = PartPanelKind::Coil.declarative_panel_spec("Coil".into());
    /// engine.open_part_property_panel(PartPanelKind::Coil, spec);
    /// assert_eq!(engine.active_part_panel(), Some(PartPanelKind::Coil));
    /// ```
    pub fn open_part_property_panel(&mut self, kind: PartPanelKind, spec: PropertyPanelSpec) {
        self.clear_active_domain_panels();
        self.declarative.active_part_panel = Some(kind);
        self.declarative.property_panel.open(spec);
    }

    /// Return the currently open declarative [`PartPanelKind`] on this shell engine, if any.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_gui::GuiFrameEngine;
    /// let engine = GuiFrameEngine::new().unwrap();
    /// assert_eq!(engine.active_part_panel(), None);
    /// ```
    pub fn active_part_panel(&self) -> Option<PartPanelKind> {
        self.declarative.active_part_panel
    }

    /// Opens a declarative assembly property panel and records its active [`AssemblyPanelKind`].
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_command_core::PropertyPanelSpec;
    /// use oblikovati_gui::{AssemblyPanelKind, GuiFrameEngine};
    /// fn show(engine: &mut GuiFrameEngine, spec: PropertyPanelSpec) {
    ///     engine.open_assembly_panel(AssemblyPanelKind::Constraint, spec);
    ///     assert_eq!(engine.active_assembly_panel(), Some(AssemblyPanelKind::Constraint));
    /// }
    /// ```
    pub fn open_assembly_panel(&mut self, kind: AssemblyPanelKind, spec: PropertyPanelSpec) {
        self.clear_active_domain_panels();
        self.declarative.active_assembly_panel = Some(kind);
        self.declarative.property_panel.open(spec);
    }

    /// Returns the active [`AssemblyPanelKind`], or `None` when closed.
    /// # Example
    /// ```no_run
    /// # let engine: oblikovati_gui::GuiFrameEngine = todo!();
    /// let _ = engine.active_assembly_panel();
    /// ```
    pub fn active_assembly_panel(&self) -> Option<AssemblyPanelKind> {
        self.declarative.active_assembly_panel
    }

    /// Opens a declarative 3D sketch panel and records its active [`Sketch3DPanelKind`].
    /// # Example
    /// ```no_run
    /// # let (mut e, s): (oblikovati_gui::GuiFrameEngine, _) = todo!();
    /// e.open_sketch3d_panel(oblikovati_gui::Sketch3DPanelKind::Line, s);
    /// ```
    pub fn open_sketch3d_panel(&mut self, kind: Sketch3DPanelKind, spec: PropertyPanelSpec) {
        self.clear_active_domain_panels();
        self.declarative.active_sketch3d_panel = Some(kind);
        self.declarative.property_panel.open(spec);
    }

    /// Returns the active [`Sketch3DPanelKind`], or `None` when closed.
    /// # Example
    /// ```no_run
    /// # let engine: oblikovati_gui::GuiFrameEngine = todo!();
    /// let _ = engine.active_sketch3d_panel();
    /// ```
    pub fn active_sketch3d_panel(&self) -> Option<Sketch3DPanelKind> {
        self.declarative.active_sketch3d_panel
    }

    pub fn update_property_panel(&mut self, spec: PropertyPanelSpec) {
        self.declarative.property_panel.update_spec(spec);
    }

    pub fn close_property_panel(&mut self) {
        self.clear_active_domain_panels();
        self.declarative.property_panel.close();
    }

    /// Open a declarative Surfacing or diagnostic panel inside `GuiFrameEngine`.
    pub fn open_surfacing_panel(&mut self, kind: SurfacingPanelKind, spec: PropertyPanelSpec) {
        self.clear_active_domain_panels();
        self.declarative.active_surfacing_panel = Some(kind);
        self.declarative.property_panel.open(spec);
    }

    /// Return the currently open declarative Surfacing or diagnostic panel kind, if any.
    pub fn active_surfacing_panel(&self) -> Option<SurfacingPanelKind> {
        self.declarative.active_surfacing_panel
    }

    /// Close any active declarative Surfacing or diagnostic panel.
    pub fn close_surfacing_panel(&mut self) {
        self.close_property_panel();
    }

    pub fn property_panel(&self) -> &GenericPropertyPanel {
        &self.declarative.property_panel
    }

    pub fn property_panel_mut(&mut self) -> &mut GenericPropertyPanel {
        &mut self.declarative.property_panel
    }

    pub fn command_window(&self) -> &DeclarativeCommandWindow {
        &self.declarative.command_window
    }

    pub fn command_window_mut(&mut self) -> &mut DeclarativeCommandWindow {
        &mut self.declarative.command_window
    }

    pub fn command_search_declarative(&self) -> &CatalogCommandSearch {
        &self.declarative.command_search
    }

    pub fn command_search_declarative_mut(&mut self) -> &mut CatalogCommandSearch {
        &mut self.declarative.command_search
    }

    pub fn quick_access_declarative(&self) -> &DeclarativeQuickAccess {
        &self.declarative.quick_access
    }

    pub fn quick_access_declarative_mut(&mut self) -> &mut DeclarativeQuickAccess {
        &mut self.declarative.quick_access
    }

    pub fn model_browser_declarative(&self) -> &DeclarativeModelBrowser {
        &self.declarative.model_browser
    }

    pub fn model_browser_declarative_mut(&mut self) -> &mut DeclarativeModelBrowser {
        &mut self.declarative.model_browser
    }

    pub fn software_update(&self) -> &DeclarativeSoftwareUpdate {
        &self.declarative.software_update
    }

    pub fn software_update_mut(&mut self) -> &mut DeclarativeSoftwareUpdate {
        &mut self.declarative.software_update
    }

    pub fn set_update_snapshot(&mut self, snapshot: SoftwareUpdateSnapshot) {
        self.declarative.software_update.set_snapshot(snapshot);
    }

    pub fn open_software_update(&mut self) {
        self.declarative.software_update.set_open(true);
    }

    pub fn ribbon_declarative_mut(&mut self) -> &mut DeclarativeRibbon {
        &mut self.declarative.ribbon
    }

    pub fn show_key_tips(&self) -> bool {
        self.declarative.show_key_tips
    }

    pub fn set_show_key_tips(&mut self, show: bool) {
        self.declarative.show_key_tips = show;
    }

    /// Forward a `KeyboardRouter` decision (`BeginCommandTyping`) into the docked Command Window.
    pub fn apply_route_decision(&mut self, decision: &RouteDecision) -> bool {
        self.declarative
            .command_window
            .apply_route_decision(decision)
    }

    /// Compile one canonical `GuiFrameEngine` frame while supplying `Workspace`-backed declarative
    /// context (`CommandCatalog`, `CommandRepl`, `KeyboardRouter`, `BrowserFeatureRow`).
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_api::types::ZERO_DOC_RIBBON;
    /// # use oblikovati_command_core::{CommandCatalog, CommandRepl, KeyboardRouter};
    /// # use oblikovati_gui::{DeclarativeFrameContext, GuiFrameEngine};
    /// let mut engine = GuiFrameEngine::new().unwrap();
    /// let catalog = CommandCatalog::new();
    /// let repl = CommandRepl::new(CommandCatalog::new());
    /// let router = KeyboardRouter::default();
    /// let ctx = DeclarativeFrameContext {
    ///     document_title: "Home",
    ///     ribbon_key: &ZERO_DOC_RIBBON,
    ///     catalog: &catalog,
    ///     repl: &repl,
    ///     router: &router,
    ///     browser_rows: &[],
    /// };
    /// let _ = engine.frame_with_declarative([1280, 720], [1.0, 1.0], 1.0 / 60.0, &[], None, &ctx);
    /// ```
    pub fn frame_with_declarative(
        &mut self,
        extent: [u32; 2],
        framebuffer_scale: [f32; 2],
        delta_seconds: f32,
        events: &[GuiInputEvent],
        status: Option<&str>,
        ctx: &DeclarativeFrameContext<'_>,
    ) -> Result<GuiFrameOutput, String> {
        self.frame_with_workspace_documents(
            (extent, framebuffer_scale, delta_seconds),
            events,
            status,
            ctx,
            None,
            (Vec::new(), std::collections::BTreeMap::new()),
        )
    }

    /// Compile one canonical `GuiFrameEngine` frame synchronized with open `Workspace` documents.
    ///
    /// # Example
    /// ```no_run
    /// # use std::collections::BTreeMap;
    /// # use oblikovati_api::types::ZERO_DOC_RIBBON;
    /// # use oblikovati_command_core::{CommandCatalog, CommandRepl, KeyboardRouter};
    /// # use oblikovati_gui::{DeclarativeFrameContext, GuiFrameEngine};
    /// let mut engine = GuiFrameEngine::new().unwrap();
    /// let catalog = CommandCatalog::new();
    /// let repl = CommandRepl::new(CommandCatalog::new());
    /// let router = KeyboardRouter::default();
    /// let ctx = DeclarativeFrameContext {
    ///     document_title: "Home",
    ///     ribbon_key: &ZERO_DOC_RIBBON,
    ///     catalog: &catalog,
    ///     repl: &repl,
    ///     router: &router,
    ///     browser_rows: &[],
    /// };
    /// let _ = engine.frame_with_workspace_documents(
    ///     ([1280, 720], [1.0, 1.0], 1.0 / 60.0),
    ///     &[],
    ///     None,
    ///     &ctx,
    ///     None,
    ///     (Vec::new(), BTreeMap::new()),
    /// );
    /// ```
    pub fn frame_with_workspace_documents(
        &mut self,
        (extent, framebuffer_scale, delta_seconds): ([u32; 2], [f32; 2], f32),
        events: &[GuiInputEvent],
        status: Option<&str>,
        ctx: &DeclarativeFrameContext<'_>,
        active_document: Option<(u64, DocumentType)>,
        (open_documents, document_storage): (
            Vec<DocumentInfo>,
            std::collections::BTreeMap<u64, crate::GuiDocumentStorage>,
        ),
    ) -> Result<GuiFrameOutput, String> {
        let request = GuiFrameRequest {
            extent,
            events: events.to_vec(),
            commands: build_workspace_commands(
                active_document,
                open_documents,
                document_storage,
                self.declarative.prompts,
            ),
            status: status.map(str::to_owned),
            delta_seconds: delta_seconds.clamp(1.0 / 240.0, 0.25),
            framebuffer_scale: sanitize_scale(framebuffer_scale),
        };
        self.frame_with_context(&request, Some(ctx))
    }
}
