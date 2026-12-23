// SPDX-License-Identifier: GPL-2.0-only
//! Thin native OS window + Vulkan + ImGui + AccessKit loop driving [`DesktopRuntime`]
//! as the live entry point for `crates/head/src/main.rs` (`oblikovati` binary).

// The add-in controls call foreign code, so each of them needs an unsafe block with its reason.
#[allow(unsafe_code)]
pub(super) mod addin_bridge;
mod platform;

use self::{
    addin_bridge::{NativeAddInBridge, WindowSurface, WindowWake, with_settled_capture},
    platform::{
        PlatformAccessibility, next_accessibility_request, open_native_viewport,
        update_accessibility,
    },
};
use super::{
    DesktopRuntime,
    sketch_preview::SketchPreviewUpdate,
    wire_server::{
        AutomationTcpServer, WireRequest, WireResponse, decode_wire_reply, dispatch_wire_request,
    },
};
use crate::{HeadOptions, HeadSummary};
use oblikovati_api::wire::ViewportPickedEvent;
use oblikovati_gui::GuiWindowAction;
use oblikovati_viewport::{
    GuiFrameCompiler, Viewport, ViewportGuiSubmission, ViewportPresentation, ViewportRuntime,
    ViewportWake, ViewportWindowAction,
};
use oblikovati_workspace::NativeDocumentFiles;
use std::{io::Write, path::PathBuf, time::Instant};

const EVENT_POLL_LIMIT: usize = 64;
const IDLE_SLEEP_MS: u64 = 16;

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
    let (mut ctx, wake, _viewport_runtime) = NativeLoopContext::open(&desktop)?;
    if let Ok(initial_extent) = ctx.view.drawable_extent() {
        desktop.sync_window_extent(initial_extent);
    }
    if listen.is_some() {
        ctx.settle_for_capture(&mut desktop)?;
    }
    let mut addins = NativeAddInBridge::start_from_environment(WindowWake(wake.clone()))?;
    let outcome = bind_automation_server(listen, wake)
        .and_then(|server| ctx.run(&mut desktop, server.as_ref(), &mut addins, options));
    // An add-in must stop before its host window, also after a failed frame.
    let retired = addins.finish(&mut desktop, &mut ctx);
    ctx.view.close();
    match (outcome, retired) {
        (Err(run), Err(stop)) => Err(format!("{run}; {stop}")),
        (outcome, retired) => outcome.and(retired).map(|()| ctx.state.summary),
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
    desktop.run_startup_update_check_if_enabled();
    Ok(desktop)
}

struct NativeLoopContext {
    view: Viewport,
    accessibility: PlatformAccessibility,
    compiler: GuiFrameCompiler,
    textures: oblikovati_gui::GuiTextureResources,
    state: LoopState,
}

impl NativeLoopContext {
    fn open(
        desktop: &DesktopRuntime<NativeDocumentFiles>,
    ) -> Result<(Self, ViewportWake, ViewportRuntime), String> {
        let (view, accessibility, wake, runtime) = open_native_viewport()?;
        let textures = desktop.shell().resources().clone();
        let compiler = GuiFrameCompiler::with_resources(&textures)?;
        let ctx = Self {
            view,
            accessibility,
            compiler,
            textures,
            state: LoopState::new(),
        };
        Ok((ctx, wake, runtime))
    }

    fn run(
        &mut self,
        desktop: &mut DesktopRuntime<NativeDocumentFiles>,
        automation: Option<&AutomationTcpServer>,
        addins: &mut AddIns,
        options: HeadOptions,
    ) -> Result<(), String> {
        while should_continue(desktop, options, self.state.summary, addins.starting()) {
            self.step_iteration(desktop, automation, addins, options)?;
        }
        Ok(())
    }

