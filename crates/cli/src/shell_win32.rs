// SPDX-License-Identifier: GPL-2.0-only
//! Audited Win32 Explorer association refresh via `SHChangeNotify(SHCNE_ASSOCCHANGED, ...)` (`#4319`).
#![cfg(windows)]
#![allow(unsafe_code)]

use windows::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify};

/// Notify Windows Explorer that file associations / thumbnail shell handlers changed.
pub(crate) fn notify_explorer_assoc_changed() {
    unsafe {
        SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None);
    }
}
