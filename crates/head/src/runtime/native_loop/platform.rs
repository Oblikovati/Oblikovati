// SPDX-License-Identifier: GPL-2.0-only
//! The native window and the accessibility adapter of each operating system.

use crate::accessibility::frame::FrameSemantics;
use oblikovati_viewport::{
    Viewport, ViewportEvent, ViewportOptions, ViewportRuntime, ViewportWake,
};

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

#[cfg(any(target_os = "windows", target_os = "macos"))]
pub(super) fn open_native_viewport() -> Result<NativeViewportParts, String> {
    let options = ViewportOptions {
        validation: std::env::var_os("OBLIKOVATI_VULKAN_VALIDATION").as_deref()
            == Some(std::ffi::OsStr::new("1")),
        ..ViewportOptions::default()
    };
    let runtime = ViewportRuntime::new(options)?;
    let wake = ViewportWake::new()?;
    let mut adapter = None;
    let view = runtime.open_window_with_setup("Oblikovati", DEFAULT_WINDOW_EXTENT, |handle| {
        let signal = wake.clone();
        adapter = attach_adapter(handle, move || {
            let _ = signal.wake();
        });
    })?;
    Ok((view, adapter, wake, runtime))
}

#[cfg(target_os = "windows")]
fn attach_adapter(hwnd: isize, wake: impl Fn() + Send + 'static) -> PlatformAccessibility {
    let adapter = crate::accessibility::windows::WindowsFrameAccessibility::new(hwnd, wake);
    Some(adapter)
}

#[cfg(target_os = "macos")]
fn attach_adapter(view: usize, wake: impl Fn() + Send + 'static) -> PlatformAccessibility {
    crate::runtime::macos_accessibility::MacosFrameAccessibility::new(view, wake)
}

/// Open the window of a detached drawing with an adapter of its own. The controls of a drawing
/// have no action for a screen reader, thus nothing must wake.
#[cfg(target_os = "linux")]
pub(super) fn open_drawing_viewport(
    renderer: &ViewportRuntime,
    title: &str,
    extent: [u32; 2],
) -> Result<(Viewport, PlatformAccessibility), String> {
    let view = renderer.open_document_window(title, extent)?;
    let adapter = crate::accessibility::unix::UnixFrameAccessibility::new(|| {});
    Ok((view, adapter))
}

/// Open the window of a detached drawing with an adapter of its own. The adapter must see the
/// window before the user does. The controls of a drawing have no action for a screen reader,
/// thus nothing must wake.
#[cfg(any(target_os = "windows", target_os = "macos"))]
pub(super) fn open_drawing_viewport(
    renderer: &ViewportRuntime,
    title: &str,
    extent: [u32; 2],
) -> Result<(Viewport, PlatformAccessibility), String> {
    let mut adapter = None;
    let view = renderer.open_document_window_with_setup(title, extent, |handle| {
        adapter = attach_adapter(handle, || {});
    })?;
    Ok((view, adapter))
}

/// The adapters of Linux and Windows learn the focus of their window without help.
#[cfg(not(target_os = "macos"))]
pub(super) fn follow_window_focus(_: &mut PlatformAccessibility, _: &ViewportEvent) {}

#[cfg(target_os = "macos")]
pub(super) fn follow_window_focus(adapter: &mut PlatformAccessibility, event: &ViewportEvent) {
    if let (ViewportEvent::Focus(focused), Some(adapter)) = (event, adapter) {
        adapter.set_focus(*focused);
    }
}

#[cfg(target_os = "linux")]
pub(super) fn update_accessibility(
    accessibility: &mut PlatformAccessibility,
    view: &Viewport,
    semantics: FrameSemantics,
    focused: bool,
) -> Result<(), String> {
    let bounds = screen_rect(view.window_screen_bounds()?);
    accessibility.update(semantics, bounds, focused);
    Ok(())
}

/// The view gives the four edges, not a place and a size.
#[cfg(target_os = "linux")]
fn screen_rect(edges: [i32; 4]) -> accesskit::Rect {
    let [left, top, right, bottom] = edges.map(f64::from);
    accesskit::Rect::new(left, top, right, bottom)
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
    semantics: FrameSemantics,
    _focused: bool,
) -> Result<(), String> {
    if let Some(adapter) = accessibility.as_mut() {
        adapter.update(semantics);
    }
    Ok(())
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    #[test]
    fn a_window_away_from_the_corner_keeps_its_size() {
        let bounds = super::screen_rect([100, 50, 900, 650]);
        assert_eq!([bounds.width(), bounds.height()], [800., 600.]);
    }
}
