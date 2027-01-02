// SPDX-License-Identifier: GPL-2.0-only
//! macOS Cocoa/AppKit owner-thread window backed by Martensite `CocoaWindow` and `VK_EXT_metal_surface`.
use crate::{
    ViewportEvent, ViewportReady, ViewportWake, macos_input::physical_to_logical_size,
    types::valid_extent,
};
use martensite_tkernel::{standard::Handle, tcollection::AsciiString};
use martensite_tkservice::{aspect::AspectWindow, cocoa::CocoaWindow};
use objc2::{MainThreadMarker, Message, rc::Retained, runtime::ProtocolObject};
use objc2_app_kit::{NSApplication, NSEvent, NSEventMask, NSView, NSWindow};
use objc2_foundation::{NSDate, NSDefaultRunLoopMode, NSSize};
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    rc::Rc,
    time::Duration,
};

mod app;
mod clipboard;
mod delegate;
mod event_dispatch;

pub use app::{
    drain_macos_menu_commands, drain_macos_open_documents, take_macos_terminate_requested,
};
pub use clipboard::MacosClipboard;

/// The address of the `NSView` that a setup gets before the window is visible.
pub type WindowHandle = usize;

#[derive(Default)]
pub(super) struct WindowEvents {
    queue: RefCell<VecDeque<ViewportEvent>>,
    mapped: Cell<bool>,
    scroll: RefCell<crate::macos_input::ScrollAccumulator>,
    press_clock: crate::press_clock::PressClock,
}

impl WindowEvents {
    pub(super) fn push(&self, event: ViewportEvent) {
        self.queue.borrow_mut().push_back(event);
    }

    pub(super) fn observe_mapping(&self, mapped: bool) {
        if self.mapped.replace(mapped) != mapped {
            self.push(ViewportEvent::Mapped(mapped));
        }
    }
}

pub(crate) struct NativeWindow {
    events: Rc<WindowEvents>,
    cocoa: Handle<CocoaWindow>,
    _delegate: Retained<delegate::OblikovatiWindowDelegate>,
    mtm: MainThreadMarker,
}

impl NativeWindow {
    /// Create a hidden window, give its view to `setup`, and then show it. Each window has the
    /// frame of the system on macOS.
    pub fn create_with_setup(
        title: &str,
        extent: [u32; 2],
        _system_frame: bool,
        setup: impl FnOnce(WindowHandle),
    ) -> Result<Self, String> {
        let [width, height] = valid_extent(extent)?;
        if title.contains('\0') {
            return Err("viewport title: expected no embedded NUL characters".into());
        }
        let mtm = MainThreadMarker::new()
            .ok_or("macOS viewport: expected AppKit window creation on the main thread")?;
        let _app = app::ensure_application(mtm);
        let cocoa = Handle::new(
            CocoaWindow::new(title, 120, 120, width, height)
                .map_err(|err| format!("create Cocoa viewport window: {err}"))?,
        );
        Self::finish_setup(mtm, cocoa, setup)
    }

    fn finish_setup(
        mtm: MainThreadMarker,
        cocoa: Handle<CocoaWindow>,
        setup: impl FnOnce(WindowHandle),
    ) -> Result<Self, String> {
        let events = Rc::new(WindowEvents::default());
        let win_delegate = configure_ns_window(mtm, &cocoa, events.clone())?;
        setup(cocoa.h_view());
        let native = Self {
            events,
            cocoa,
            _delegate: win_delegate,
            mtm,
        };
        native.mapped(true)?;
        native.refresh_extent();
        Ok(native)
    }

    /// Return the underlying Martensite window handle for this Cocoa viewport.
    pub fn window(&self) -> Handle<dyn AspectWindow> {
        self.cocoa.clone().cast()
    }

    /// Synchronize the Metal layer scale and recompute the window extent.
    pub fn refresh_extent(&self) {
        delegate::sync_metal_layer_scale(self.cocoa.h_view());
        let _ = self.cocoa.do_resize();
    }

