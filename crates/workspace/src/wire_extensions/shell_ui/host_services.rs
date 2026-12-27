// SPDX-License-Identifier: GPL-2.0-only
//! Headless session state and wire handlers for `addins.*`, `help.*`, and
//! `logs.*` (#4217, #4308).

use crate::host::{decode_wire_arguments as decode, encode_wire_reply as encode};
use oblikovati_api::{Error, wire::*};
use oblikovati_foundation::system_time_now;
use std::{collections::BTreeMap, time::UNIX_EPOCH};

/// Add-in registry/lifecycle/automation methods wired on `WorkspaceHost`.
pub const ADDIN_METHODS: [&str; 6] = [
    METHOD_ADD_INS_LIST,
    METHOD_ADD_INS_GET,
    METHOD_ADD_INS_ACTIVATE,
    METHOD_ADD_INS_DEACTIVATE,
    METHOD_ADD_INS_SET_LOAD_BEHAVIOR,
    METHOD_ADD_INS_CALL_AUTOMATION,
];

/// Help-routing methods wired on `WorkspaceHost`.
pub const HELP_METHODS: [&str; 3] = [
    METHOD_HELP_REGISTER_CONTEXT,
    METHOD_HELP_DISPLAY,
    METHOD_HELP_PATH,
];

/// Trace-log methods wired on `WorkspaceHost`.
pub const LOG_METHODS: [&str; 1] = [METHOD_LOGS_TAIL];

const MAX_LOG_RECORDS: usize = 512;

/// Headless state for add-in registry, help contexts, and trace logs.
pub(crate) struct HostServicesState {
    help_contexts: BTreeMap<String, String>,
    /// The page that the window must open in the web browser.
    help_address: Option<String>,
    logs: Vec<LogRecord>,
    next_log_seq: u64,
    dropped_logs: u64,
}

impl Default for HostServicesState {
    fn default() -> Self {
        let mut help_contexts = BTreeMap::new();
        help_contexts.insert(String::new(), "https://oblikovati.org/docs".into());
        Self {
            help_contexts,
            help_address: None,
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
        let seq = self.next_log_seq;
        self.next_log_seq += 1;
        if self.logs.len() >= MAX_LOG_RECORDS {
            self.logs.remove(0);
            self.dropped_logs += 1;
        }
        self.logs
            .push(build_log_record(seq, level, method, ok, message));
    }

    pub(crate) fn dispatch(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, Error>> {
        match method {
            METHOD_ADD_INS_LIST => Some(encode(&ListAddInsResult {
                add_ins: Some(Vec::new()),
            })),
            _ if ADDIN_METHODS.contains(&method) => Some(Err(no_addin_host(method))),
            METHOD_HELP_REGISTER_CONTEXT => Some(self.register_help_context(request)),
            METHOD_HELP_DISPLAY => Some(self.display_help(request)),
            METHOD_HELP_PATH => Some(self.help_path(request)),
            METHOD_LOGS_TAIL => Some(self.tail_logs(request)),
            _ => None,
        }
    }

    fn register_help_context(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: RegisterHelpContextArgs = decode(METHOD_HELP_REGISTER_CONTEXT, request)?;
        if args.source.trim().is_empty() || args.base.trim().is_empty() {
            return Err(Error(
                "help.registerContext: source and base are required".into(),
            ));
        }
        // The desktop can start a program for any other text.
        let web = is_web_address(&args.base);
        if !web && !std::path::Path::new(&args.base).is_absolute() {
            return Err(Error(format!(
                "help.registerContext: base {:?}: expected a web address or an absolute path",
                args.base
            )));
        }
        self.help_contexts.insert(args.source, args.base);
        encode(&OKResult { ok: true })
    }

    fn display_help(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: DisplayHelpArgs = decode(METHOD_HELP_DISPLAY, request)?;
        self.request_help(METHOD_HELP_DISPLAY, &args.source, &args.topic)?;
        encode(&OKResult { ok: true })
    }

    /// The page that a person or an add-in asked for; the window opens it one time.
    pub(crate) fn take_help_address(&mut self) -> Option<String> {
        self.help_address.take()
    }

    /// Ask for the page of a panel. A context is a help source, or a source, "/", and a topic.
    pub(crate) fn request_context_help(&mut self, context: &str) -> Result<(), Error> {
        let whole = self.help_contexts.contains_key(context);
        let (source, topic) = match context.rsplit_once('/').filter(|_| !whole) {
            Some(parts) => parts,
            None => (context, ""),
        };
        self.request_help("help button", source, topic)
    }

    fn request_help(&mut self, caller: &str, source: &str, topic: &str) -> Result<(), Error> {
        let base = self
            .help_contexts
            .get(source)
            .ok_or_else(|| Error(format!("{caller}: unknown help source {source:?}")))?;
        let scheme = if is_web_address(base) { "" } else { "file://" };
        let base = base.trim_end_matches('/');
        let topic = topic.trim_start_matches('/');
        self.help_address = Some(match topic.is_empty() {
            true => format!("{scheme}{base}"),
            false => format!("{scheme}{base}/{topic}"),
        });
        Ok(())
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

    fn tail_logs(&self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args = decode_tail_args(request)?;
        let records = self.collect_logs(&args);
        let fallback = self.next_log_seq.saturating_sub(1);
        let next_seq = records.last().map_or(fallback, |rec| rec.seq);
        encode(&LogsResult {
            records: Some(records),
            next_seq,
            dropped: self.dropped_logs,
        })
    }

    fn collect_logs(&self, args: &LogsTailArgs) -> Vec<LogRecord> {
        let min_level = log_level_rank(&args.level);
        let limit = usize::try_from(args.max)
            .ok()
            .filter(|&n| n > 0)
            .unwrap_or(usize::MAX);
        self.logs
            .iter()
            .filter(|rec| rec.seq > args.since_seq && log_level_rank(&rec.level) >= min_level)
            .take(limit)
            .cloned()
            .collect()
    }
}

fn decode_tail_args(request: &[u8]) -> Result<LogsTailArgs, Error> {
    if request.is_empty() {
        Ok(LogsTailArgs::default())
    } else {
        decode(METHOD_LOGS_TAIL, request)
    }
}

fn build_log_record(seq: u64, level: &str, method: &str, ok: bool, message: String) -> LogRecord {
    let time_millis = system_time_now()
        .duration_since(UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
        .unwrap_or(0);
    LogRecord {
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
    }
}

/// The window of the desktop owns the native add-ins and answers these methods before this host.
fn no_addin_host(method: &str) -> Error {
    Error(format!(
        "{method}: this host loads no add-ins; expected the window of the desktop application"
    ))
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

fn is_web_address(text: &str) -> bool {
    text.starts_with("https://") || text.starts_with("http://")
}
