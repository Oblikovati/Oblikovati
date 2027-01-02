// SPDX-License-Identifier: GPL-2.0-only
//! Thin native OS window + Vulkan + ImGui + AccessKit loop driving [`DesktopRuntime`]
//! as the live entry point for `crates/head/src/main.rs` (`oblikovati` binary).

// The add-in controls call foreign code, so each of them needs an unsafe block with its reason.
#[allow(unsafe_code)]
pub(super) mod addin_bridge;
mod clients;
pub(super) mod drawing_accessibility;
pub(super) mod drawing_windows;
mod frame_pace;
mod model_pictures;
mod platform;
pub(super) mod previews;
mod request_order;

use self::{
    addin_bridge::{NativeAddInBridge, WindowSurface, WindowWake},
    clients::AutomationClients,
    frame_pace::FramePace,
    platform::{
        PlatformAccessibility, follow_window_focus, next_accessibility_request,
        open_native_viewport, update_accessibility,
    },
};
use super::{DesktopRuntime, view_upload::upload_viewport_state};
use crate::{HeadOptions, HeadSummary};
use oblikovati_gui::GuiWindowAction;
use oblikovati_viewport::{
    GuiFrame, GuiFrameCompiler, Viewport, ViewportGuiSubmission, ViewportRuntime, ViewportWake,
    ViewportWindowAction,
};
use oblikovati_workspace::NativeDocumentFiles;
use std::{path::PathBuf, time::Instant};

const EVENT_POLL_LIMIT: usize = 64;

/// Launch the live `Workspace`-backed desktop application on Linux, Windows, or macOS.
pub fn run_desktop_documents(
    options: HeadOptions,
    documents: &[PathBuf],
) -> Result<HeadSummary, String> {
    run_desktop_documents_with_automation(options, documents, None)
}

/// Launch the live `Workspace`-backed desktop application with an optional loopback JSON-line
/// wire automation server (`--automation-listen HOST:PORT`).
pub fn run_desktop_documents_with_automation(
    options: HeadOptions,
    documents: &[PathBuf],
    listen: Option<&str>,
) -> Result<HeadSummary, String> {
    let mut desktop = init_desktop_runtime(documents)?;
    let (mut ctx, wake) = open_prepared_context(&mut desktop, listen.is_some())?;
    let mut addins = NativeAddInBridge::start_from_environment(WindowWake(wake.clone()))?;
    let outcome = AutomationClients::listen(listen, wake)
        .and_then(|mut clients| ctx.run(&mut desktop, &mut clients, &mut addins, options));
    // An add-in must stop before its host window, also after a failed frame.
    let retired = addins.finish(&mut desktop, &mut ctx);
    ctx.view.close();
    combine_shutdown_results(outcome, retired, ctx.state.summary)
}

fn open_prepared_context(
    desktop: &mut DesktopRuntime<NativeDocumentFiles>,
    settle: bool,
) -> Result<(NativeLoopContext, ViewportWake), String> {
    let (mut ctx, wake) = NativeLoopContext::open(desktop)?;
    desktop.frame.takes_pictures = true;
    if let Ok(initial_extent) = ctx.view.drawable_extent() {
        desktop.sync_window_extent(initial_extent);
    }
    if settle {
        ctx.settle_for_capture(desktop)?;
    }
    Ok((ctx, wake))
}

fn combine_shutdown_results(
    outcome: Result<(), String>,
    retired: Result<(), String>,
    summary: HeadSummary,
) -> Result<HeadSummary, String> {
    match (outcome, retired) {
        (Err(run), Err(stop)) => Err(format!("{run}; {stop}")),
        (outcome, retired) => outcome.and(retired).map(|()| summary),
    }
}

type AddIns = NativeAddInBridge<WindowWake>;

fn init_desktop_runtime(
    documents: &[PathBuf],
) -> Result<DesktopRuntime<NativeDocumentFiles>, String> {
    let mut desktop = DesktopRuntime::new(NativeDocumentFiles, build_version_string())?
        .with_prompt_prefs_path(super::prompt_preferences::resolve_native_persist_path())?;
    desktop.start_producer_digest();
    desktop.open_initial_paths(documents)?;
    desktop.run_startup_action()?;
    desktop.run_startup_update_check_if_enabled();
    Ok(desktop)
}

struct NativeLoopContext {
    view: Viewport,
    accessibility: PlatformAccessibility,
    compiler: GuiFrameCompiler,
    textures: oblikovati_gui::GuiTextureResources,
    state: LoopState,
    drawings: drawing_windows::DrawingWindows,
    pace: FramePace,
    order: request_order::RequestOrder,
    wake: ViewportWake,
    /// The last field: the views close before their renderer.
    renderer: ViewportRuntime,
}

