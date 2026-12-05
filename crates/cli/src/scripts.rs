// SPDX-License-Identifier: GPL-2.0-only
//! Headless Lua script execution backed directly by `WorkspaceHost` with ZERO optional builders.

use crate::write_line;
use oblikovati_script::{IsolatedLuaEngine, ScriptLimits, ScriptProgram};
use oblikovati_storage::DocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost, supported_methods};
use std::{
    ffi::OsString,
    io::Write,
    path::{Path, PathBuf},
};

mod arguments;
mod source;

pub use source::{NativeScriptSources, ScriptSources};

pub(super) fn run_native<F: DocumentFiles>(
    args: &[OsString],
    files: F,
    output: &mut dyn Write,
) -> Result<(), String> {
    let executable = std::env::current_exe()
        .map_err(|error| format!("script worker: expected current executable: {error}"))?;
    let engine =
        IsolatedLuaEngine::new(&executable, vec![oblikovati_script::WORKER_ARGUMENT.into()]);
    run_script_with_files(args, files, output, &mut NativeScriptSources, &engine)
}

/// Run the CLI Lua command against unified `WorkspaceHost` (`supported_methods()`).
pub fn run_script_with_files<F: DocumentFiles>(
    args: &[OsString],
    mut files: F,
    output: &mut dyn Write,
    sources: &mut dyn ScriptSources,
    engine: &IsolatedLuaEngine,
) -> Result<(), String> {
    let arguments = arguments::parse(args)?;
    let limits = ScriptLimits::default();
    let source = sources.read_source(&arguments.script, limits.source_bytes)?;

    let mut ws = Workspace::new();
    if let Some(doc_path) = arguments.document.as_deref() {
        ws.open_package(&mut files, doc_path)
            .map_err(|e| format!("script run: open {doc_path:?}: {e}"))?;
    }
    let host = WorkspaceHost::new(ws);
    let program = ScriptProgram {
        source,
        limits,
        methods: supported_methods().into_iter().map(String::from).collect(),
        parse_only: false,
    };
    let mut execution = engine.start(program)?;
    execution
        .wait(&host, output)
        .map_err(|error| format!("script run: {error}"))?;

    if let Some(save_path) = arguments.save.as_deref() {
        let active = host
            .workspace()
            .active_id()
            .ok_or_else(|| "script run: --save requires an active document".to_owned())?;
        host.workspace_mut()
            .save_package(active, &mut files, save_path)
            .map_err(|e| format!("script run: save {save_path:?}: {e}"))?;
        write_line(output, &format!("saved {}", save_path.display()))?;
    }
    Ok(())
}
