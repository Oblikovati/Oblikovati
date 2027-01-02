// SPDX-License-Identifier: GPL-2.0-only
//! The parts of these steps that other areas also use.

pub use crate::steps::shell::appearance::memory::AppearanceMemory;
pub use crate::steps::shell::appearance::pictures::Picture;
pub use crate::steps::shell::appearance::windows::{await_window, open_browser};

pub mod asset_windows;
pub mod memory;
pub mod pictures;
pub mod windows;
