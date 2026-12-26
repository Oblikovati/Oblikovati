// SPDX-License-Identifier: GPL-2.0-only
//! The change between two GUI contexts of one thread. The safe binding has no way to do it (#4421).

use imgui::sys;

/// Takes the context of the main window away, and gives it back at the end of the scope.
/// Example: `let _restore = RestorePrimaryContext::park();` before a frame of a drawing window.
pub(crate) struct RestorePrimaryContext {
    primary: *mut sys::ImGuiContext,
    #[cfg(test)]
    _lease: crate::test_context::TestContextLease,
}

impl RestorePrimaryContext {
    pub(crate) fn park() -> Self {
        #[cfg(test)]
        let _lease = crate::test_context::acquire();
        // SAFETY: all contexts belong to the one GUI thread, and the main frame has ended.
        let primary = unsafe { sys::igGetCurrentContext() };
        unsafe { sys::igSetCurrentContext(std::ptr::null_mut()) };
        Self {
            primary,
            #[cfg(test)]
            _lease,
        }
    }
}

impl Drop for RestorePrimaryContext {
    fn drop(&mut self) {
        // SAFETY: the main window keeps its context alive longer than any drawing frame.
        unsafe { sys::igSetCurrentContext(self.primary) };
    }
}
