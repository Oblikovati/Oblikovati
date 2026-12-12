// SPDX-License-Identifier: GPL-2.0-only
//! Windows UI Automation adapter for the application bar.
use super::{
    actions::{FrameActions, FrameRequest},
    frame::FrameSemantics,
};
use accesskit::{ActivationHandler, TreeUpdate};
use std::sync::{
    Arc, Mutex,
    mpsc::{self, Receiver},
};

struct Activation(Arc<Mutex<Option<FrameSemantics>>>);
impl ActivationHandler for Activation {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        self.0.lock().ok()?.as_ref().map(FrameSemantics::tree)
    }
}

pub(crate) struct WindowsFrameAccessibility {
    adapter: accesskit_windows::SubclassingAdapter,
    snapshot: Arc<Mutex<Option<FrameSemantics>>>,
    #[allow(dead_code)]
    requests: Receiver<FrameRequest>,
}
impl WindowsFrameAccessibility {
    /// Attach an AccessKit UI Automation subclassing adapter to native Win32 handle `hwnd`.
    pub(crate) fn new(hwnd: isize, wake: impl Fn() + Send + 'static) -> Self {
        let snapshot = Arc::new(Mutex::new(None));
        let (sender, requests) = mpsc::channel();
        let adapter = accesskit_windows::SubclassingAdapter::new(
            accesskit_windows::HWND(hwnd as _),
            Activation(snapshot.clone()),
            FrameActions { sender, wake },
        );
        Self {
            adapter,
            snapshot,
            requests,
        }
    }

    /// Publish updated frame accessibility semantics to UI Automation when the tree changed.
    pub(crate) fn update(&mut self, semantics: FrameSemantics) {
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

    /// Pop the next queued accessibility action request emitted by UI Automation, if any.
    #[allow(dead_code)]
    pub(crate) fn next_request(&self) -> Option<FrameRequest> {
        self.requests.try_recv().ok()
    }
}
