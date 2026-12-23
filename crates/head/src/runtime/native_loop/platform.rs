// SPDX-License-Identifier: GPL-2.0-only
//! The native window and the accessibility adapter of each operating system.

use crate::runtime::DesktopRuntime;
use oblikovati_viewport::{Viewport, ViewportOptions, ViewportRuntime, ViewportWake};
use oblikovati_workspace::NativeDocumentFiles;

const DEFAULT_WINDOW_EXTENT: [u32; 2] = [1440, 900];

#[cfg(target_os = "linux")]
pub(super) type PlatformAccessibility = crate::accessibility::unix::UnixFrameAccessibility;

#[cfg(target_os = "windows")]
pub(super) type PlatformAccessibility =
    Option<crate::accessibility::windows::WindowsFrameAccessibility>;

#[cfg(target_os = "macos")]
pub(super) type PlatformAccessibility =
    Option<crate::runtime::macos_accessibility::MacosFrameAccessibility>;

pub(super) type NativeViewportParts = (
    Viewport,
    PlatformAccessibility,
    ViewportWake,
    ViewportRuntime,
);

#[cfg(target_os = "linux")]
pub(super) fn open_native_viewport() -> Result<NativeViewportParts, String> {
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
pub(super) fn open_native_viewport() -> Result<NativeViewportParts, String> {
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
pub(super) fn open_native_viewport() -> Result<NativeViewportParts, String> {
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
        adapter = crate::runtime::macos_accessibility::MacosFrameAccessibility::new(
            view_ptr,
            move || {
                let _ = signal.wake();
            },
        );
    })?;
    Ok((view, adapter, wake, runtime))
}

#[cfg(target_os = "linux")]
pub(super) fn update_accessibility(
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
pub(super) fn next_accessibility_request(
    accessibility: &PlatformAccessibility,
) -> Option<crate::accessibility::actions::FrameRequest> {
    accessibility.next_request()
}

#[cfg(any(target_os = "windows", target_os = "macos"))]
pub(super) fn next_accessibility_request(
    accessibility: &PlatformAccessibility,
) -> Option<crate::accessibility::actions::FrameRequest> {
    accessibility
        .as_ref()
        .and_then(|adapter| adapter.next_request())
}

#[cfg(any(target_os = "windows", target_os = "macos"))]
pub(super) fn update_accessibility(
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
