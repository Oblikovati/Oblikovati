// SPDX-License-Identifier: GPL-2.0-only
//! Thin native OS window + Vulkan + ImGui + AccessKit loop driving [`DesktopRuntime`]
//! as the live entry point for `crates/head/src/main.rs` (`oblikovati` binary).

use super::{
    DesktopRuntime,
    addin_bridge::NativeAddInBridge,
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
    let mut desktop = DesktopRuntime::new(NativeDocumentFiles, build_version_string())?;
    desktop.open_initial_paths(documents)?;
    desktop.run_startup_update_check_if_enabled();
    let (mut view, mut accessibility, _viewport_runtime, wake) = open_native_viewport()?;
    let mut addins = NativeAddInBridge::start_from_env(wake)?;
    let automation = bind_automation_server(listen)?;
    let mut compiler = GuiFrameCompiler::with_resources(desktop.shell().resources())?;
    let mut resources = desktop.shell().resources().clone();
    let mut state = LoopState::new();
    let mut loop_result = Ok(());
    while should_continue(&desktop, options, state.summary) {
        if let Some(bridge) = addins.as_mut()
            && let Err(err) = bridge.poll(&mut desktop)
        {
            loop_result = Err(err);
            break;
        }
        if let Err(err) = step_desktop_iteration(
            &mut desktop,
            &mut view,
            &mut accessibility,
            automation.as_ref(),
            &mut compiler,
            &mut resources,
            options,
            &mut state,
        ) {
            loop_result = Err(err);
            break;
        }
    }
    let finish_result = addins
        .as_mut()
        .map_or(Ok(()), |bridge| bridge.finish(&mut desktop));
    view.close();
    loop_result?;
    finish_result?;
    Ok(state.summary)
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

fn bind_automation_server(listen: Option<&str>) -> Result<Option<AutomationTcpServer>, String> {
    let Some(addr) = listen else {
        return Ok(None);
    };
    let server = AutomationTcpServer::bind(addr)?;
    let mut stdout = std::io::stdout().lock();
    let _ = writeln!(stdout, "OBK_AUTOMATION_ADDR={}", server.local_addr());
    let _ = stdout.flush();
    Ok(Some(server))
}

#[allow(clippy::too_many_arguments)]
fn step_desktop_iteration(
    desktop: &mut DesktopRuntime<NativeDocumentFiles>,
    view: &mut Viewport,
    accessibility: &mut PlatformAccessibility,
    automation: Option<&AutomationTcpServer>,
    compiler: &mut GuiFrameCompiler,
    resources: &mut oblikovati_viewport::GuiTextureResources,
    options: HeadOptions,
    state: &mut LoopState,
) -> Result<(), String> {
    sync_live_viewport_camera(desktop, view);
    drain_automation_rpc(
        desktop,
        view,
        accessibility,
        automation,
        compiler,
        resources,
        state,
    )?;
    pump_window_events(desktop, view, accessibility)?;
    #[cfg(target_os = "macos")]
    drain_macos_lifecycle(desktop);
    if !desktop.exit_requested() {
        render_frame_step(desktop, view, accessibility, compiler, resources, state)?;
        sleep_if_interactive(options);
    }
    Ok(())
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

#[allow(clippy::too_many_arguments)]
fn drain_automation_rpc(
    desktop: &mut DesktopRuntime<NativeDocumentFiles>,
    view: &mut Viewport,
    accessibility: &mut PlatformAccessibility,
    automation: Option<&AutomationTcpServer>,
    compiler: &mut GuiFrameCompiler,
    resources: &mut oblikovati_viewport::GuiTextureResources,
    state: &mut LoopState,
) -> Result<(), String> {
    let Some(server) = automation else {
        return Ok(());
    };
    for pending in server.drain_pending() {
        let is_capture = matches!(
            pending.request.method.as_str(),
            oblikovati_api::wire::METHOD_VIEWPORT_CAPTURE
                | oblikovati_api::wire::METHOD_VIEWPORT_CAPTURE_WINDOW
        );
        if is_capture {
            // Render two settle frames so new documents/modals/textures are fully presented before PNG capture.
            let _ = render_frame_step(desktop, view, accessibility, compiler, resources, state);
            let _ = render_frame_step(desktop, view, accessibility, compiler, resources, state);
        }
        let mut capture = || view.capture();
        let reply = dispatch_wire_request(desktop, &pending.request, &mut capture);
        pending.respond(reply);
    }
    Ok(())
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
    Focus,
    Ignore,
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
        FrameRequest::Click(FrameControl::Answer(_)) => AccessibilityAction::Ignore,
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
            desktop.request_exit();
            Ok(())
        }
        AccessibilityAction::Focus => view.request_accessible_focus(),
        AccessibilityAction::Ignore => Ok(()),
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

fn render_frame_step(
    desktop: &mut DesktopRuntime<NativeDocumentFiles>,
    view: &mut Viewport,
    accessibility: &mut PlatformAccessibility,
    compiler: &mut GuiFrameCompiler,
    resources: &mut oblikovati_viewport::GuiTextureResources,
    state: &mut LoopState,
) -> Result<(), String> {
    let extent = view.drawable_extent()?;
    let scale = [view.backing_scale(), view.backing_scale()];
    let gui_output = desktop.step_frame(extent, scale, state.elapsed_dt())?;
    let next_res = desktop.shell().resources();
    if resources != next_res {
        *compiler = compiler.with_updated_resources(next_res)?;
        *resources = next_res.clone();
    }
    upload_viewport_state(view, desktop, &mut state.last_title)?;
    update_accessibility(accessibility, view, desktop, extent)?;
    state.summary.attempts = state.summary.attempts.saturating_add(1);
    if submit_and_present(view, compiler, &gui_output.draws)? {
        state.summary.completed = state.summary.completed.saturating_add(1);
    }
    Ok(())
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

#[cfg(target_os = "linux")]
fn open_native_viewport() -> Result<
    (
        Viewport,
        PlatformAccessibility,
        ViewportRuntime,
        ViewportWake,
    ),
    String,
> {
    let options = ViewportOptions {
        validation: cfg!(debug_assertions)
            && std::env::var_os("OBLIKOVATI_VULKAN_VALIDATION").as_deref()
                != Some(std::ffi::OsStr::new("0")),
        ..ViewportOptions::default()
    };
    let runtime = ViewportRuntime::new(options)?;
    let wake = ViewportWake::new()?;
    let view = runtime.open_window("Oblikovati", DEFAULT_WINDOW_EXTENT)?;
    let a11y_wake = wake.clone();
    let accessibility = crate::accessibility::unix::UnixFrameAccessibility::new(move || {
        let _ = a11y_wake.wake();
    });
    Ok((view, accessibility, runtime, wake))
}

#[cfg(target_os = "windows")]
fn open_native_viewport() -> Result<
    (
        Viewport,
        PlatformAccessibility,
        ViewportRuntime,
        ViewportWake,
    ),
    String,
> {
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
    Ok((view, adapter, runtime, wake))
}

#[cfg(target_os = "macos")]
fn open_native_viewport() -> Result<
    (
        Viewport,
        PlatformAccessibility,
        ViewportRuntime,
        ViewportWake,
    ),
    String,
> {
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
    Ok((view, adapter, runtime, wake))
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
