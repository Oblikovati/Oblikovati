// SPDX-License-Identifier: GPL-2.0-only
//! Thin declarative desktop GUI shell compiling one ImGui frame directly from
//! `CommandCatalog`, `CommandRepl`, `KeyboardRouter`, `PropertyPanelSpec`, and `BrowserFeatureRow`.

use super::{
    BrowserFeatureRow, CatalogCommandSearch, DeclarativeCommandWindow, DeclarativeCustomize,
    DeclarativeGuiEvent, DeclarativeModelBrowser, DeclarativeQuickAccess, DeclarativeRibbon,
    DeclarativeSoftwareUpdate, GenericPropertyPanel, SoftwareUpdateSnapshot,
};
use crate::{
    GuiAtlas, GuiFrame, GuiInputCapture, GuiInputEvent, GuiTextureResources,
    context_owner::create_owner_context,
    dockable_lifecycle::DockRegistry,
    engine::configure_owner_context,
    input::{apply_input, input_capture, validate_input},
    snapshot::capture_frame,
};
use imgui::{Condition, Context, WindowFlags};
use oblikovati_api::types::RibbonKey;
use oblikovati_command_core::{
    CommandCatalog, CommandRepl, KeyboardRouter, PropertyPanelSpec, RouteDecision,
};

const TOP_CHROME_HEIGHT: f32 = 88.0;
const STATUS_BAR_HEIGHT: f32 = 24.0;

/// Per-frame snapshot passed from `DesktopRuntime` into [`DeclarativeDesktopShell::draw_frame`].
pub struct DeclarativeFrameInput<'a> {
    pub extent: [u32; 2],
    pub framebuffer_scale: [f32; 2],
    pub delta_seconds: f32,
    pub events: &'a [GuiInputEvent],
    pub document_title: &'a str,
    pub ribbon_key: &'a RibbonKey,
    pub catalog: &'a CommandCatalog,
    pub repl: &'a CommandRepl,
    pub router: &'a KeyboardRouter,
    pub browser_rows: &'a [BrowserFeatureRow],
    pub status: Option<&'a str>,
}

/// Output packet emitted by [`DeclarativeDesktopShell::draw_frame`].
#[derive(Clone, Debug)]
pub struct DeclarativeFrameOutput {
    pub draws: GuiFrame,
    pub events: Vec<DeclarativeGuiEvent>,
    pub capture: GuiInputCapture,
    pub want_text_input: bool,
    pub popup_open: bool,
}

struct ShellWidgets {
    ribbon: DeclarativeRibbon,
    quick_access: DeclarativeQuickAccess,
    command_search: CatalogCommandSearch,
    command_window: DeclarativeCommandWindow,
    property_panel: GenericPropertyPanel,
    model_browser: DeclarativeModelBrowser,
    software_update: DeclarativeSoftwareUpdate,
    customize: DeclarativeCustomize,
    customize_open: bool,
    show_key_tips: bool,
}

impl ShellWidgets {
    fn new() -> Self {
        Self {
            ribbon: DeclarativeRibbon::default(),
            quick_access: DeclarativeQuickAccess::with_commands([
                "Create.Extrude",
                "Modify.Fillet",
                "Modify.Chamfer",
            ]),
            command_search: CatalogCommandSearch::default(),
            command_window: DeclarativeCommandWindow::default(),
            property_panel: GenericPropertyPanel::default(),
            model_browser: DeclarativeModelBrowser::default(),
            software_update: DeclarativeSoftwareUpdate::default(),
            customize: DeclarativeCustomize::default(),
            customize_open: false,
            show_key_tips: false,
        }
    }

    fn register_dockables(&self, registry: &mut DockRegistry) -> Result<(), String> {
        self.command_window.register_dockable(registry)?;
        self.property_panel.register_dockable(registry)?;
        self.model_browser.register_dockable(registry)?;
        self.software_update.register_dockable(registry)
    }

