// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_foundation::GuidSource;
use oblikovati_script::{IsolatedLuaEngine, ScriptLimits, ScriptProgram};
use oblikovati_storage::DocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use std::path::{Path, PathBuf};
mod arguments;
mod source;
pub use source::{NativeScriptSources, ScriptSources};

pub(super) fn run_native<F: DocumentFiles>(
    args: &[OsString],
    files: F,
    guids: &mut dyn GuidSource,
    output: &mut dyn Write,
) -> Result<(), String> {
    let executable = std::env::current_exe()
        .map_err(|error| format!("script worker: expected current executable: {error}"))?;
    let engine =
        IsolatedLuaEngine::new(&executable, vec![oblikovati_script::WORKER_ARGUMENT.into()]);
    run_script_with_files(
        args,
        files,
        guids,
        output,
        &mut NativeScriptSources,
        &engine,
    )
}

/// Run the CLI Lua command over the unified [`WorkspaceHost`] with zero optional modeling builders.
pub fn run_script_with_files<F: DocumentFiles>(
    args: &[OsString],
    files: F,
    guids: &mut dyn GuidSource,
    output: &mut dyn Write,
    sources: &mut dyn ScriptSources,
    engine: &IsolatedLuaEngine,
) -> Result<(), String> {
    let arguments = arguments::parse(args)?;
    let limits = ScriptLimits::default();
    let source = sources.read_source(&arguments.script, limits.source_bytes)?;
    let mut session = ScriptSession::new(files, guids)?;
    session.open(arguments.document.as_deref())?;
    session.execute(source, limits, engine, output)?;
    session.save(arguments.save.as_deref(), output)
}

struct ScriptSession<'a, F: DocumentFiles> {
    workspace: Workspace<F>,
    guids: &'a mut dyn GuidSource,
    version: String,
}

impl<'a, F: DocumentFiles> ScriptSession<'a, F> {
    fn new(files: F, guids: &'a mut dyn GuidSource) -> Result<Self, String> {
        let workspace = Workspace::new(files);
        // A program must not run without a command that it can need.
        if !workspace.startup_problems().is_empty() {
            let refused = workspace.startup_status();
            return Err(format!("script run: expected all commands, got: {refused}"));
        }
        Ok(Self {
            workspace,
            guids,
            version: BuildIdentity::parse(BUILD_MANIFEST)?.version,
        })
    }

    fn open(&mut self, path: Option<&Path>) -> Result<(), String> {
        let Some(path) = path else {
            return Ok(());
        };
        self.workspace
            .open_document(path, &self.version, self.guids)
            .map(|_| ())
            .map_err(|error| format!("script run: open {path:?}: {error}"))
    }

    fn execute(
        &mut self,
        source: String,
        limits: ScriptLimits,
        engine: &IsolatedLuaEngine,
        output: &mut dyn Write,
    ) -> Result<(), String> {
        let program = ScriptProgram {
            source,
            limits,
            methods: WorkspaceHost::<F>::supported_methods(),
            parse_only: false,
        };
        let mut execution = engine.start(program)?;
        let host = WorkspaceHost::new(&mut self.workspace, self.guids, &self.version);
        execution
            .wait(&host, output)
            .map(|_| ())
            .map_err(|error| format!("script run: {error}"))
    }

    fn save(&mut self, path: Option<&Path>, output: &mut dyn Write) -> Result<(), String> {
        let Some(path) = path else {
            return Ok(());
        };
        let active = self
            .workspace
            .active_document_id()
            .ok_or("script run: save requested with no active document")?;
        let warnings = self
            .workspace
            .save_document_as(active, path, &self.version, self.guids)
            .map_err(|error| format!("script run: save {path:?}: {error}"))?;
        for warning in warnings {
            write_line(output, &format!("Save warning: {}", warning.detail))?;
        }
        write_line(
            output,
            &format!("saved active document to {}", path.display()),
        )
    }
}
