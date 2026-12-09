// SPDX-License-Identifier: GPL-2.0-only
//! `NSWindowDelegate` bridging AppKit close, resize, backing-scale, focus, and minimize events.
use super::WindowEvents;
use crate::ViewportEvent;
use martensite_tkernel::standard::Handle;
use martensite_tkservice::{aspect::AspectWindow, cocoa::CocoaWindow};
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, rc::Retained,
    runtime::AnyObject,
};
use objc2_app_kit::{NSView, NSWindow, NSWindowDelegate};
use objc2_foundation::{NSNotification, NSObject, NSObjectProtocol};
use objc2_quartz_core::CAMetalLayer;
use std::rc::Rc;

pub(super) struct DelegateIvars {
    events: Rc<WindowEvents>,
    cocoa: Handle<CocoaWindow>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = DelegateIvars]
    pub(super) struct OblikovatiWindowDelegate;

    unsafe impl NSObjectProtocol for OblikovatiWindowDelegate {}

    unsafe impl NSWindowDelegate for OblikovatiWindowDelegate {
        #[unsafe(method(windowShouldClose:))]
        fn window_should_close(&self, _sender: &NSWindow) -> bool {
            self.ivars().events.push(ViewportEvent::CloseRequested);
            false
        }

        #[unsafe(method(windowDidResize:))]
        fn window_did_resize(&self, _notification: &NSNotification) {
            self.emit_resize();
        }

        #[unsafe(method(windowDidChangeBackingProperties:))]
        fn window_did_change_backing_properties(&self, _notification: &NSNotification) {
            self.emit_resize();
        }

        #[unsafe(method(windowDidBecomeKey:))]
        fn window_did_become_key(&self, _notification: &NSNotification) {
            self.ivars().events.push(ViewportEvent::Focus(true));
        }

        #[unsafe(method(windowDidResignKey:))]
        fn window_did_resign_key(&self, _notification: &NSNotification) {
            self.ivars().events.scroll.borrow_mut().reset();
            self.ivars().events.push(ViewportEvent::Focus(false));
        }

        #[unsafe(method(windowDidMiniaturize:))]
        fn window_did_miniaturize(&self, _notification: &NSNotification) {
            self.ivars().events.observe_mapping(false);
        }

        #[unsafe(method(windowDidDeminiaturize:))]
        fn window_did_deminiaturize(&self, _notification: &NSNotification) {
            self.ivars().events.observe_mapping(true);
            self.emit_resize();
        }
    }
);

impl OblikovatiWindowDelegate {
    pub(super) fn new(
        mtm: MainThreadMarker,
        events: Rc<WindowEvents>,
        cocoa: Handle<CocoaWindow>,
    ) -> Retained<Self> {
        let this = mtm
            .alloc::<Self>()
            .set_ivars(DelegateIvars { events, cocoa });
        // SAFETY: `NSObject::init` is the designated initializer for our NSObject subclass.
        unsafe { msg_send![super(this), init] }
    }

    fn emit_resize(&self) {
        let cocoa = &self.ivars().cocoa;
        sync_metal_layer_scale(cocoa.h_view());
        let _ = cocoa.do_resize();
        let (width, height) = cocoa.size();
        if width > 0 && height > 0 {
            self.ivars()
                .events
                .push(ViewportEvent::Resized([width as u32, height as u32]));
        }
    }
}

/// Synchronize the hosted `CAMetalLayer`'s `contentsScale` with the owning `NSWindow`'s Retina scale.
pub(super) fn sync_metal_layer_scale(view_addr: usize) {
    if view_addr == 0 {
        return;
    }
    // SAFETY: `view_addr` is retained by `CocoaWindow` for its full lifetime and called on main thread.
    let Some(view) = (unsafe { (view_addr as *const NSView).as_ref() }) else {
        return;
    };
    let (Some(window), Some(layer)) = (view.window(), view.layer()) else {
        return;
    };
    let any: &AnyObject = &layer;
    if let Some(metal) = any.downcast_ref::<CAMetalLayer>() {
        metal.setContentsScale(window.backingScaleFactor());
    }
}