    /// The display with the most of the window, for the settings of each display.
    pub fn display_name(&self) -> Option<String> {
        let screen = ns_window_for(&self.cocoa).ok()?.screen()?;
        Some(screen.localizedName().to_string())
    }

    /// Return the window backing scale factor, defaulting to `1.0` when unavailable.
    pub fn backing_scale(&self) -> f32 {
        ns_window_for(&self.cocoa)
            .map(|win| win.backingScaleFactor() as f32)
            .ok()
            .filter(|&s| s.is_finite() && s > 0.0)
            .unwrap_or(1.0)
    }

    /// Resize the Cocoa content view to match the requested physical pixel extent.
    pub fn resize(&self, extent: [u32; 2]) -> Result<(), String> {
        let scale = f64::from(self.backing_scale());
        let [width_pt, height_pt] = physical_to_logical_size(extent, scale)?;
        let ns_window = ns_window_for(&self.cocoa)?;
        ns_window.setContentSize(NSSize::new(width_pt, height_pt));
        self.refresh_extent();
        Ok(())
    }

    /// Return whether the Cocoa window is visible and not miniaturized.
    pub fn is_mapped(&self) -> bool {
        self.cocoa.is_mapped()
            && ns_window_for(&self.cocoa)
                .map(|win| !win.isMiniaturized())
                .unwrap_or(true)
    }

    /// Show or hide the Cocoa window and record the resulting mapping state.
    pub fn mapped(&self, mapped: bool) -> Result<(), String> {
        if mapped {
            let ns_window = ns_window_for(&self.cocoa)?;
            ns_window.makeKeyAndOrderFront(None);
        } else {
            self.cocoa.unmap();
        }
        self.events.observe_mapping(self.is_mapped());
        Ok(())
    }

    /// Perform a minimize, maximize-toggle, or drag-move window action.
    pub fn window_action(&self, action: crate::ViewportWindowAction) -> Result<(), String> {
        let ns_window = ns_window_for(&self.cocoa)?;
        match action {
            crate::ViewportWindowAction::Minimize => ns_window.miniaturize(None),
            crate::ViewportWindowAction::ToggleMaximize => ns_window.zoom(None),
            crate::ViewportWindowAction::Move => {
                if let Some(event) = NSApplication::sharedApplication(self.mtm).currentEvent() {
                    ns_window.performWindowDragWithEvent(&event);
                }
            }
        }
        Ok(())
    }

    /// Activate the application and bring the window to the front for accessibility focus.
    pub fn request_accessible_focus(&self) -> Result<(), String> {
        let ns_window = ns_window_for(&self.cocoa)?;
        #[allow(deprecated)]
        NSApplication::sharedApplication(self.mtm).activateIgnoringOtherApps(true);
        ns_window.makeKeyAndOrderFront(None);
        Ok(())
    }

    /// Return whether the Cocoa window is currently zoomed (maximized).
    pub fn window_maximized(&self) -> Result<bool, String> {
        Ok(ns_window_for(&self.cocoa)?.isZoomed())
    }

    /// Set the Cocoa window title, rejecting embedded NUL characters.
    pub fn set_title(&self, title: &str) -> Result<(), String> {
        if title.contains('\0') {
            return Err("viewport title: expected no embedded NUL characters".into());
        }
        self.cocoa.set_title(&AsciiString::from(title));
        Ok(())
    }

    /// Read the current Cocoa window title.
    pub fn title(&self) -> Result<String, String> {
        Ok(ns_window_for(&self.cocoa)?.title().to_string())
    }

    /// Return any active platform text-input initialization diagnostic.
    pub fn text_input_issue(&self) -> Option<String> {
        None
    }

    pub(crate) fn clipboard(&self) -> MacosClipboard {
        MacosClipboard
    }