impl NativeLoopContext {
    fn open(desktop: &DesktopRuntime<NativeDocumentFiles>) -> Result<(Self, ViewportWake), String> {
        let (view, accessibility, wake, renderer) = open_native_viewport()?;
        let textures = desktop.shell().resources().clone();
        let compiler = GuiFrameCompiler::with_resources(&textures)?;
        let ctx = Self {
            view,
            accessibility,
            compiler,
            textures,
            state: LoopState::new(),
            drawings: drawing_windows::DrawingWindows::default(),
            pace: FramePace::default(),
            order: Default::default(),
            wake: wake.clone(),
            renderer,
        };
        Ok((ctx, wake))
    }

    fn run(
        &mut self,
        desktop: &mut DesktopRuntime<NativeDocumentFiles>,
        clients: &mut AutomationClients,
        addins: &mut AddIns,
        options: HeadOptions,
    ) -> Result<(), String> {
        desktop.keep_graphics_adapter(self.renderer.device_name(), self.renderer.driver_name());
        while should_continue(desktop, options, self.state.summary, addins.starting()) {
            self.step_iteration(desktop, clients, addins, options)?;
        }
        Ok(())
    }

    fn step_iteration(
        &mut self,
        desktop: &mut DesktopRuntime<NativeDocumentFiles>,
        clients: &mut AutomationClients,
        addins: &mut AddIns,
        options: HeadOptions,
    ) -> Result<(), String> {
        sync_live_viewport_camera(desktop, &self.view);
        self.pump_events(desktop)?;
        self.poll_clients_and_addins(desktop, clients, addins)?;
        #[cfg(target_os = "macos")]
        drain_macos_lifecycle(desktop);
        if !desktop.exit_requested() {
            self.render_frame_step(desktop)?;
            clients.publish(&addins.route(desktop.take_viewport_pick_events()));
            self.wait_for_change(options)?;
        }
        Ok(())
    }

    /// Sleep until an event, a worker, or a timed effect needs a frame (#4429).
    fn wait_for_change(&mut self, options: HeadOptions) -> Result<(), String> {
        // A run with a number of frames is a check, thus it does not wait.
        if options.frames.is_some() || self.order.delays() {
            return Ok(());
        }
        let drawings = self.drawings.views();
        let limit = Some(self.pace.wait());
        let ready = self
            .view
            .wait_events_for_windows(&drawings, &self.wake, limit)?;
        self.pace.note_wait(ready);
        Ok(())
    }

    fn pump_events(
        &mut self,
        desktop: &mut DesktopRuntime<NativeDocumentFiles>,
    ) -> Result<(), String> {
        if pump_window_events(desktop, &mut self.view, &mut self.accessibility)? {
            self.state.shown = None;
        }
        Ok(())
    }

    fn poll_clients_and_addins(
        &mut self,
        desktop: &mut DesktopRuntime<NativeDocumentFiles>,
        clients: &mut AutomationClients,
        addins: &mut AddIns,
    ) -> Result<(), String> {
        let input = request_order::FrameInput {
            is_new: desktop.has_waiting_events(),
            is_left: self.pace.has_input(),
        };
        if self.order.admits(input) {
            clients.answer(self, desktop, addins);
        }
        clients.publish(&addins.poll(desktop, self)?);
        clients.tell_all(&addins.take_changes());
        Ok(())
    }

    fn settle_for_capture(
        &mut self,
        desktop: &mut DesktopRuntime<NativeDocumentFiles>,
    ) -> Result<(), String> {
        for _ in 0..4 {
            self.pump_events(desktop)?;
            let before = self.state.summary.completed;
            self.render_frame_step(desktop)?;
            if self.state.summary.completed > before {
                return Ok(());
            }
        }
        Err("viewport capture: failed to present a settled desktop frame within 4 attempts".into())
    }

    fn render_frame_step(
        &mut self,
        desktop: &mut DesktopRuntime<NativeDocumentFiles>,
    ) -> Result<(), String> {
        if self.view.is_presentable() {
            previews::keep_front_picture(&mut self.view, desktop, self.state.presented_document)?;
        }
        let (extent, elapsed, gui_output) = self.step_desktop_gui(desktop)?;
        self.upload_and_update_accessibility(desktop, extent, &gui_output)?;
        self.state.summary.attempts = self.state.summary.attempts.saturating_add(1);
        let presented = self.show_frame(desktop, gui_output.draws);
        self.drawings.step(desktop, &self.renderer, elapsed);
        let is_new = matches!(presented, Ok(true));
        self.pace.note_frame(is_new, gui_output.activity);
        if self.view.is_presentable() {
            presented.map(|_| ())
        } else {
            Ok(())
        }
    }

