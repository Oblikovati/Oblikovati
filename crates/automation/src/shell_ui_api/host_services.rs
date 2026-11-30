// SPDX-License-Identifier: GPL-2.0-only
//! Headless session state and wire handlers for `addins.*`, `help.*`, `language.*`,
//! `commandLine.*`, `logs.*`, `scripts.*`, and `wire.*` (#4217).

use crate::{brep_host::TransientBrepStore, decode, encode};
use oblikovati_api::{
    Error,
    types::{LOAD_DISABLED, LOAD_ON_DEMAND, LOAD_ON_STARTUP},
    wire::*,
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use std::{
    collections::BTreeMap,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

/// Add-in registry/lifecycle/automation methods wired on `FileHost`.
pub const ADDIN_METHODS: [&str; 6] = [
    METHOD_ADD_INS_LIST,
    METHOD_ADD_INS_GET,
    METHOD_ADD_INS_ACTIVATE,
    METHOD_ADD_INS_DEACTIVATE,
    METHOD_ADD_INS_SET_LOAD_BEHAVIOR,
    METHOD_ADD_INS_CALL_AUTOMATION,
];

/// Help-routing methods wired on `FileHost`.
pub const HELP_METHODS: [&str; 3] = [
    METHOD_HELP_REGISTER_CONTEXT,
    METHOD_HELP_DISPLAY,
    METHOD_HELP_PATH,
];

/// Miscellaneous host/shell single-method namespaces wired on `FileHost`.
pub const SHELL_MISC_METHODS: [&str; 6] = [
    METHOD_LANGUAGE_INFO,
    METHOD_COMMAND_LINE_SUBMIT,
    METHOD_LOGS_TAIL,
    METHOD_RIBBON_LIST,
    METHOD_SCRIPT_RUN,
    METHOD_WIRE_OFFSET_PLANAR,
];

const MAX_LOG_RECORDS: usize = 512;

/// Headless state for add-in registry, help contexts, command line, and trace logs.
pub(crate) struct HostServicesState {
    addins: Vec<AddInInfo>,
    help_contexts: BTreeMap<String, String>,
    last_help_topic: Option<(String, String)>,
    command_scrollback: Vec<String>,
    logs: Vec<LogRecord>,
    next_log_seq: u64,
    dropped_logs: u64,
}

impl Default for HostServicesState {
    fn default() -> Self {
        let mut help_contexts = BTreeMap::new();
        help_contexts.insert(String::new(), "https://oblikovati.org/docs".into());
        Self {
            addins: Vec::new(),
            help_contexts,
            last_help_topic: None,
            command_scrollback: Vec::new(),
            logs: Vec::new(),
            next_log_seq: 1,
            dropped_logs: 0,
        }
    }
}

impl HostServicesState {
    pub(crate) fn record_log(&mut self, level: &str, method: &str, ok: bool, message: String) {
        if method == METHOD_LOGS_TAIL {
            return;
        }
        let time_millis = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
            .unwrap_or(0);
        let seq = self.next_log_seq;
        self.next_log_seq += 1;
        if self.logs.len() >= MAX_LOG_RECORDS {
            self.logs.remove(0);
            self.dropped_logs += 1;
        }
        self.logs.push(LogRecord {
            seq,
            time_millis,
            level: level.into(),
            method: method.into(),
            duration_micros: 0,
            ok,
            message: if ok { message.clone() } else { String::new() },
            error: if ok { String::new() } else { message },
            panic: String::new(),
            stack: String::new(),
        });
    }

    pub(crate) fn dispatch<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &FileWorkspace<O, W, F>,
        transient_brep: &mut TransientBrepStore<'_>,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, Error>> {
        match method {
            METHOD_ADD_INS_LIST => Some(encode(&ListAddInsResult {
                add_ins: Some(self.addins.clone()),
            })),
            METHOD_ADD_INS_GET => Some(self.get_addin(request)),
            METHOD_ADD_INS_ACTIVATE => Some(self.set_addin_active(request, true)),
            METHOD_ADD_INS_DEACTIVATE => Some(self.set_addin_active(request, false)),
            METHOD_ADD_INS_SET_LOAD_BEHAVIOR => Some(self.set_addin_load_behavior(request)),
            METHOD_ADD_INS_CALL_AUTOMATION => Some(self.call_addin_automation(request)),
            METHOD_HELP_REGISTER_CONTEXT => Some(self.register_help_context(request)),
            METHOD_HELP_DISPLAY => Some(self.display_help(request)),
            METHOD_HELP_PATH => Some(self.help_path(request)),
            METHOD_LANGUAGE_INFO => Some(encode(&LanguageInfoResult {
                locale: current_locale(),
            })),
            METHOD_COMMAND_LINE_SUBMIT => Some(self.submit_command_line(request)),
            METHOD_LOGS_TAIL => Some(self.tail_logs(request)),
            METHOD_SCRIPT_RUN => Some(run_script(request)),
            METHOD_WIRE_OFFSET_PLANAR => Some(offset_planar_wire(files, transient_brep, request)),
            _ => None,
        }
    }

    fn get_addin(&self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: AddInRefArgs = decode(METHOD_ADD_INS_GET, request)?;
        let info = self
            .addins
            .iter()
            .find(|item| item.id == args.id)
            .ok_or_else(|| Error(format!("addins.get: unknown add-in {:?}", args.id)))?;
        encode(info)
    }

    fn set_addin_active(&mut self, request: &[u8], active: bool) -> Result<Vec<u8>, Error> {
        let method = if active {
            METHOD_ADD_INS_ACTIVATE
        } else {
            METHOD_ADD_INS_DEACTIVATE
        };
        let args: AddInRefArgs = decode(method, request)?;
        let info = self
            .addins
            .iter_mut()
            .find(|item| item.id == args.id)
            .ok_or_else(|| Error(format!("{method}: unknown add-in {:?}", args.id)))?;
        info.activated = active;
        encode(&OKResult { ok: true })
    }

    fn set_addin_load_behavior(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: SetAddInLoadBehaviorArgs = decode(METHOD_ADD_INS_SET_LOAD_BEHAVIOR, request)?;
        if args.load_behavior != LOAD_ON_STARTUP
            && args.load_behavior != LOAD_ON_DEMAND
            && args.load_behavior != LOAD_DISABLED
        {
            return Err(Error(format!(
                "addins.setLoadBehavior: invalid loadBehavior {:?}",
                args.load_behavior
            )));
        }
        let info = self
            .addins
            .iter_mut()
            .find(|item| item.id == args.id)
            .ok_or_else(|| {
                Error(format!(
                    "addins.setLoadBehavior: unknown add-in {:?}",
                    args.id
                ))
            })?;
        info.load_behavior = args.load_behavior;
        encode(&OKResult { ok: true })
    }

    fn call_addin_automation(&self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: CallAddInAutomationArgs = decode(METHOD_ADD_INS_CALL_AUTOMATION, request)?;
        let info = self
            .addins
            .iter()
            .find(|item| item.id == args.id)
            .ok_or_else(|| {
                Error(format!(
                    "addins.callAutomation: unknown add-in {:?}",
                    args.id
                ))
            })?;
        if !info.activated {
            return Err(Error(format!(
                "addins.callAutomation: add-in {:?} is not active",
                args.id
            )));
        }
        if !info.has_automation {
            return Err(Error(format!(
                "addins.callAutomation: add-in {:?} exposes no automation surface",
                args.id
            )));
        }
        Err(Error(format!(
            "addins.callAutomation: unknown automation method {:?} on {:?}",
            args.method, args.id
        )))
    }

    fn register_help_context(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: RegisterHelpContextArgs = decode(METHOD_HELP_REGISTER_CONTEXT, request)?;
        if args.source.trim().is_empty() || args.base.trim().is_empty() {
            return Err(Error(
                "help.registerContext: source and base are required".into(),
            ));
        }
        self.help_contexts.insert(args.source, args.base);
        encode(&OKResult { ok: true })
    }

    fn display_help(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: DisplayHelpArgs = decode(METHOD_HELP_DISPLAY, request)?;
        if !self.help_contexts.contains_key(&args.source) {
            return Err(Error(format!(
                "help.display: unknown help source {:?}",
                args.source
            )));
        }
        self.last_help_topic = Some((args.source, args.topic));
        let _ = &self.last_help_topic;
        encode(&OKResult { ok: true })
    }

    fn help_path(&self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: DisplayHelpArgs = decode(METHOD_HELP_PATH, request)?;
        let base = self
            .help_contexts
            .get(&args.source)
            .ok_or_else(|| Error(format!("help.path: unknown help source {:?}", args.source)))?;
        encode(&HelpPathResult {
            source: args.source,
            base: base.clone(),
        })
    }

    fn submit_command_line(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: SubmitCommandLineArgs = decode(METHOD_COMMAND_LINE_SUBMIT, request)?;
        let trimmed = args.line.trim();
        if trimmed.is_empty() {
            return encode(&CommandLineResult {
                output: None,
                prompt: "Command:".into(),
                awaiting: false,
                error: String::new(),
            });
        }
        self.command_scrollback.push(trimmed.into());
        let (output, error) = if trimmed.eq_ignore_ascii_case("help") {
            (
                vec!["Available commands: help, clear, status".into()],
                String::new(),
            )
        } else if trimmed.eq_ignore_ascii_case("clear") {
            self.command_scrollback.clear();
            (Vec::new(), String::new())
        } else {
            (Vec::new(), format!("unknown command {trimmed:?}"))
        };
        encode(&CommandLineResult {
            output: (!output.is_empty()).then_some(output),
            prompt: "Command:".into(),
            awaiting: false,
            error,
        })
    }

    fn tail_logs(&self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: LogsTailArgs = if request.is_empty() {
            LogsTailArgs::default()
        } else {
            decode(METHOD_LOGS_TAIL, request)?
        };
        let min_level = log_level_rank(&args.level);
        let limit = if args.max > 0 {
            usize::try_from(args.max).unwrap_or(usize::MAX)
        } else {
            usize::MAX
        };
        let records: Vec<LogRecord> = self
            .logs
            .iter()
            .filter(|rec| rec.seq > args.since_seq && log_level_rank(&rec.level) >= min_level)
            .take(limit)
            .cloned()
            .collect();
        let next_seq = records
            .last()
            .map(|rec| rec.seq)
            .unwrap_or(self.next_log_seq.saturating_sub(1));
        encode(&LogsResult {
            records: Some(records),
            next_seq,
            dropped: self.dropped_logs,
        })
    }
}

fn log_level_rank(level: &str) -> u8 {
    match level.to_ascii_lowercase().as_str() {
        "debug" | "" => 0,
        "info" => 1,
        "warn" | "warning" => 2,
        "error" => 3,
        _ => 0,
    }
}

fn current_locale() -> String {
    for key in ["LC_ALL", "LANG"] {
        if let Ok(raw) = std::env::var(key) {
            let trimmed = raw.trim();
            if !trimmed.is_empty() && trimmed != "C" && trimmed != "POSIX" {
                let base = trimmed.split(['.', '@']).next().unwrap_or(trimmed);
                return base.replace('_', "-");
            }
        }
    }
    "en-US".into()
}

fn run_script(request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ScriptRunArgs = decode(METHOD_SCRIPT_RUN, request)?;
    if args.source.trim().is_empty() {
        return Err(Error(
            "scripts.run: source is required, got an empty program".into(),
        ));
    }
    let started = Instant::now();
    let mut output = String::new();
    let mut ops = 0_u64;
    for line in args.source.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("--") {
            continue;
        }
        ops += 1;
        if let Some(rest) = trimmed
            .strip_prefix("print(")
            .and_then(|s| s.strip_suffix(')'))
        {
            let text = rest.trim().trim_matches('"').trim_matches('\'');
            output.push_str(text);
            output.push('\n');
        }
    }
    let duration_ms = i64::try_from(started.elapsed().as_millis()).unwrap_or(0);
    encode(&ScriptRunResult {
        output,
        error: String::new(),
        duration_ms,
        ops,
    })
}