    /// Pump AppKit events and drain up to `limit` queued viewport events.
    pub fn poll(&self, limit: usize) -> Result<Vec<ViewportEvent>, String> {
        let app = NSApplication::sharedApplication(self.mtm);
        self.pump_appkit_events(&app, limit)?;
        if app::take_macos_terminate_requested() {
            self.events.push(ViewportEvent::CloseRequested);
        }
        let mut queue = self.events.queue.borrow_mut();
        let count = queue.len().min(limit);
        Ok(queue.drain(..count).collect())
    }

    fn pump_appkit_events(&self, app: &NSApplication, limit: usize) -> Result<(), String> {
        let (ns_window, ns_view) = (ns_window_for(&self.cocoa)?, ns_view_for(&self.cocoa)?);
        // SAFETY: NSDefaultRunLoopMode is an immutable AppKit constant string.
        let mode = unsafe { NSDefaultRunLoopMode };
        for _ in 0..limit {
            let until = NSDate::distantPast();
            let Some(event) = app.nextEventMatchingMask_untilDate_inMode_dequeue(
                NSEventMask::Any,
                Some(&until),
                mode,
                true,
            ) else {
                break;
            };
            self.dispatch_or_forward(app, &ns_window, &ns_view, &event);
        }
        app.updateWindows();
        Ok(())
    }

    fn dispatch_or_forward(
        &self,
        app: &NSApplication,
        ns_window: &NSWindow,
        ns_view: &NSView,
        event: &NSEvent,
    ) {
        let consumed = event.windowNumber() == ns_window.windowNumber()
            && event_dispatch::dispatch_event(&self.events, ns_window, ns_view, event);
        if !consumed {
            app.sendEvent(event);
        }
    }

    /// Wait until pending native events or the wake signal become ready.
    pub fn wait_events(
        &self,
        wake: &ViewportWake,
        timeout: Option<Duration>,
    ) -> Result<ViewportReady, String> {
        if self.has_pending_input() {
            let mut ready = wake.wait(Some(Duration::ZERO))?;
            ready.native_events = true;
            return Ok(ready);
        }
        wake.wait(timeout)
    }

    pub(crate) fn has_pending_input(&self) -> bool {
        !self.events.queue.borrow().is_empty()
    }
}

impl Drop for NativeWindow {
    fn drop(&mut self) {
        if let Ok(ns_window) = ns_window_for(&self.cocoa) {
            ns_window.setDelegate(None);
        }
    }
}

fn configure_ns_window(
    mtm: MainThreadMarker,
    cocoa: &Handle<CocoaWindow>,
    events: Rc<WindowEvents>,
) -> Result<Retained<delegate::OblikovatiWindowDelegate>, String> {
    let win_delegate = delegate::OblikovatiWindowDelegate::new(mtm, events, cocoa.clone());
    let ns_window = ns_window_for(cocoa)?;
    ns_window.setDelegate(Some(ProtocolObject::from_ref(&*win_delegate)));
    ns_window.setAcceptsMouseMovedEvents(true);
    let [width, height] = crate::LEAST_WINDOW_SIZE.map(f64::from);
    ns_window.setContentMinSize(NSSize::new(width, height));
    Ok(win_delegate)
}

fn ns_view_for(cocoa: &Handle<CocoaWindow>) -> Result<Retained<NSView>, String> {
    let addr = cocoa.h_view();
    if addr == 0 {
        return Err("macOS viewport: expected a live NSView".into());
    }
    // SAFETY: `cocoa` retains the NSView for its lifetime and we run on the main thread.
    let view = unsafe { (addr as *const NSView).as_ref() }
        .ok_or_else(|| "macOS viewport: null NSView reference".to_owned())?;
    Ok(view.retain())
}

fn ns_window_for(cocoa: &Handle<CocoaWindow>) -> Result<Retained<NSWindow>, String> {
    let view = ns_view_for(cocoa)?;
    view.window()
        .ok_or_else(|| "macOS viewport: expected NSView attached to an NSWindow".to_owned())
}