    fn step_desktop_gui(
        &mut self,
        desktop: &mut DesktopRuntime<NativeDocumentFiles>,
    ) -> Result<([u32; 2], f32, oblikovati_gui::GuiFrameOutput), String> {
        let extent = self.view.drawable_extent()?;
        desktop.frame.window_maximized = self.view.window_maximized()?;
        desktop.watch_display(|| self.view.display_name());
        let elapsed = self.state.elapsed_dt();
        let gui_output = desktop.step_frame(extent, [self.view.backing_scale(); 2], elapsed)?;
        if let Some(action) = gui_output.window_action {
            self.view.window_action(viewport_window_action(action))?;
        }
        Ok((extent, elapsed, gui_output))
    }

    fn upload_and_update_accessibility(
        &mut self,
        desktop: &mut DesktopRuntime<NativeDocumentFiles>,
        extent: [u32; 2],
        gui_output: &oblikovati_gui::GuiFrameOutput,
    ) -> Result<(), String> {
        self.refresh_compiler_resources(&gui_output.draws.resources)?;
        desktop.draw_requested_pictures(&self.renderer);
        desktop.draw_window_tiles(&self.renderer);
        upload_viewport_state(&mut self.view, desktop, &mut self.state.last_title)?;
        let semantics = desktop.frame_semantics(extent);
        let active = !self.drawings.hold(desktop.active_document_number());
        update_accessibility(&mut self.accessibility, &self.view, semantics, active)
    }

    /// Give the frame to the screen. The result is false when the screen has this picture already.
    fn show_frame(
        &mut self,
        desktop: &mut DesktopRuntime<NativeDocumentFiles>,
        frame: GuiFrame,
    ) -> Result<bool, String> {
        if !self.view.is_presentable() {
            self.state.shown = None;
            return Ok(false);
        }
        let is_new = !self.is_on_screen(desktop, &frame);
        if is_new && !self.submit_and_present(desktop, &frame)? {
            self.state.shown = None;
            return Ok(true);
        }
        self.state.shown = Some(frame);
        self.state.summary.completed = self.state.summary.completed.saturating_add(1);
        self.state.presented_document = desktop.active_document_number();
        Ok(is_new)
    }

    /// The view forgets its completed frame at each change of the model, the camera, or the size.
    fn is_on_screen(
        &self,
        desktop: &DesktopRuntime<NativeDocumentFiles>,
        frame: &GuiFrame,
    ) -> bool {
        let completed = self.view.completed_generations();
        completed.is_some()
            && self.state.shown.as_ref() == Some(frame)
            && !desktop.shell().needs_immediate_preview_capture(completed)
    }

    /// The result is false when the window changed its size during the frame.
    fn submit_and_present(
        &mut self,
        desktop: &mut DesktopRuntime<NativeDocumentFiles>,
        frame: &GuiFrame,
    ) -> Result<bool, String> {
        let submission = self.view.submit_gui_frame_checked(&self.compiler, frame)?;
        Ok(matches!(submission, ViewportGuiSubmission::Accepted)
            && previews::present_with_front_picture(&mut self.view, desktop)?)
    }

    fn refresh_compiler_resources(
        &mut self,
        resources: &oblikovati_gui::GuiTextureResources,
    ) -> Result<(), String> {
        if &self.textures != resources {
            self.compiler = self.compiler.with_updated_resources(resources)?;
            self.textures = resources.clone();
        }
        Ok(())
    }
}

impl WindowSurface<NativeDocumentFiles> for NativeLoopContext {
    fn settle(&mut self, desktop: &mut DesktopRuntime<NativeDocumentFiles>) -> Result<(), String> {
        self.settle_for_capture(desktop)
    }

    fn capture(&mut self) -> Result<oblikovati_viewport::ViewportCapture, String> {
        self.view.capture()
    }
}

struct LoopState {
    last_title: String,
    last_tick: Instant,
    summary: HeadSummary,
    /// The document that the last completed frame shows.
    presented_document: Option<u64>,
    /// The GUI of the picture on the screen. An equal frame needs no second presentation.
    shown: Option<GuiFrame>,
}

impl LoopState {
    fn new() -> Self {
        Self {
            last_title: String::new(),
            last_tick: Instant::now(),
            summary: HeadSummary::default(),
            presented_document: None,
            shown: None,
        }
    }

