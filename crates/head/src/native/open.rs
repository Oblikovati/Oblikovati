// SPDX-License-Identifier: GPL-2.0-only
//! Construct the native window and its owner-thread services.
use super::*;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
use oblikovati_viewport::ViewportOptions;

impl NativeHeadWindow {
    /// Open a browser WebGPU head window around a worker-owned `ViewportRuntime` and `Viewport`.
    /// Example: `NativeHeadWindow::open_web(runtime, view, false)?`.
    #[cfg(target_arch = "wasm32")]
    pub fn open_web(
        runtime: ViewportRuntime,
        mut view: Viewport,
        validate_webgpu: bool,
    ) -> Result<Self, String> {
        let wake = ViewportWake::new()?;
        view.submit(&ViewportScene {
            // Go Dark's empty-document chrome clear `#1f1f24` (sRGB [31, 31, 36]) in linear RGB.
            background: [0.0137, 0.0137, 0.0176],
            triangles: Vec::new(),
        })?;
        let clipboard =
            clipboard::NativeClipboardChannel::open(oblikovati_viewport::WebClipboard::default());
        Ok(Self {
            capture_files: Box::new(crate::NativeWindowCaptureFiles),
            capture_requests: Vec::new(),
            exit_requested: false,
            runtime,
            validate_vulkan: validate_webgpu,
            view,
            orientation_transition: None,
            drawing_windows: Default::default(),
            view_projection: Default::default(),
            marked_view: None,
            wake,
            scene_status: None,
            current_scene: None,
            scene_depth_bounds: None,
            presentation_bounds: None,
            preview_background: None,
            sketch_scene: None,
            sketch_overlay: Default::default(),
            glyph_hover: None,
            glyph_target: None,
            glyph_candidates: None,
            tool_hover: None,
            presented_spatial_source: None,
            datum_declines: Vec::new(),
            navigation: Default::default(),
            sketch_view: None,
            document_title: None,
            status_pointer: None,
            status_projection: Default::default(),
            view_slot: 0,
            saved_views: Default::default(),
            wire_camera_stamp: None,
            command_notice: None,
            gui: None,
            accessibility_title: "Oblikovati".into(),
            injected_events: Default::default(),
            pending_declarative_events: Vec::new(),
            pending_update_snapshot: None,
            ribbon_settings_directory: None,
            gui_epoch: crate::clock::Instant::now(),
            input_batch_now: None,
            clipboard,
        })
    }

    /// Push a browser DOM event into the head window queue.
    #[cfg(target_arch = "wasm32")]
    pub fn push_web_event(&mut self, event: ViewportEvent) {
        self.view.push_event(event);
    }

    /// Resize the browser WebGPU canvas backing store, update its DPR, and enqueue a resize event.
    #[cfg(target_arch = "wasm32")]
    pub fn resize_web(&mut self, extent: [u32; 2], device_pixel_ratio: f64) -> Result<(), String> {
        self.view
            .resize_with_scale(extent, device_pixel_ratio)
            .map(|_| ())
    }

    /// Return the active window backing scale factor (browser device pixel ratio on web).
    #[cfg(target_arch = "wasm32")]
    pub fn backing_scale(&self) -> f32 {
        self.view.backing_scale()
    }

    /// Capture the current WebGPU framebuffer asynchronously for E2E verification.
    #[cfg(target_arch = "wasm32")]
    pub async fn capture_web_async(&self) -> Result<oblikovati_viewport::ViewportCapture, String> {
        self.view.capture_async().await
    }

    /// Name the active WebGPU device.
    #[cfg(target_arch = "wasm32")]
    pub fn device_name(&self) -> String {
        self.runtime.device_name()
    }

    /// Return accumulated WebGPU validation errors.
    #[cfg(target_arch = "wasm32")]
    pub fn validation_errors(&self) -> Result<Vec<String>, String> {
        self.runtime.validation_errors()
    }

    /// Return the window's wake handle for wiring `DesktopOwner`.
    #[cfg(target_arch = "wasm32")]
    pub fn wake_handle(&self) -> ViewportWake {
        self.wake.clone()
    }

