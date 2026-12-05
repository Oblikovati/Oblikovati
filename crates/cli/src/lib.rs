// SPDX-License-Identifier: GPL-2.0-only
//! Headless CLI commands backed by `oblikovati-workspace` (`Workspace` + `WorkspaceHost`).

#[path = "../build_identity.rs"]
mod build_identity;
mod commands;
mod scripts;

pub use build_identity::BuildIdentity;
pub use scripts::{NativeScriptSources, ScriptSources, run_script_with_files};

use oblikovati_storage::DocumentFiles;
use std::{ffi::OsString, io::Write};

/// Complete packaged provenance, or an explicitly unstamped development identity.
pub const BUILD_MANIFEST: &str = include_str!(concat!(env!("OUT_DIR"), "/build-manifest.json"));

const USAGE: &str = "oblikovati-cli — headless document tool\n\nusage:\n  oblikovati-cli new <type> <path> [--seed]\n  oblikovati-cli info <path> [--json]\n  oblikovati-cli open <path>\n  oblikovati-cli save-as <src> <dst>\n  oblikovati-cli script run <file.lua> [--doc <path>] [--save <path>]\n  oblikovati-cli version\n  oblikovati-cli help";

/// Execute one headless CLI command with injected `DocumentFiles` and output writer.
pub fn run_with_files<F: DocumentFiles>(
    arguments: &[OsString],
    mut files: F,
    output: &mut dyn Write,
) -> Result<(), String> {
    let Some((command, operands)) = arguments.split_first() else {
        return Err(format!("oblikovati-cli: no command\n{USAGE}"));
    };
    match command.to_str() {
        Some("new") => commands::execute_new(operands, &mut files, output),
        Some("info") => commands::execute_info(operands, &mut files, output),
        Some("open") => commands::execute_open(operands, &mut files, output),
        Some("save-as") => commands::execute_save_as(operands, &mut files, output),
        Some("script") => scripts::run_native(operands, files, output),
        Some("version" | "--version") => version(operands, output),
        Some("help" | "-h" | "--help") => write_line(output, USAGE),
        Some("import" | "export" | "export-flat" | "generate-assembly" | "check-updates") => {
            Err(format!(
                "oblikovati-cli: command {command:?} is not yet ported; available commands: new, open, save-as, script, info, version, help"
            ))
        }
        _ => Err(format!(
            "oblikovati-cli: unknown command {command:?}; expected new, open, save-as, script, info, version, or help"
        )),
    }
}

fn version(operands: &[OsString], output: &mut dyn Write) -> Result<(), String> {
    if !operands.is_empty() {
        return Err(format!("version: expected no arguments, got {operands:?}"));
    }
    let identity = BuildIdentity::parse(BUILD_MANIFEST)?;
    write_line(
        output,
        &format!(
            "oblikovati-cli {} (commit {})",
            identity.version, identity.application_commit
        ),
    )
}

pub(crate) fn write_line(output: &mut dyn Write, text: &str) -> Result<(), String> {
    writeln!(output, "{text}")
        .map_err(|error| format!("CLI output: expected a writable stream: {error}"))
}
