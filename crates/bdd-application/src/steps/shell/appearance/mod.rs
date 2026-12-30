// SPDX-License-Identifier: GPL-2.0-only
//! The Appearance Editor and the Texture Editor, with the mouse and the keyboard of a user (#4429).
//!
//! A step names a control as the user reads it, for example "Amount". The section in hand and the
//! front window say which control it is. Pictures are compared with the pixels of the window.

mod answers;
pub(crate) mod asset_windows;
mod choices;
mod color_dialog;
mod create;
mod displays;
mod fields;
mod form;
mod information;
mod lists;
mod looks;
pub(crate) use oblikovati_bdd_core::steps::shell::appearance::memory;
mod numbers;
mod pictures;
mod preview_options;
mod reopen;
mod switches;
mod texture_forms;
mod texture_looks;
mod textures;
mod windows;
mod words;

pub(crate) use memory::AppearanceMemory;
pub(in crate::steps::shell) use pictures::Picture;
pub(crate) use windows::{CHOOSER, await_closed, await_window, open_browser};