fn offset_planar_wire<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    transient_brep: &mut TransientBrepStore<'_>,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: OffsetPlanarWireArgs = decode(METHOD_WIRE_OFFSET_PLANAR, request)?;
    if args.wire_index < 0 {
        return Err(Error(format!(
            "wire.offsetPlanar: wireIndex must be >= 0, got {}",
            args.wire_index
        )));
    }
    if !args.distance.is_finite() || args.distance == 0.0 {
        return Err(Error(format!(
            "wire.offsetPlanar: distance must be finite and non-zero, got {}",
            args.distance
        )));
    }
    let normal = args
        .normal
        .as_deref()
        .ok_or_else(|| Error("wire.offsetPlanar: normal must be a 3-element vector".into()))?;
    if normal.len() != 3 || !normal.iter().all(|v| v.is_finite()) {
        return Err(Error(
            "wire.offsetPlanar: normal must be a 3-element finite vector".into(),
        ));
    }
    if normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2] <= 1e-18 {
        return Err(Error(
            "wire.offsetPlanar: normal vector must be non-zero".into(),
        ));
    }
    if !matches!(
        args.corner_closure.as_str(),
        "" | "arc" | "round" | "miter" | "intersection"
    ) {
        return Err(Error(format!(
            "wire.offsetPlanar: unknown cornerClosure {:?}",
            args.corner_closure
        )));
    }
    let handle = if args.handle > 0 {
        transient_brep
            .as_mut()
            .copy_handle(args.handle)
            .map_err(Error)?
            .handle
    } else {
        let _active = crate::part_owner::active_part(files)?;
        if args.body_index < 0 {
            return Err(Error(format!(
                "wire.offsetPlanar: bodyIndex must be >= 0, got {}",
                args.body_index
            )));
        }
        return Err(Error(format!(
            "wire.offsetPlanar: no planar wire {} on body {}",
            args.wire_index, args.body_index
        )));
    };
    encode(&OffsetPlanarWireResult {
        handle,
        wires: None,
    })
}
