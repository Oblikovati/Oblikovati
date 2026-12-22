// SPDX-License-Identifier: GPL-2.0-only
//! Thin native OS window + Vulkan + ImGui + AccessKit loop driving [`DesktopRuntime`]
//! as the live entry point for `crates/head/src/main.rs` (`oblikovati` binary).

use super::{
    DesktopRuntime,
    wire_server::{AutomationTcpServer, dispatch_wire_request},
};
use crate::{HeadOptions, HeadSummary};
use oblikovati_viewport::{
    GuiFrameCompiler, Viewport, ViewportGuiSubmission, ViewportOptions, ViewportPresentation,
    ViewportRuntime, ViewportWake, ViewportWindowAction,
};
use oblikovati_workspace::NativeDocumentFiles;
use std::{io::Write, path::PathBuf, time::Instant};

const DEFAULT_WINDOW_EXTENT: [u32; 2] = [1440, 900];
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
    let automation = bind_automation_server(listen, wake)?;
    while should_continue(&desktop, options, ctx.state.summary) {
        ctx.step_iteration(&mut desktop, automation.as_ref(), options)?;
    }
    ctx.view.close();
    Ok(ctx.state.summary)
}

fn init_desktop_runtime(
    documents: &[PathBuf],
) -> Result<DesktopRuntime<NativeDocumentFiles>, String> {
    let mut desktop = DesktopRuntime::new(NativeDocumentFiles, build_version_string())?
        .with_prompt_prefs_path(super::prompt_preferences::resolve_native_persist_path())?;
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

    fn step_iteration(
        &mut self,
        desktop: &mut DesktopRuntime<NativeDocumentFiles>,
        automation: Option<&AutomationTcpServer>,
        options: HeadOptions,
    ) -> Result<(), String> {
        sync_live_viewport_camera(desktop, &self.view);
        self.drain_automation_rpc(desktop, automation);
        pump_window_events(desktop, &mut self.view, &mut self.accessibility)?;
        #[cfg(target_os = "macos")]
        drain_macos_lifecycle(desktop);
        if !desktop.exit_requested() {
            self.render_frame_step(desktop)?;
            if let Some(server) = automation {
                server.publish(&desktop.take_viewport_pick_events());
            }
            sleep_if_interactive(options);
        }
        Ok(())
    }

    fn drain_automation_rpc(
        &mut self,
        desktop: &mut DesktopRuntime<NativeDocumentFiles>,
        automation: Option<&AutomationTcpServer>,
    ) {
        let Some(server) = automation else {
            return;
        };
        for pending in server.drain_pending() {
            let settle_err = is_capture_method(&pending.request.method)
                .then(|| self.settle_for_capture(desktop).err())
                .flatten();
            let view = &mut self.view;
            let mut capture = || match &settle_err {
                Some(err) => Err(err.clone()),
                None => view.capture(),
            };
            let reply = dispatch_wire_request(desktop, &pending.request, &mut capture);
            server.finish(pending, reply, &desktop.take_viewport_pick_events());
        }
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
        let gui_output = desktop.step_frame(extent, scale, self.state.elapsed_dt())?;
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

fn is_capture_method(method: &str) -> bool {
    matches!(
        method,
        oblikovati_api::wire::METHOD_VIEWPORT_CAPTURE
            | oblikovati_api::wire::METHOD_VIEWPORT_CAPTURE_WINDOW
    )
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
) -> bool {
    if desktop.exit_requested() {
        return false;
    }
    options.frames.is_none_or(|limit| summary.attempts < limit)
}

fn upload_viewport_state(
    view: &mut Viewport,
    desktop: &mut DesktopRuntime<NativeDocumentFiles>,
    last_title: &mut String,
) -> Result<(), String> {
    if desktop.take_scene_dirty() {
        view.submit(desktop.current_scene())?;
    }
    if desktop.take_camera_dirty() {
        view.set_camera(desktop.current_camera())?;
    }
    let title = desktop.window_title();
    if title != last_title.as_str() {
        view.set_title(title)?;
        last_title.clear();
        last_title.push_str(title);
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

#[cfg(target_os = "linux")]
type PlatformAccessibility = crate::accessibility::unix::UnixFrameAccessibility;

#[cfg(target_os = "windows")]
type PlatformAccessibility = Option<crate::accessibility::windows::WindowsFrameAccessibility>;

#[cfg(target_os = "macos")]
type PlatformAccessibility = Option<super::macos_accessibility::MacosFrameAccessibility>;

type NativeViewportParts = (
    Viewport,
    PlatformAccessibility,
    ViewportWake,
    ViewportRuntime,
);

#[cfg(target_os = "linux")]
fn open_native_viewport() -> Result<NativeViewportParts, String> {
    let options = ViewportOptions {
        validation: cfg!(debug_assertions)
            && std::env::var_os("OBLIKOVATI_VULKAN_VALIDATION").as_deref()
                != Some(std::ffi::OsStr::new("0")),
        ..ViewportOptions::default()
    };
    let runtime = ViewportRuntime::new(options)?;
    let wake = ViewportWake::new()?;
    let a11y_wake = wake.clone();
    let view = runtime.open_window("Oblikovati", DEFAULT_WINDOW_EXTENT)?;
    let accessibility = crate::accessibility::unix::UnixFrameAccessibility::new(move || {
        let _ = a11y_wake.wake();
    });
    Ok((view, accessibility, wake, runtime))
}

#[cfg(target_os = "windows")]
fn open_native_viewport() -> Result<NativeViewportParts, String> {
    let options = ViewportOptions {
        validation: std::env::var_os("OBLIKOVATI_VULKAN_VALIDATION").as_deref()
            == Some(std::ffi::OsStr::new("1")),
        ..ViewportOptions::default()
    };
    let runtime = ViewportRuntime::new(options)?;
    let wake = ViewportWake::new()?;
    let mut adapter = None;
    let view = runtime.open_window_with_setup("Oblikovati", DEFAULT_WINDOW_EXTENT, |hwnd| {
        let signal = wake.clone();
        adapter = Some(
            crate::accessibility::windows::WindowsFrameAccessibility::new(hwnd, move || {
                let _ = signal.wake();
            }),
        );
    })?;
    Ok((view, adapter, wake, runtime))
}

#[cfg(target_os = "macos")]
fn open_native_viewport() -> Result<NativeViewportParts, String> {
    let options = ViewportOptions {
        validation: std::env::var_os("OBLIKOVATI_VULKAN_VALIDATION").as_deref()
            == Some(std::ffi::OsStr::new("1")),
        ..ViewportOptions::default()
    };
    let runtime = ViewportRuntime::new(options)?;
    let wake = ViewportWake::new()?;
    let mut adapter = None;
    let view = runtime.open_window_with_setup("Oblikovati", DEFAULT_WINDOW_EXTENT, |view_ptr| {
        let signal = wake.clone();
        adapter = super::macos_accessibility::MacosFrameAccessibility::new(view_ptr, move || {
            let _ = signal.wake();
        });
    })?;
    Ok((view, adapter, wake, runtime))
}

#[cfg(target_os = "linux")]
fn update_accessibility(
    accessibility: &mut PlatformAccessibility,
    view: &Viewport,
    desktop: &DesktopRuntime<NativeDocumentFiles>,
    extent: [u32; 2],
) -> Result<(), String> {
    let bounds = view.window_screen_bounds()?;
    let rect = accesskit::Rect::new(
        f64::from(bounds[0]),
        f64::from(bounds[1]),
        f64::from(bounds[0] + bounds[2]),
        f64::from(bounds[1] + bounds[3]),
    );
    accessibility.update(desktop.frame_semantics(extent), rect, true);
    Ok(())
}

#[cfg(target_os = "linux")]
fn next_accessibility_request(
    accessibility: &PlatformAccessibility,
) -> Option<crate::accessibility::actions::FrameRequest> {
    accessibility.next_request()
}

#[cfg(any(target_os = "windows", target_os = "macos"))]
fn next_accessibility_request(
    accessibility: &PlatformAccessibility,
) -> Option<crate::accessibility::actions::FrameRequest> {
    accessibility
        .as_ref()
        .and_then(|adapter| adapter.next_request())
}

#[cfg(any(target_os = "windows", target_os = "macos"))]
fn update_accessibility(
    accessibility: &mut PlatformAccessibility,
    _view: &Viewport,
    desktop: &DesktopRuntime<NativeDocumentFiles>,
    extent: [u32; 2],
) -> Result<(), String> {
    if let Some(adapter) = accessibility.as_mut() {
        adapter.update(desktop.frame_semantics(extent));
    }
    Ok(())
}