    fn draw_chrome(
        &mut self,
        ui: &imgui::Ui,
        input: &DeclarativeFrameInput<'_>,
        panel_events: &mut Vec<crate::declarative::PropertyPanelEvent>,
        events: &mut Vec<DeclarativeGuiEvent>,
    ) {
        let logical = ui.io().display_size;
        draw_top_chrome(
            ui,
            logical[0],
            input,
            &self.quick_access,
            self.show_key_tips,
            &mut self.command_search,
            &mut self.ribbon,
            &mut self.customize_open,
            events,
        );
        draw_dockspace(ui, logical);
        self.draw_docked_windows(ui, input, panel_events, events);
        let badge = self.software_update.snapshot().status_bar_badge();
        draw_status_bar(ui, logical, input.status, badge.as_deref(), events);
    }

    fn draw_docked_windows(
        &mut self,
        ui: &imgui::Ui,
        input: &DeclarativeFrameInput<'_>,
        panel_events: &mut Vec<crate::declarative::PropertyPanelEvent>,
        events: &mut Vec<DeclarativeGuiEvent>,
    ) {
        self.model_browser
            .draw(ui, input.document_title, input.browser_rows, events);
        self.property_panel.draw(ui, None, panel_events);
        self.command_window.draw(ui, input.repl, events);
        self.software_update.draw(ui, events);
        draw_customize_window(
            ui,
            input.router,
            &self.quick_access,
            &mut self.customize,
            &mut self.customize_open,
            events,
        );
    }
}

/// Complete declarative ImGui shell for `DesktopRuntime` (zero legacy `Gui*` dialog structs).
pub struct DeclarativeDesktopShell {
    context: Context,
    dock_lifecycle: DockRegistry,
    #[cfg(test)]
    _test_context_lease: crate::test_context::TestContextLease,
    atlas: GuiAtlas,
    resources: GuiTextureResources,
    widgets: ShellWidgets,
}

impl DeclarativeDesktopShell {
    /// Construct a fresh declarative ImGui shell with all dockable windows registered.
    pub fn new() -> Result<Self, String> {
        #[cfg(test)]
        let test_context_lease = crate::test_context::acquire();
        let mut context = create_owner_context()?;
        let atlas = configure_owner_context(&mut context)?;
        let resources = GuiTextureResources::new(atlas.clone(), [])?;
        let mut dock_lifecycle = DockRegistry::default();
        let widgets = ShellWidgets::new();
        widgets.register_dockables(&mut dock_lifecycle)?;
        Ok(Self {
            context,
            dock_lifecycle,
            #[cfg(test)]
            _test_context_lease: test_context_lease,
            atlas,
            resources,
            widgets,
        })
    }

    pub fn atlas(&self) -> &GuiAtlas {
        &self.atlas
    }

    pub fn resources(&self) -> &GuiTextureResources {
        &self.resources
    }

    pub fn open_property_panel(&mut self, spec: PropertyPanelSpec) {
        self.widgets.property_panel.open(spec);
    }

    pub fn update_property_panel(&mut self, spec: PropertyPanelSpec) {
        self.widgets.property_panel.update_spec(spec);
    }

    pub fn close_property_panel(&mut self) {
        self.widgets.property_panel.close();
    }

    pub fn property_panel(&self) -> &GenericPropertyPanel {
        &self.widgets.property_panel
    }

    pub fn property_panel_mut(&mut self) -> &mut GenericPropertyPanel {
        &mut self.widgets.property_panel
    }

    pub fn command_window(&self) -> &DeclarativeCommandWindow {
        &self.widgets.command_window
    }

    pub fn command_window_mut(&mut self) -> &mut DeclarativeCommandWindow {
        &mut self.widgets.command_window
    }

    pub fn command_search(&self) -> &CatalogCommandSearch {
        &self.widgets.command_search
    }

    pub fn command_search_mut(&mut self) -> &mut CatalogCommandSearch {
        &mut self.widgets.command_search
    }

    pub fn quick_access(&self) -> &DeclarativeQuickAccess {
        &self.widgets.quick_access
    }