    /// Open an owner-thread desktop target; example: `let window = NativeHeadWindow::open()?;`.
    #[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
    pub fn open() -> Result<Self, String> {
        Self::open_with_capture_files(Box::new(crate::NativeWindowCaptureFiles))
    }
    /// Inject PNG publication while retaining the same native renderer.
    /// Example: `NativeHeadWindow::open_with_capture_files(Box::new(files))?`.
    #[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
    pub fn open_with_capture_files(
        capture_files: Box<dyn crate::WindowCaptureFiles>,
    ) -> Result<Self, String> {
        Self::open_with_options([1440, 900], capture_files)
    }
    /// Open a window at the requested drawable size.
    /// Example: `NativeHeadWindow::open_with_extent([800, 600])?`.
    #[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
    pub fn open_with_extent(extent: [u32; 2]) -> Result<Self, String> {
        Self::open_with_options(extent, Box::new(crate::NativeWindowCaptureFiles))
    }
    #[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
    fn open_with_options(
        extent: [u32; 2],
        capture_files: Box<dyn crate::WindowCaptureFiles>,
    ) -> Result<Self, String> {
        #[cfg(any(test, feature = "test-support"))]
        let context_lease = crate::test_context::acquire();
        validate_window_extent(extent)?;
        let options = ViewportOptions {
            validation: native_validation(
                std::env::var_os("OBLIKOVATI_VULKAN_VALIDATION").as_deref(),
            ),
            ..ViewportOptions::default()
        };
        let runtime = ViewportRuntime::new(options)?;
        #[cfg(target_os = "linux")]
        if std::env::var_os("OBLIKOVATI_VSYNC").is_some_and(|value| value == "0") {
            runtime.set_vertical_sync(false);
        }
        let wake = ViewportWake::new()?;
        #[cfg(target_os = "linux")]
        let mut view = runtime.open_window("Oblikovati", extent)?;
        #[cfg(target_os = "windows")]
        let (mut view, accessibility) = {
            let mut adapter = None;
            let signal = wake.clone();
            let view = runtime.open_window_with_setup("Oblikovati", extent, |hwnd| {
                adapter = Some(
                    crate::accessibility::windows::WindowsFrameAccessibility::new(
                        hwnd,
                        move || {
                            let _ = signal.wake();
                        },
                    ),
                );
            })?;
            (view, adapter)
        };
        #[cfg(target_os = "macos")]
        let (mut view, accessibility) = {
            let mut adapter = None;
            let signal = wake.clone();
            let view = runtime.open_window_with_setup("Oblikovati", extent, |view_ptr| {
                adapter = crate::runtime::macos_accessibility::MacosFrameAccessibility::new(
                    view_ptr,
                    move || {
                        let _ = signal.wake();
                    },
                );
            })?;
            (view, adapter)
        };
        view.submit(&ViewportScene {
            // Go Dark's empty-document chrome clear `#1f1f24` (sRGB [31, 31, 36]) in linear RGB.
            background: [0.0137, 0.0137, 0.0176],
            triangles: Vec::new(),
        })?;
        #[cfg(target_os = "linux")]
        let clipboard = clipboard::NativeClipboardChannel::open(&view);
        #[cfg(any(target_os = "windows", target_os = "macos"))]
        let clipboard = clipboard::NativeClipboardChannel::open(view.native_clipboard()?);
        #[cfg(target_os = "linux")]
        let accessibility_bounds = view.window_screen_bounds()?;
        #[cfg(target_os = "linux")]
        let accessibility = {
            let signal = wake.clone();
            crate::accessibility::unix::UnixFrameAccessibility::new(move || {
                let _ = signal.wake();
            })
        };
        Ok(Self {
            capture_files,
            capture_requests: Vec::new(),
            exit_requested: false,
            runtime,
            validate_vulkan: options.validation,
            view,
            orientation_transition: None,
            drawing_windows: Default::default(),
            view_projection: Default::default(),
            marked_view: None,
            wake,
            scene_status: None,
            current_scene: None,
            scene_depth_bounds: None,
            presentation_bounds: None,
            #[cfg(any(test, feature = "test-support"))]
            presentation_bounds_refreshes: 0,
            preview_background: None,
            sketch_scene: None,
            sketch_overlay: Default::default(),
            glyph_hover: None,
            glyph_target: None,
            glyph_candidates: None,
            tool_hover: None,
            presented_spatial_source: None,
            datum_declines: Vec::new(),
            navigation: Default::default(),
            sketch_view: None,
            document_title: None,
            status_pointer: None,
            status_projection: Default::default(),
            view_slot: 0,
            saved_views: Default::default(),
            wire_camera_stamp: None,
            command_notice: None,
            gui: None,
            accessibility,
            #[cfg(target_os = "linux")]
            accessibility_bounds,
            accessibility_title: "Oblikovati".into(),
            injected_events: Default::default(),
            pending_declarative_events: Vec::new(),
            pending_update_snapshot: None,
            ribbon_settings_directory: None,
            gui_epoch: crate::clock::Instant::now(),
            input_batch_now: None,
            clipboard,
            #[cfg(any(test, feature = "test-support"))]
            _context_lease: context_lease,
        })
    }
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
fn native_validation(setting: Option<&std::ffi::OsStr>) -> bool {
    match setting.and_then(std::ffi::OsStr::to_str) {
        Some("1") => true,
        Some("0") => false,
        _ => cfg!(all(target_os = "linux", debug_assertions)),
    }
}

#[cfg(test)]
mod tests {
    use super::native_validation;
    use std::ffi::OsStr;

    #[test]
    fn native_validation_can_be_overridden_in_both_build_profiles() {
        assert!(native_validation(Some(OsStr::new("1"))));
        assert!(!native_validation(Some(OsStr::new("0"))));
        assert_eq!(
            native_validation(None),
            cfg!(all(target_os = "linux", debug_assertions))
        );
    }
}
