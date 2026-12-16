// SPDX-License-Identifier: GPL-2.0-only
//! Host integration binding M50/M51 declarative surfaces directly into the single canonical
//! [`crate::GuiFrameEngine`] shell (`#4326`, `#4315`).

use super::{
    BrowserFeatureRow, CatalogCommandSearch, DeclarativeCommandWindow, DeclarativeCustomize,
    DeclarativeGuiEvent, DeclarativeModelBrowser, DeclarativeQuickAccess, DeclarativeRibbon,
    DeclarativeSoftwareUpdate, EngineDeclarativeDocks, GenericPropertyPanel, PropertyPanelEvent,
    SketchPanelInteraction, SketchPanelKind, SoftwareUpdateSnapshot,
    sketch_panels::format_panel_value,
};
use crate::{GuiFrameEngine, GuiFrameOutput, GuiFrameRequest, GuiInputEvent};
use imgui::{Key, Ui};
use oblikovati_api::types::RibbonKey;
use oblikovati_command_core::{
    CommandCatalog, CommandRepl, KeyboardRouter, PropertyPanelSpec, RouteDecision, ToolLaunchMode,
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
        sync_sketch_panel_events(&mut self.sketch_panels, &panel_events);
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
            self.customize_open = draw_customize_modal(
                ui,
                ctx.router,
                &self.quick_access,
                &mut self.customize,
                events,
            );
        }
    }
}

fn closed_command_window() -> DeclarativeCommandWindow {
    let mut win = DeclarativeCommandWindow::default();
    win.set_open(false);
    win
}

fn closed_model_browser() -> DeclarativeModelBrowser {
    let mut browser = DeclarativeModelBrowser::default();
    browser.set_open(false);
    browser
}

fn default_quick_access() -> DeclarativeQuickAccess {
    DeclarativeQuickAccess::with_commands(["Create.Extrude", "Modify.Fillet", "Modify.Chamfer"])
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

fn sync_sketch_panel_events(
    sketch_panels: &mut SketchPanelInteraction,
    panel_events: &[PropertyPanelEvent],
) {
    for ev in panel_events {
        sync_single_sketch_panel_event(sketch_panels, ev);
    }
}

fn sync_single_sketch_panel_event(
    sketch_panels: &mut SketchPanelInteraction,
    event: &PropertyPanelEvent,
) {
    match event {
        PropertyPanelEvent::Ok => {
            let _ = sketch_panels.commit(false);
        }
        PropertyPanelEvent::Apply => {
            let _ = sketch_panels.commit(true);
        }
        PropertyPanelEvent::Cancel => {
            let _ = sketch_panels.cancel();
        }
        PropertyPanelEvent::FieldChanged { field_id, value } => {
            sync_sketch_field_value(sketch_panels, field_id, value);
        }
        _ => {}
    }
}

fn sync_sketch_field_value(
    sketch_panels: &mut SketchPanelInteraction,
    field_id: &str,
    value: &oblikovati_command_core::PanelValue,
) {
    if let oblikovati_command_core::PanelValue::Toggle(flag) = value {
        if field_id == "show_constraints" {
            let _ = sketch_panels.set_constraint_glyphs_visible(*flag);
        } else if field_id == "show_dof" {
            let _ = sketch_panels.set_dof_glyphs_visible(*flag);
        }
    }
    let _ = sketch_panels.commit_hud_field(field_id, format_panel_value(value));
}

fn draw_customize_modal(
    ui: &Ui,
    router: &KeyboardRouter,
    quick_access: &DeclarativeQuickAccess,
    customize: &mut DeclarativeCustomize,
    events: &mut Vec<DeclarativeGuiEvent>,
) -> bool {
    let mut open = true;
    let role = crate::GuiAccessibleRole::Dialog;
    crate::widget_abi::window_size(ui, [420., 360.], imgui::Condition::FirstUseEver);
    ui.window("Customize Commands")
        .opened(&mut open)
        .collapsible(false)
        .build(|| {
            crate::accessibility::record_current_window(ui, role, "Customize Commands");
            customize.draw(ui, router, quick_access, events);
        });
    open
}

impl GuiFrameEngine {
    pub fn open_property_panel(&mut self, spec: PropertyPanelSpec) {
        self.declarative.property_panel.open(spec);
    }

    pub fn update_property_panel(&mut self, spec: PropertyPanelSpec) {
        self.declarative.property_panel.update_spec(spec);
    }

    pub fn close_property_panel(&mut self) {
        self.declarative.property_panel.close();
    }

    pub fn open_sketch_panel(&mut self, kind: SketchPanelKind, mode: ToolLaunchMode) {
        self.declarative
            .property_panel
            .open(kind.default_panel_spec(mode));
        self.declarative.sketch_panels.activate(kind);
    }

    pub fn close_sketch_panel(&mut self) {
        let _ = self.declarative.sketch_panels.cancel();
        self.declarative.property_panel.close();
    }

    pub fn sketch_panels(&self) -> &SketchPanelInteraction {
        &self.declarative.sketch_panels
    }

    pub fn sketch_panels_mut(&mut self) -> &mut SketchPanelInteraction {
        &mut self.declarative.sketch_panels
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
    pub fn frame_with_declarative(
        &mut self,
        extent: [u32; 2],
        framebuffer_scale: [f32; 2],
        delta_seconds: f32,
        events: &[GuiInputEvent],
        status: Option<&str>,
        ctx: &DeclarativeFrameContext<'_>,
    ) -> Result<GuiFrameOutput, String> {
        let scale = sanitize_scale(framebuffer_scale);
        let request = GuiFrameRequest {
            extent,
            events: events.to_vec(),
            commands: Default::default(),
            status: status.map(str::to_owned),
            delta_seconds: delta_seconds.clamp(1.0 / 240.0, 0.25),
            framebuffer_scale: scale,
        };
        self.frame_with_context(&request, Some(ctx))
    }
}

fn sanitize_scale(scale: [f32; 2]) -> [f32; 2] {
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