    pub fn quick_access_mut(&mut self) -> &mut DeclarativeQuickAccess {
        &mut self.widgets.quick_access
    }

    pub fn model_browser(&self) -> &DeclarativeModelBrowser {
        &self.widgets.model_browser
    }

    pub fn model_browser_mut(&mut self) -> &mut DeclarativeModelBrowser {
        &mut self.widgets.model_browser
    }

    pub fn software_update(&self) -> &DeclarativeSoftwareUpdate {
        &self.widgets.software_update
    }

    pub fn software_update_mut(&mut self) -> &mut DeclarativeSoftwareUpdate {
        &mut self.widgets.software_update
    }

    pub fn set_update_snapshot(&mut self, snapshot: SoftwareUpdateSnapshot) {
        self.widgets.software_update.set_snapshot(snapshot);
    }

    pub fn ribbon_mut(&mut self) -> &mut DeclarativeRibbon {
        &mut self.widgets.ribbon
    }

    pub fn show_key_tips(&self) -> bool {
        self.widgets.show_key_tips
    }

    pub fn set_show_key_tips(&mut self, show: bool) {
        self.widgets.show_key_tips = show;
    }

    /// Forward a `KeyboardRouter` decision (`BeginCommandTyping`) into the docked Command Window.
    pub fn apply_route_decision(&mut self, decision: &RouteDecision) -> bool {
        self.widgets.command_window.apply_route_decision(decision)
    }

    /// Compile one declarative ImGui frame and return its owned `GuiFrame` packet and UI events.
    pub fn draw_frame(
        &mut self,
        input: DeclarativeFrameInput<'_>,
    ) -> Result<DeclarativeFrameOutput, String> {
        prepare_frame_io(&mut self.context, &input)?;
        let mut events = Vec::new();
        let (capture, want_text_input, popup_open) =
            self.render_frame_widgets(&input, &mut events)?;
        let draws = capture_frame(self.context.render(), input.extent, &self.resources)?;
        Ok(DeclarativeFrameOutput {
            draws,
            events,
            capture,
            want_text_input,
            popup_open,
        })
    }

    fn render_frame_widgets(
        &mut self,
        input: &DeclarativeFrameInput<'_>,
        events: &mut Vec<DeclarativeGuiEvent>,
    ) -> Result<(GuiInputCapture, bool, bool), String> {
        let mut panel_events = Vec::new();
        let ui = self.context.frame();
        self.dock_lifecycle.reconcile_native_tabs(ui)?;
        self.widgets
            .draw_chrome(ui, input, &mut panel_events, events);
        self.dock_lifecycle.reconcile_native_tabs(ui)?;
        Ok(collect_frame_capture(ui, panel_events, events))
    }
}

fn collect_frame_capture(
    ui: &imgui::Ui,
    panel_events: Vec<crate::declarative::PropertyPanelEvent>,
    events: &mut Vec<DeclarativeGuiEvent>,
) -> (GuiInputCapture, bool, bool) {
    let popup = crate::widget_abi::any_popup_open(ui);
    let want_text = ui.io().want_text_input;
    let mut cap = input_capture(ui.io());
    cap.popup = popup;
    for pe in panel_events {
        events.push(DeclarativeGuiEvent::PropertyPanel(pe));
    }
    (cap, want_text, popup)
}

fn prepare_frame_io(
    context: &mut Context,
    input: &DeclarativeFrameInput<'_>,
) -> Result<(), String> {
    let scale = valid_scale(input.framebuffer_scale);
    for event in input.events {
        validate_input(event, scale)?;
    }
    let io = context.io_mut();
    io.display_size = [
        input.extent[0] as f32 / scale[0],
        input.extent[1] as f32 / scale[1],
    ];
    io.display_framebuffer_scale = scale;
    io.delta_time = input.delta_seconds.clamp(1.0 / 240.0, 0.25);
    for event in input.events {
        apply_input(io, event, scale);
    }
    Ok(())
}

