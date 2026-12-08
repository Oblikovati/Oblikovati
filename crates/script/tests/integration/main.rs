// SPDX-License-Identifier: GPL-2.0-only

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
mod console;
mod editor;
mod editor_analysis;
mod editor_blocks;
mod editor_completion;
mod editor_popup;
mod editor_search;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
mod engine;
mod help;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
mod surfacing_script;
mod syntax;
