// SPDX-License-Identifier: GPL-2.0-only
//! `scripts.run`: one Lua program of a client in an isolated worker process, on the live desktop.
//!
//! The call keeps the owner thread until the program ends, as each other wire method does. The wall
//! limit bounds this time.

use super::{DesktopRuntime, DisplayHost, updater_wire::RuntimeDisplayAdapter};
use oblikovati_api::{
    Error,
    client::Caller,
    wire::{METHOD_INTERACTION_BEGIN_PICK, METHOD_SCRIPT_RUN, ScriptRunArgs, ScriptRunResult},
};
use oblikovati_script::{IsolatedLuaEngine, ScriptLimits, ScriptProgram, WORKER_ARGUMENT};
use oblikovati_viewport::ViewportCapture;
use oblikovati_workspace::{DocumentFiles, decode_wire_arguments, encode_wire_reply};
use std::{cell::RefCell, sync::Arc, time::Instant};

const DEFAULT_WALL_MILLIS: u64 = 10_000;
/// A client must not stop the window for a longer time.
const MAX_WALL_MILLIS: u64 = 60_000;

/// The engine of this process, or the reason why there is none.
pub(super) type ScriptEngine = Result<Arc<IsolatedLuaEngine>, String>;

/// The desktop executable is its own worker, see `main.rs`.
pub(super) fn own_engine() -> ScriptEngine {
    let executable = std::env::current_exe()
        .map_err(|cause| format!("script worker: expected the current executable: {cause}"))?;
    let engine = IsolatedLuaEngine::new(&executable, vec![WORKER_ARGUMENT.into()]);
    Ok(Arc::new(engine))
}

/// Run the program of `request` with `host` as its door to the desktop. A program that fails gives
/// a reply with its output and the reason; only a refused start is an error of the call.
pub(super) fn run<F: DocumentFiles>(
    engine: &ScriptEngine,
    request: &[u8],
    host: &impl Caller,
) -> Result<Vec<u8>, Error> {
    let engine = engine.as_ref().map_err(|cause| refused(cause))?;
    let program = program_of::<F>(request)?;
    let started = Instant::now();
    let mut execution = engine.start(program).map_err(|cause| refused(&cause))?;
    let mut output = Vec::new();
    let outcome = execution.wait(&OneProgram(host), &mut output);
    encode_script_reply(outcome, &output, started)
}

fn encode_script_reply(
    outcome: Result<oblikovati_script::ScriptReport, String>,
    output: &[u8],
    started: Instant,
) -> Result<Vec<u8>, Error> {
    let (ops, error) = match outcome {
        Ok(report) => (report.instructions, String::new()),
        Err(cause) => (0, cause),
    };
    encode_wire_reply(&ScriptRunResult {
        output: String::from_utf8_lossy(output).into_owned(),
        error,
        duration_ms: i64::try_from(started.elapsed().as_millis()).unwrap_or(i64::MAX),
        ops,
    })
}

fn refused(cause: &str) -> Error {
    Error(format!("{METHOD_SCRIPT_RUN}: {cause}"))
}

fn program_of<F: DocumentFiles>(request: &[u8]) -> Result<ScriptProgram, Error> {
    let args: ScriptRunArgs = decode_wire_arguments(METHOD_SCRIPT_RUN, request)?;
    if args.source.trim().is_empty() {
        return Err(refused(&format!(
            "source {:?}: expected a Lua program",
            args.source
        )));
    }
    Ok(ScriptProgram {
        source: args.source,
        methods: DisplayHost::<F, RuntimeDisplayAdapter<'static>>::supported_methods(),
        limits: ScriptLimits {
            wall_millis: wall_millis(args.wall_ms),
            ..ScriptLimits::default()
        },
        parse_only: false,
    })
}

/// Zero or a negative number selects the default time.
fn wall_millis(requested: i64) -> u64 {
    match u64::try_from(requested) {
        Err(_) | Ok(0) => DEFAULT_WALL_MILLIS,
        Ok(millis) => millis.min(MAX_WALL_MILLIS),
    }
}

/// The methods that a program can call. The engine runs one program at a time, and the outer program
/// owns it until its end.
struct OneProgram<'a, C>(&'a C);

impl<C: Caller> Caller for OneProgram<'_, C> {
    fn call(&self, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
        match method {
            METHOD_SCRIPT_RUN => Err(refused(
                "a program cannot start a program; expected other methods",
            )),
            METHOD_INTERACTION_BEGIN_PICK => Err(refused(&format!(
                "{method}: a program ends before the user answers a pick; expected a pick from a client"
            ))),
            _ => self.0.call(method, request),
        }
    }
}

type Capture<'a> = &'a mut dyn FnMut() -> Result<ViewportCapture, String>;

/// The desktop of a client without a window loop, for example `--wire-stdio`.
struct DesktopCaller<'a, F: DocumentFiles>(RefCell<(&'a mut DesktopRuntime<F>, Capture<'a>)>);

impl<F: DocumentFiles> Caller for DesktopCaller<'_, F> {
    fn call(&self, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
        let mut borrowed = self.0.borrow_mut();
        let (desktop, capture) = &mut *borrowed;
        desktop.dispatch_wire(method, request, *capture)
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Use a different worker executable. Example: `runtime.set_script_engine(engine)` in a test,
    /// because the test executable is no script worker.
    pub fn set_script_engine(&mut self, engine: IsolatedLuaEngine) {
        self.script_engine = Ok(Arc::new(engine));
    }

    pub(super) fn dispatch_script_run(
        &mut self,
        request: &[u8],
        capture: Capture<'_>,
    ) -> Result<Vec<u8>, Error> {
        let engine = self.script_engine.clone();
        run::<F>(
            &engine,
            request,
            &DesktopCaller(RefCell::new((self, capture))),
        )
    }
}
