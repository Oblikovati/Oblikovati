// SPDX-License-Identifier: GPL-2.0-only
//! Classify the pointer and cancel events admitted by sketch Move.
use oblikovati_viewport::ViewportEvent;

/// Recognize a pressed cancel key; example: `is_cancel(event)` before handling a Move pick.
pub(super) fn is_cancel(event: ViewportEvent) -> bool {
    crate::owner::owner_shared::is_cancel_key(event)
}
/// Admit sketch Move pointer input; example: `move_pointer(event)` returns a position and click flag.
pub(super) fn move_pointer(event: ViewportEvent) -> Option<([i32; 2], bool)> {
    crate::owner::owner_shared::sketch_pointer_event(event)
}
