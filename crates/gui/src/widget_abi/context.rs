// SPDX-License-Identifier: GPL-2.0-only
//! The change between two GUI contexts of one thread. The safe binding has no way to do it (#4421).

use imgui::sys;

/// Takes the context of the main window away, and gives it back at the end of the scope.
/// Example: `let _restore = RestorePrimaryContext::park();` before a frame of a drawing window.
pub(crate) struct RestorePrimaryContext {
    primary: *mut sys::ImGuiContext,
    _lease: crate::test_context_lease::TestContextLease,
}

impl RestorePrimaryContext {
    pub(crate) fn park() -> Self {
        let _lease = crate::test_context_lease::acquire();
        // SAFETY: `_lease` serializes process-global `GImGui` access across threads, and the main
        // frame has ended on this thread before parking.
        let primary = unsafe { sys::igGetCurrentContext() };
        unsafe { sys::igSetCurrentContext(std::ptr::null_mut()) };
        Self { primary, _lease }
    }
}

impl Drop for RestorePrimaryContext {
    fn drop(&mut self) {
        // SAFETY: `_lease` is still held during `Drop::drop` (fields drop after `drop`), and the
        // main window keeps its context alive longer than any drawing frame.
        unsafe { sys::igSetCurrentContext(self.primary) };
    }
}