const CHROME_BAR_FLAGS: WindowFlags = WindowFlags::from_bits_truncate(
    WindowFlags::NO_TITLE_BAR.bits()
        | WindowFlags::NO_RESIZE.bits()
        | WindowFlags::NO_MOVE.bits()
        | WindowFlags::NO_SCROLLBAR.bits()
        | WindowFlags::NO_COLLAPSE.bits()
        | WindowFlags::NO_DOCKING.bits(),
);

const DOCKSPACE_FLAGS: WindowFlags = WindowFlags::from_bits_truncate(
    CHROME_BAR_FLAGS.bits()
        | WindowFlags::NO_BRING_TO_FRONT_ON_FOCUS.bits()
        | WindowFlags::NO_NAV_FOCUS.bits()
        | WindowFlags::NO_BACKGROUND.bits(),
);

#[allow(clippy::too_many_arguments)]
fn draw_top_chrome(
    ui: &imgui::Ui,
    width: f32,
    input: &DeclarativeFrameInput<'_>,
    quick_access: &DeclarativeQuickAccess,
    show_key_tips: bool,
    command_search: &mut CatalogCommandSearch,
    ribbon: &mut DeclarativeRibbon,
    customize_open: &mut bool,
    events: &mut Vec<DeclarativeGuiEvent>,
) {
    crate::widget_abi::window_geometry(ui, [0., 0.], [width, TOP_CHROME_HEIGHT], Condition::Always);
    ui.window("##declarative-top-chrome")
        .flags(CHROME_BAR_FLAGS)
        .build(|| {
            quick_access.draw(ui, input.catalog, show_key_tips, events);
            ui.same_line();
            command_search.draw(ui, input.catalog, Some(input.router), events);
            ui.same_line();
            if ui.small_button("Customize##open-customize") {
                *customize_open = !*customize_open;
            }
            ui.separator();
            ribbon.draw(ui, input.catalog, input.ribbon_key, events);
        });
}

fn draw_dockspace(ui: &imgui::Ui, logical: [f32; 2]) {
    let height = (logical[1] - TOP_CHROME_HEIGHT - STATUS_BAR_HEIGHT).max(64.0);
    crate::widget_abi::window_geometry(
        ui,
        [0., TOP_CHROME_HEIGHT],
        [logical[0], height],
        Condition::Always,
    );
    ui.window("##declarative-workspace-host")
        .flags(DOCKSPACE_FLAGS)
        .build(|| {
            let _ = crate::widget_abi::workspace_dockspace(ui, [logical[0], height]);
        });
}

fn draw_customize_window(
    ui: &imgui::Ui,
    router: &KeyboardRouter,
    quick_access: &DeclarativeQuickAccess,
    customize: &mut DeclarativeCustomize,
    customize_open: &mut bool,
    events: &mut Vec<DeclarativeGuiEvent>,
) {
    if !*customize_open {
        return;
    }
    let mut open = true;
    crate::widget_abi::window_size(ui, [420., 360.], Condition::FirstUseEver);
    ui.window("Customize Commands")
        .opened(&mut open)
        .collapsible(false)
        .build(|| customize.draw(ui, router, quick_access, events));
    *customize_open = open;
}

fn draw_status_bar(
    ui: &imgui::Ui,
    logical: [f32; 2],
    status: Option<&str>,
    update_badge: Option<&str>,
    events: &mut Vec<DeclarativeGuiEvent>,
) {
    let top = (logical[1] - STATUS_BAR_HEIGHT).max(0.0);
    crate::widget_abi::window_geometry(
        ui,
        [0., top],
        [logical[0], STATUS_BAR_HEIGHT],
        Condition::Always,
    );
    ui.window("##declarative-status-bar")
        .flags(CHROME_BAR_FLAGS)
        .build(|| {
            ui.text(status.unwrap_or("Ready"));
            if let Some(badge) = update_badge {
                ui.same_line();
                if ui.small_button(format!("{badge}##status-update-badge")) {
                    events.push(DeclarativeGuiEvent::OpenSoftwareUpdate);
                }
            }
        });
}

fn valid_scale(scale: [f32; 2]) -> [f32; 2] {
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
