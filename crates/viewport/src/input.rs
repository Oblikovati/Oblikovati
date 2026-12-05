// SPDX-License-Identifier: GPL-2.0-only
//! Normalized raw viewport input events.
//! Keyboard events emit `oblikovati_command_core::KeyEvent` directly with ZERO hardcoded
//! command translation (ADR-0048, T03/T10).

use oblikovati_command_core::{KeyEvent, Modifiers};
use serde::{Deserialize, Serialize};

/// Mouse button discriminant.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ViewportButton {
    Left,
    Middle,
    Right,
}

/// Pointer event phase.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ViewportPointerKind {
    Down,
    Move,
    Up,
}

/// Normalized pointer input in logical viewport pixels.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ViewportPointerEvent {
    pub kind: ViewportPointerKind,
    pub button: Option<ViewportButton>,
    pub x: f32,
    pub y: f32,
    pub modifiers: Modifiers,
}

/// Normalized scroll wheel input.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ViewportWheelEvent {
    pub delta_y: f32,
    pub x: f32,
    pub y: f32,
    pub modifiers: Modifiers,
}

/// Platform-neutral raw viewport event routed cleanly into `KeyboardRouter` and `GuiFrameEngine`.
#[derive(Clone, Debug, PartialEq)]
pub enum ViewportEvent {
    Key(KeyEvent),
    Pointer(ViewportPointerEvent),
    Wheel(ViewportWheelEvent),
    Resize { width: u32, height: u32 },
    CloseRequested,
}