    fn step_iteration(
        &mut self,
        desktop: &mut DesktopRuntime<NativeDocumentFiles>,
        automation: Option<&AutomationTcpServer>,
        addins: &mut AddIns,
        options: HeadOptions,
    ) -> Result<(), String> {
        sync_live_viewport_camera(desktop, &self.view);
        self.drain_automation_rpc(desktop, automation, addins);
        publish(automation, &addins.poll(desktop, self)?);
        pump_window_events(desktop, &mut self.view, &mut self.accessibility)?;
        #[cfg(target_os = "macos")]
        drain_macos_lifecycle(desktop);
        if !desktop.exit_requested() {
            self.render_frame_step(desktop)?;
            publish(
                automation,
                &addins.route(desktop.take_viewport_pick_events()),
            );
            sleep_if_interactive(options);
        }
        Ok(())
    }

    fn drain_automation_rpc(
        &mut self,
        desktop: &mut DesktopRuntime<NativeDocumentFiles>,
        automation: Option<&AutomationTcpServer>,
        addins: &mut AddIns,
    ) {
        let Some(server) = automation else {
            return;
        };
        for pending in server.drain_pending() {
            let reply = self.answer_client(desktop, addins, &pending.request);
            let events = addins.route(desktop.take_viewport_pick_events());
            if reply.error.is_none() {
                addins.note_other_client_call(&pending.request.method);
            }
            server.finish(pending, reply, &events);
        }
    }

    fn answer_client(
        &mut self,
        desktop: &mut DesktopRuntime<NativeDocumentFiles>,
        addins: &AddIns,
        request: &WireRequest,
    ) -> WireResponse {
        let params = request.params.to_string();
        if let Some(reply) = addins.catalog_reply(&request.method, params.as_bytes()) {
            return decode_wire_reply(request.id, reply);
        }
        with_settled_capture(desktop, self, &request.method, |desktop, capture| {
            dispatch_wire_request(desktop, request, capture)
        })
    }

