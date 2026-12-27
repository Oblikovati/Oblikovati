// SPDX-License-Identifier: GPL-2.0-only
//! macOS NSAccessibility bridge via `accesskit_macos::SubclassingAdapter`.
#![allow(unsafe_code)]

use crate::accessibility::{
    actions::{FrameActions, FrameRequest},
    frame::FrameSemantics,
};
use accesskit::{ActivationHandler, TreeUpdate};
use std::{
    ffi::c_void,
    sync::{
        Arc, Mutex,
        mpsc::{self, Receiver},
    },
};

struct Activation(Arc<Mutex<Option<FrameSemantics>>>);

impl ActivationHandler for Activation {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        self.0.lock().ok()?.as_ref().map(FrameSemantics::tree)
    }
}

/// Live `accesskit_macos` adapter attached to a macOS `NSView` before first display.
pub(crate) struct MacosFrameAccessibility {
    adapter: accesskit_macos::SubclassingAdapter,
    snapshot: Arc<Mutex<Option<FrameSemantics>>>,
    requests: Receiver<FrameRequest>,
}

impl MacosFrameAccessibility {
    /// Attach an `accesskit_macos::SubclassingAdapter` to the retained `NSView*` at `view_ptr`.
    pub fn new(view_ptr: usize, wake: impl Fn() + Send + 'static) -> Option<Self> {
        if view_ptr == 0 {
            return None;
        }
        let snapshot = Arc::new(Mutex::new(None));
        let (sender, requests) = mpsc::channel();
        let actions = FrameActions { sender, wake };
        // SAFETY: `view_ptr` is a live retained `NSView*` passed by `NativeWindow::create_with_setup`
        // on the main thread before the window is shown or KVO-observed.
        let adapter = unsafe {
            accesskit_macos::SubclassingAdapter::new(
                view_ptr as *mut c_void,
                Activation(snapshot.clone()),
                actions,
            )
        };
        Some(Self {
            adapter,
            snapshot,
            requests,
        })
    }

    /// Push updated frame accessibility semantics into the active macOS VoiceOver tree.
    pub fn update(&mut self, semantics: FrameSemantics) {
        if let Ok(mut snapshot) = self.snapshot.lock() {
            if snapshot.as_ref() == Some(&semantics) {
                return;
            }
            *snapshot = Some(semantics.clone());
        }
        if let Some(events) = self.adapter.update_if_active(|| semantics.tree()) {
            events.raise();
        }
    }

    /// Update NSAccessibility focus state when the macOS window gains or loses key focus.
    pub fn set_focus(&mut self, focused: bool) {
        if let Some(events) = self.adapter.update_view_focus_state(focused) {
            events.raise();
        }
    }

    /// Drain one pending assistive-technology action request without blocking.
    pub fn next_request(&self) -> Option<FrameRequest> {
        self.requests.try_recv().ok()
    }
}
