// SPDX-License-Identifier: GPL-2.0-only
//! Explicit input-channel provenance enforcement and native OS input driver (X11 XTest on Linux,
//! AT-SPI / AccessKit probes, and public wire API recording).
//!
//! Acceptance mode (`OBK_BDD_ACCEPTANCE=1`) fails any scenario that records [`InputChannelProvenance::Synthetic`].

use serde::{Deserialize, Serialize};
use std::process::Command;

/// Provenance channel that delivered an input action into the running `oblikovati` process.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum InputChannelProvenance {
    /// Real Linux X11 XTest synthetic OS hardware event routed through X11/Xorg/Xvfb.
    NativeOsX11XTest,
    /// Real Wayland compositor protocol input (wlr-virtual-pointer / virtual-keyboard).
    NativeOsWayland,
    /// Real Win32 `SendInput` OS input event.
    NativeOsWin32,
    /// Public `oblikovati-api` wire RPC over process boundary (`--wire-stdio` or `--automation-listen`).
    PublicWireApi,
    /// In-process or synthetic shortcut bypass — rejected in acceptance mode.
    Synthetic,
}

impl InputChannelProvenance {
    pub const fn is_synthetic(self) -> bool {
        matches!(self, Self::Synthetic)
    }

    pub const fn is_native_os(self) -> bool {
        matches!(
            self,
            Self::NativeOsX11XTest | Self::NativeOsWayland | Self::NativeOsWin32
        )
    }
}

/// Recorded input action and its channel provenance for post-scenario verification.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordedInput {
    pub action: String,
    pub provenance: InputChannelProvenance,
}

/// Per-scenario input provenance ledger enforcing acceptance-mode non-synthetic rules.
#[derive(Clone, Debug, Default)]
pub struct InputProvenanceLedger {
    acceptance_mode: bool,
    entries: Vec<RecordedInput>,
}

impl InputProvenanceLedger {
    /// Construct a ledger, automatically honoring `OBK_BDD_ACCEPTANCE=1`.
    pub fn from_env() -> Self {
        let acceptance = std::env::var("OBK_BDD_ACCEPTANCE")
            .ok()
            .is_some_and(|v| matches!(v.as_str(), "1" | "true" | "TRUE" | "yes"));
        Self::new(acceptance)
    }

    pub fn new(acceptance_mode: bool) -> Self {
        Self {
            acceptance_mode,
            entries: Vec::new(),
        }
    }

    pub fn acceptance_mode(&self) -> bool {
        self.acceptance_mode
    }

    pub fn entries(&self) -> &[RecordedInput] {
        &self.entries
    }

    /// Record an input action; immediately rejects [`InputChannelProvenance::Synthetic`] when
    /// acceptance mode is active.
    pub fn record(
        &mut self,
        action: impl Into<String>,
        provenance: InputChannelProvenance,
    ) -> Result<(), String> {
        let action = action.into();
        if self.acceptance_mode && provenance.is_synthetic() {
            return Err(format!(
                "acceptance provenance violation: action {action:?} used synthetic input channel"
            ));
        }
        self.entries.push(RecordedInput { action, provenance });
        Ok(())
    }

    /// Verify that no recorded action violated acceptance provenance.
    pub fn verify_acceptance(&self) -> Result<(), String> {
        if !self.acceptance_mode {
            return Ok(());
        }
        for entry in &self.entries {
            if entry.provenance.is_synthetic() {
                return Err(format!(
                    "acceptance provenance violation: recorded synthetic action {:?}",
                    entry.action
                ));
            }
        }
        Ok(())
    }
}

/// Native OS input driver sending real hardware-level OS events to the spawned `oblikovati` window.
pub struct NativeOsInput;

impl NativeOsInput {
    /// Send a real left mouse click at screen coordinates `[x, y]` through Linux X11 XTest.
    #[cfg(target_os = "linux")]
    pub fn x11_click(ledger: &mut InputProvenanceLedger, position: [i16; 2]) -> Result<(), String> {
        use x11rb::connection::Connection;
        use x11rb::protocol::xproto::{
            BUTTON_PRESS_EVENT, BUTTON_RELEASE_EVENT, MOTION_NOTIFY_EVENT,
        };
        use x11rb::protocol::xtest::ConnectionExt as _;

        let (conn, screen) = x11rb::connect(None).map_err(|e| format!("X11 connect: {e}"))?;
        let root = conn.setup().roots[screen].root;
        let [x, y] = position;
        conn.xtest_fake_input(MOTION_NOTIFY_EVENT, 0, 0, root, x, y, 0)
            .map_err(|e| format!("XTest motion: {e}"))?
            .check()
            .map_err(|e| format!("XTest motion check: {e}"))?;
        for event in [BUTTON_PRESS_EVENT, BUTTON_RELEASE_EVENT] {
            conn.xtest_fake_input(event, 1, 0, root, x, y, 0)
                .map_err(|e| format!("XTest button: {e}"))?
                .check()
                .map_err(|e| format!("XTest button check: {e}"))?;
        }
        conn.flush().map_err(|e| format!("X11 flush: {e}"))?;
        ledger.record(
            format!("x11_click({x},{y})"),
            InputChannelProvenance::NativeOsX11XTest,
        )
    }

    /// Send a real mouse wheel scroll at screen coordinates `[x, y]` through Linux X11 XTest.
    #[cfg(target_os = "linux")]
    pub fn x11_scroll(
        ledger: &mut InputProvenanceLedger,
        position: [i16; 2],
        notches: i32,
    ) -> Result<(), String> {
        use x11rb::connection::Connection;
        use x11rb::protocol::xproto::{
            BUTTON_PRESS_EVENT, BUTTON_RELEASE_EVENT, MOTION_NOTIFY_EVENT,
        };
        use x11rb::protocol::xtest::ConnectionExt as _;

        if notches == 0 || notches.unsigned_abs() > 20 {
            return Err(format!("x11_scroll notches {notches}: expected 1..=20"));
        }
        let (conn, screen) = x11rb::connect(None).map_err(|e| format!("X11 connect: {e}"))?;
        let root = conn.setup().roots[screen].root;
        let [x, y] = position;
        conn.xtest_fake_input(MOTION_NOTIFY_EVENT, 0, 0, root, x, y, 0)
            .map_err(|e| format!("XTest motion: {e}"))?
            .check()
            .map_err(|e| format!("XTest motion check: {e}"))?;
        let button = if notches > 0 { 4 } else { 5 };
        for _ in 0..notches.unsigned_abs() {
            for event in [BUTTON_PRESS_EVENT, BUTTON_RELEASE_EVENT] {
                conn.xtest_fake_input(event, button, 0, root, x, y, 0)
                    .map_err(|e| format!("XTest wheel: {e}"))?
                    .check()
                    .map_err(|e| format!("XTest wheel check: {e}"))?;
            }
        }
        conn.flush().map_err(|e| format!("X11 flush: {e}"))?;
        ledger.record(
            format!("x11_scroll({x},{y},{notches})"),
            InputChannelProvenance::NativeOsX11XTest,
        )
    }

    /// Probe whether the desktop AT-SPI / AccessKit accessibility bus is reachable on Linux.
    pub fn probe_accessibility_bus() -> bool {
        if cfg!(not(target_os = "linux")) {
            return false;
        }
        Command::new("busctl")
            .args(["--user", "status", "org.a11y.Bus"])
            .output()
            .is_ok_and(|o| o.status.success())
    }
}
