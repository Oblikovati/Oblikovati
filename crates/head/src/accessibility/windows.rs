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
    /// Perform `new`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = new(/* ... */);
    /// ```
    pub fn new(hwnd: isize, wake: impl Fn() + Send + 'static) -> Self {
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
    /// Perform `update`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.update(/* ... */);
    /// ```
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
    /// Perform `next request`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.next_request(/* ... */);
    /// ```
    #[allow(dead_code)]
    pub fn next_request(&self) -> Option<FrameRequest> {
        self.requests.try_recv().ok()
    }
}
