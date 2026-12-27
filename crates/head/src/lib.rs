// SPDX-License-Identifier: GPL-2.0-only
//! Oblikovati desktop composition root (`Workspace` + `GuiFrameEngine` + `Viewport` + `AccessKit`).

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
mod accessibility;
#[cfg(any(unix, windows))]
mod addin_discovery;
mod arguments;
#[cfg(any(unix, windows, target_arch = "wasm32", test))]
mod assembly_producer;
#[cfg(any(unix, windows, target_arch = "wasm32"))]
mod capture_png;
#[cfg(any(unix, windows, target_arch = "wasm32"))]
pub mod runtime;
#[cfg(any(unix, windows, target_arch = "wasm32"))]
mod temporary_folder;
#[cfg(any(target_arch = "wasm32", test))]
mod web_files;
#[cfg(target_arch = "wasm32")]
pub mod web_host;

#[cfg(all(
    test,
    any(target_os = "linux", target_os = "windows", target_os = "macos")
))]
pub(crate) use oblikovati_gui::test_context_lease as test_context;

pub use arguments::{HeadCommand, HeadOptions, HeadSummary, parse_arguments};
#[cfg(any(unix, windows, target_arch = "wasm32"))]
pub use capture_png::{NativeWindowCaptureFiles, WindowCaptureFiles};
#[cfg(any(unix, windows))]
pub use runtime::run_desktop_documents;
#[cfg(any(unix, windows, target_arch = "wasm32"))]
pub use runtime::{DesktopRuntime, DisplayHost};

use std::{ffi::OsString, io::Write};

const USAGE: &str = "usage: oblikovati [--frames N] [--] [FILE ...]\n       oblikovati --help\n       oblikovati --version\n\nOpen native documents and .opj projects. The first project is active.\n0 frames runs until the window closes. A positive count bounds a smoke run.";

/// Execute the desktop entry point with injected output; example: `run(&["--help".into()], output)?;`.
pub fn run(arguments: &[OsString], output: &mut dyn Write) -> Result<(), String> {
    match parse_arguments(arguments)? {
        HeadCommand::Help => write_output(output, USAGE),
        HeadCommand::Version => {
            let identity = oblikovati_cli::BuildIdentity::parse(oblikovati_cli::BUILD_MANIFEST)?;
            write_output(
                output,
                &format!(
                    "oblikovati {} (commit {})",
                    identity.version, identity.application_commit
                ),
            )
        }
        HeadCommand::Window(options) => launch_documents(options, &[]),
        HeadCommand::OpenDocuments { options, documents } => launch_documents(options, &documents),
        HeadCommand::WireStdio { documents } => launch_wire_stdio(&documents),
        HeadCommand::AutomationWindow {
            options,
            listen,
            documents,
        } => launch_automation_window(options, &listen, &documents),
    }
}

#[cfg(any(unix, windows))]
fn launch_documents(options: HeadOptions, documents: &[std::path::PathBuf]) -> Result<(), String> {
    runtime::run_desktop_documents(options, documents).map(|_| ())
}

#[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
fn launch_documents(_: HeadOptions, _: &[std::path::PathBuf]) -> Result<(), String> {
    Err("desktop target: expected a Linux, Windows, or macOS desktop".into())
}

#[cfg(any(unix, windows))]
fn launch_wire_stdio(documents: &[std::path::PathBuf]) -> Result<(), String> {
    runtime::run_wire_stdio(documents)
}

#[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
fn launch_wire_stdio(_: &[std::path::PathBuf]) -> Result<(), String> {
    Err("desktop target: expected a Linux, Windows, or macOS desktop".into())
}

#[cfg(any(unix, windows))]
fn launch_automation_window(
    options: HeadOptions,
    listen: &str,
    documents: &[std::path::PathBuf],
) -> Result<(), String> {
    runtime::run_desktop_documents_with_automation(options, documents, Some(listen)).map(|_| ())
}

#[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
fn launch_automation_window(
    _: HeadOptions,
    _: &str,
    _: &[std::path::PathBuf],
) -> Result<(), String> {
    Err("desktop target: expected a Linux, Windows, or macOS desktop".into())
}

fn write_output(output: &mut dyn Write, text: &str) -> Result<(), String> {
    writeln!(output, "{text}")
        .map_err(|error| format!("head output: expected a writable stream: {error}"))
}