    fn elapsed_dt(&mut self) -> f32 {
        let dt = self
            .last_tick
            .elapsed()
            .as_secs_f32()
            .clamp(1.0 / 240.0, 0.25);
        self.last_tick = Instant::now();
        dt
    }
}

fn sync_live_viewport_camera(desktop: &mut DesktopRuntime<NativeDocumentFiles>, view: &Viewport) {
    if desktop.camera_dirty() {
        return;
    }
    if let Ok(camera) = view.camera_state() {
        desktop.sync_viewport_camera(camera);
    }
}

/// The result tells if an event damaged the picture on the screen.
fn pump_window_events(
    desktop: &mut DesktopRuntime<NativeDocumentFiles>,
    view: &mut Viewport,
    accessibility: &mut PlatformAccessibility,
) -> Result<bool, String> {
    let mut is_damaged = false;
    for event in view.poll_events(EVENT_POLL_LIMIT)? {
        follow_window_focus(accessibility, &event);
        is_damaged |= drawing_windows::damages_picture(&event);
        desktop.push_viewport_event(event);
    }
    drain_accessibility_requests(desktop, view, accessibility)?;
    Ok(is_damaged)
}

fn drain_accessibility_requests(
    desktop: &mut DesktopRuntime<NativeDocumentFiles>,
    view: &mut Viewport,
    accessibility: &PlatformAccessibility,
) -> Result<(), String> {
    while let Some(request) = next_accessibility_request(accessibility) {
        apply_accessibility_request(desktop, view, request)?;
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AccessibilityAction {
    Window(ViewportWindowAction),
    Exit,
    Answer(oblikovati_gui::GuiClosePromptChoice),
    Focus,
}

pub(super) fn classify_accessibility_request(
    request: crate::accessibility::actions::FrameRequest,
) -> AccessibilityAction {
    use crate::accessibility::{actions::FrameRequest, frame::FrameControl};
    match request {
        FrameRequest::Click(FrameControl::Minimize) => {
            AccessibilityAction::Window(ViewportWindowAction::Minimize)
        }
        FrameRequest::Click(FrameControl::Maximize) => {
            AccessibilityAction::Window(ViewportWindowAction::ToggleMaximize)
        }
        FrameRequest::Click(FrameControl::Close) => AccessibilityAction::Exit,
        FrameRequest::Click(FrameControl::Answer(choice)) => AccessibilityAction::Answer(choice),
        FrameRequest::Focus(_) => AccessibilityAction::Focus,
    }
}

/// The GUI draws the title bar, but only the native window can move or change its size.
fn viewport_window_action(action: GuiWindowAction) -> ViewportWindowAction {
    match action {
        GuiWindowAction::Minimize => ViewportWindowAction::Minimize,
        GuiWindowAction::ToggleMaximize => ViewportWindowAction::ToggleMaximize,
        GuiWindowAction::Move => ViewportWindowAction::Move,
    }
}

fn apply_accessibility_request(
    desktop: &mut DesktopRuntime<NativeDocumentFiles>,
    view: &mut Viewport,
    request: crate::accessibility::actions::FrameRequest,
) -> Result<(), String> {
    match classify_accessibility_request(request) {
        AccessibilityAction::Window(action) => view.window_action(action),
        AccessibilityAction::Exit => {
            desktop.handle_close_requested();
            Ok(())
        }
        AccessibilityAction::Answer(choice) => {
            desktop.answer_close_prompt(choice);
            Ok(())
        }
        AccessibilityAction::Focus => view.request_accessible_focus(),
    }
}

#[cfg(target_os = "macos")]
fn drain_macos_lifecycle(desktop: &mut DesktopRuntime<NativeDocumentFiles>) {
    let opened = oblikovati_viewport::drain_macos_open_documents();
    if !opened.is_empty() {
        let _ = desktop.open_initial_paths(&opened);
    }
    for command_id in oblikovati_viewport::drain_macos_menu_commands() {
        let _ = desktop.start_command(&command_id);
    }
}

fn should_continue(
    desktop: &DesktopRuntime<NativeDocumentFiles>,
    options: HeadOptions,
    summary: HeadSummary,
    addins_starting: bool,
) -> bool {
    if desktop.exit_requested() {
        return false;
    }
    // A limited run must still show if the add-ins start.
    addins_starting || options.frames.is_none_or(|limit| summary.attempts < limit)
}

#[cfg(test)]
mod native_window_tests;

fn build_version_string() -> String {
    oblikovati_cli::BuildIdentity::parse(oblikovati_cli::BUILD_MANIFEST)
        .map(|id| id.version)
        .unwrap_or_else(|_| "0.1.0".into())
}
