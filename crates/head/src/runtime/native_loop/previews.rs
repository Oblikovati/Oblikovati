// SPDX-License-Identifier: GPL-2.0-only
//! Give the presented picture of the front document to the tab previews and to its next save (#4308).
//!
//! A read of the window picture is slow, so only a frame that needs the picture reads it (#4032).

use super::{DesktopRuntime, NativeDocumentFiles};
use oblikovati_viewport::Viewport;
// Only the X11 and Wayland windows read the picture after an event.
#[cfg(target_os = "linux")]
use oblikovati_viewport::ViewportEvent;

/// Present the submitted frame. `false` says that the window changed its size.
///
/// Example: `present_with_front_picture(&mut view, &mut desktop)?` after the GUI submission.
#[cfg(target_os = "linux")]
pub(super) fn present_with_front_picture(
    view: &mut Viewport,
    desktop: &mut DesktopRuntime<NativeDocumentFiles>,
) -> Result<bool, String> {
    let shell = desktop.shell_mut();
    if shell.needs_immediate_preview_capture(view.completed_generations()) {
        return view.present_with_preview(|extent, generations, pixels| {
            shell.note_presented_window_preview(extent, generations, pixels);
        });
    }
    let completed = view.present_without_capture()?;
    if completed {
        shell.note_presented_without_preview(view.completed_generations());
    }
    Ok(completed)
}

/// These windows present from a copy of the frame, so the picture costs no second read.
#[cfg(not(target_os = "linux"))]
pub(super) fn present_with_front_picture(
    view: &mut Viewport,
    desktop: &mut DesktopRuntime<NativeDocumentFiles>,
) -> Result<bool, String> {
    let oblikovati_viewport::ViewportPresentation::Completed(capture) = view.present()? else {
        return Ok(false);
    };
    desktop.shell_mut().note_presented_window_capture(&capture);
    Ok(true)
}

/// Keep the last picture of the front document before an event or an API call replaces it.
///
/// Example: `previews::keep_front_picture(&mut view, &mut desktop, front)?` before the next frame.
#[cfg(target_os = "linux")]
pub(super) fn keep_front_picture(
    view: &mut Viewport,
    desktop: &mut DesktopRuntime<NativeDocumentFiles>,
    presented_document: Option<u64>,
) -> Result<(), String> {
    let completed = view.completed_generations();
    let leaves_front = desktop.active_document_number() != presented_document
        || desktop.frame.pending_events.iter().any(can_replace_front);
    let shell = desktop.shell_mut();
    if completed.is_none() || !leaves_front || !shell.needs_frame_pixels_at(completed) {
        return Ok(());
    }
    // A changed window size refuses the picture; the next frame then asks for a new one.
    let _ = view.capture_preview_pixels(|extent, generations, pixels| {
        shell.note_presented_window_preview(extent, generations, pixels);
    })?;
    Ok(())
}

/// Each frame gives its picture on these systems.
#[cfg(not(target_os = "linux"))]
pub(super) fn keep_front_picture(
    _: &mut Viewport,
    _: &mut DesktopRuntime<NativeDocumentFiles>,
    _: Option<u64>,
) -> Result<(), String> {
    Ok(())
}

/// A press can close, save, or leave the front document.
///
/// Example: `can_replace_front(&ViewportEvent::CloseRequested)` is true, a pointer move is not.
#[cfg(target_os = "linux")]
pub(in crate::runtime) fn can_replace_front(event: &ViewportEvent) -> bool {
    use oblikovati_viewport::ViewportInput::{Button, Key, PhysicalKey};
    matches!(
        event,
        ViewportEvent::CloseRequested
            | ViewportEvent::Input(
                Button { pressed: true, .. }
                    | Key { pressed: true, .. }
                    | PhysicalKey { pressed: true, .. }
            )
    )
}