    fn settle_for_capture(
        &mut self,
        desktop: &mut DesktopRuntime<NativeDocumentFiles>,
    ) -> Result<(), String> {
        for _ in 0..4 {
            pump_window_events(desktop, &mut self.view, &mut self.accessibility)?;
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
        let extent = self.view.drawable_extent()?;
        let scale = [self.view.backing_scale(), self.view.backing_scale()];
        desktop.frame.window_maximized = self.view.window_maximized()?;
        let gui_output = desktop.step_frame(extent, scale, self.state.elapsed_dt())?;
        if let Some(action) = gui_output.window_action {
            self.view.window_action(viewport_window_action(action))?;
        }
        self.refresh_compiler_resources(&gui_output.draws.resources)?;
        upload_viewport_state(&mut self.view, desktop, &mut self.state.last_title)?;
        update_accessibility(&mut self.accessibility, &self.view, desktop, extent)?;
        self.state.summary.attempts = self.state.summary.attempts.saturating_add(1);
        if submit_and_present(&mut self.view, &self.compiler, &gui_output.draws)? {
            self.state.summary.completed = self.state.summary.completed.saturating_add(1);
        }
        Ok(())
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

fn publish(automation: Option<&AutomationTcpServer>, events: &[ViewportPickedEvent]) {
    if let Some(server) = automation {
        server.publish(events);
    }
}

struct LoopState {
    last_title: String,
    last_tick: Instant,
    summary: HeadSummary,
}

impl LoopState {
    fn new() -> Self {
        Self {
            last_title: String::new(),
            last_tick: Instant::now(),
            summary: HeadSummary::default(),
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

fn bind_automation_server(
    listen: Option<&str>,
    wake: ViewportWake,
) -> Result<Option<AutomationTcpServer>, String> {
    let Some(addr) = listen else {
        return Ok(None);
    };
    let server = AutomationTcpServer::bind_with_wake(addr, Some(wake))?;
    let mut stdout = std::io::stdout().lock();
    let _ = writeln!(stdout, "OBK_AUTOMATION_ADDR={}", server.local_addr());
    let _ = stdout.flush();
    Ok(Some(server))
}

fn sleep_if_interactive(options: HeadOptions) {
    if options.frames.is_none() {
        std::thread::sleep(std::time::Duration::from_millis(IDLE_SLEEP_MS));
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

fn pump_window_events(
    desktop: &mut DesktopRuntime<NativeDocumentFiles>,
    view: &mut Viewport,
    accessibility: &mut PlatformAccessibility,
) -> Result<(), String> {
    for event in view.poll_events(EVENT_POLL_LIMIT)? {
        #[cfg(target_os = "macos")]
        if let oblikovati_viewport::ViewportEvent::Focus(focused) = event
            && let Some(adapter) = accessibility.as_mut()
        {
            adapter.set_focus(focused);
        }
        desktop.push_viewport_event(event);
    }
    drain_accessibility_requests(desktop, view, accessibility)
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

fn upload_viewport_state(
    view: &mut Viewport,
    desktop: &mut DesktopRuntime<NativeDocumentFiles>,
    last_title: &mut String,
) -> Result<(), String> {
    upload_scene(view, desktop)?;
    if let Some(background) = desktop.viewport_background() {
        view.set_background(background)?;
    }
    if let Some(source) = desktop.take_sketch_overlay() {
        view.set_sketch_overlay_source(source)?;
        desktop.report_sketch_declines(view.sketch_overlay_declines()?);
    }
    if let Some(overlay) = desktop.take_work_overlay() {
        view.set_datum_planes(&overlay.planes)?;
        view.set_datum_axes(&overlay.lines)?;
    }
    if let Some(source) = desktop.take_sketch_preview() {
        show_sketch_preview(view, desktop, source)?;
    }
    if let Some(palette) = desktop.sketch_palette() {
        view.set_sketch_palette(palette)?;
    }
    let title = desktop.window_title();
    if title != last_title.as_str() {
        view.set_title(title)?;
        last_title.clear();
        last_title.push_str(title);
    }
    Ok(())
}

/// The stripes of a zebra follow the camera, thus a move colors the faces again.
fn upload_scene(
    view: &mut Viewport,
    desktop: &mut DesktopRuntime<NativeDocumentFiles>,
) -> Result<(), String> {
    let moved = desktop.take_camera_dirty();
    if moved {
        view.set_camera(desktop.current_camera())?;
    }
    let shader = desktop.surface_shader();
    let recolored = view.set_diagnostic_shader(None, shader)?;
    if desktop.take_scene_dirty() || recolored || (moved && shader.is_some()) {
        view.submit(desktop.current_scene())?;
    }
    Ok(())
}

/// Strokes that cannot be sampled must not end the window; the user sees the reason.
fn show_sketch_preview(
    view: &mut Viewport,
    desktop: &mut DesktopRuntime<NativeDocumentFiles>,
    source: SketchPreviewUpdate,
) -> Result<(), String> {
    if let Err(cause) = view.set_sketch_preview_source(source) {
        desktop.report_preview_failure(&cause);
        view.set_sketch_preview_source(None)?;
    }
    Ok(())
}

fn submit_and_present(
    view: &mut Viewport,
    compiler: &GuiFrameCompiler,
    frame: &oblikovati_viewport::GuiFrame,
) -> Result<bool, String> {
    match view.submit_gui_frame_checked(compiler, frame)? {
        ViewportGuiSubmission::SurfaceChanged(_) => Ok(false),
        ViewportGuiSubmission::Accepted => match view.present()? {
            ViewportPresentation::Completed(_) => Ok(true),
            ViewportPresentation::SurfaceChanged(_) => Ok(false),
        },
    }
}

fn build_version_string() -> String {
    oblikovati_cli::BuildIdentity::parse(oblikovati_cli::BUILD_MANIFEST)
        .map(|id| id.version)
        .unwrap_or_else(|_| "0.1.0".into())
}
