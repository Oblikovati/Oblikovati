// SPDX-License-Identifier: GPL-2.0-only
use std::{
    ffi::{OsStr, OsString},
    path::PathBuf,
};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HeadOptions {
    pub frames: Option<u64>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HeadSummary {
    pub attempts: u64,
    pub completed: u64,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HeadCommand {
    Help,
    Version,
    Window(HeadOptions),
    OpenDocuments {
        options: HeadOptions,
        documents: Vec<PathBuf>,
    },
    WireStdio {
        documents: Vec<PathBuf>,
    },
    AutomationWindow {
        options: HeadOptions,
        listen: String,
        documents: Vec<PathBuf>,
    },
}
#[derive(Default)]
struct LaunchArguments {
    options: HeadOptions,
    documents: Vec<PathBuf>,
    literal_paths: bool,
    frames_seen: bool,
    wire_stdio: bool,
    automation_listen: Option<String>,
}
/// Validate before opening a native window; example: `parse_arguments(&["--frames".into(), "3".into(), "part.opd".into()])?`.
pub fn parse_arguments(arguments: &[OsString]) -> Result<HeadCommand, String> {
    match arguments {
        [flag] if ["--help", "-h"].contains(&flag.to_str().unwrap_or("")) => {
            return Ok(HeadCommand::Help);
        }
        [flag] if ["--version", "version"].contains(&flag.to_str().unwrap_or("")) => {
            return Ok(HeadCommand::Version);
        }
        _ => {}
    }
    let mut launch = LaunchArguments::default();
    let mut remaining = arguments.iter();
    while let Some(argument) = remaining.next() {
        launch.consume(argument, &mut remaining)?;
    }
    Ok(launch.into_command())
}
impl LaunchArguments {
    fn consume(
        &mut self,
        argument: &OsStr,
        remaining: &mut std::slice::Iter<'_, OsString>,
    ) -> Result<(), String> {
        let text = checked_operand(argument)?;
        if self.literal_paths {
            self.documents.push(argument.into());
            return Ok(());
        }
        self.consume_option(argument, text, remaining)
    }
    fn consume_option(
        &mut self,
        argument: &OsStr,
        text: &str,
        remaining: &mut std::slice::Iter<'_, OsString>,
    ) -> Result<(), String> {
        match text {
            "--" => self.literal_paths = true,
            "--wire-stdio" => self.set_wire_stdio()?,
            "--automation-listen" => {
                let addr = require_next_arg(remaining, argument, "--automation-listen HOST:PORT")?;
                self.set_automation_listen(addr)?;
            }
            "--frames" | "-frames" => {
                self.set_frames(require_next_arg(remaining, argument, "--frames N")?)?;
            }
            _ => self.named_or_path(argument, text)?,
        }
        Ok(())
    }
    fn named_or_path(&mut self, argument: &OsStr, text: &str) -> Result<(), String> {
        if let Some(done) = self.try_equals_option(text) {
            return done;
        }
        // macOS LaunchServices (Finder / Dock / Spotlight) passes `-psn_*` to GUI bundles.
        if cfg!(target_os = "macos") && text.starts_with("-psn_") {
            return Ok(());
        }
        if text.starts_with('-') {
            return Err(format!(
                "head option {argument:?}: expected --frames N, --wire-stdio, --automation-listen ADDR, or -- before a document path"
            ));
        }
        self.documents.push(argument.into());
        Ok(())
    }

    fn try_equals_option(&mut self, text: &str) -> Option<Result<(), String>> {
        if let Some(count) = text
            .strip_prefix("--frames=")
            .or_else(|| text.strip_prefix("-frames="))
        {
            return Some(self.set_frames(OsStr::new(count)));
        }
        text.strip_prefix("--automation-listen=")
            .map(|addr| self.set_automation_listen(OsStr::new(addr)))
    }
    fn set_wire_stdio(&mut self) -> Result<(), String> {
        if self.wire_stdio {
            return Err("head option --wire-stdio: expected at most once".into());
        }
        if self.automation_listen.is_some() {
            return Err(
                "head option --wire-stdio: cannot be combined with --automation-listen".into(),
            );
        }
        self.wire_stdio = true;
        Ok(())
    }
    fn set_automation_listen(&mut self, addr: &OsStr) -> Result<(), String> {
        if self.automation_listen.is_some() {
            return Err("head option --automation-listen: expected at most once".into());
        }
        if self.wire_stdio {
            return Err(
                "head option --automation-listen: cannot be combined with --wire-stdio".into(),
            );
        }
        let text = checked_operand(addr)?;
        self.automation_listen = Some(text.to_owned());
        Ok(())
    }
    fn set_frames(&mut self, count: &OsStr) -> Result<(), String> {
        if self.frames_seen {
            return Err(format!(
                "head frame count {count:?}: expected only one --frames option"
            ));
        }
        self.options.frames = parse_frame_count(count)?;
        self.frames_seen = true;
        Ok(())
    }
    fn into_command(self) -> HeadCommand {
        let (options, documents) = (self.options, self.documents);
        if self.wire_stdio {
            return HeadCommand::WireStdio { documents };
        }
        if let Some(listen) = self.automation_listen {
            return HeadCommand::AutomationWindow {
                options,
                listen,
                documents,
            };
        }
        if documents.is_empty() {
            return HeadCommand::Window(options);
        }
        HeadCommand::OpenDocuments { options, documents }
    }
}
fn require_next_arg<'a>(
    remaining: &mut std::slice::Iter<'a, OsString>,
    argument: &OsStr,
    expected: &str,
) -> Result<&'a OsStr, String> {
    remaining
        .next()
        .map(OsString::as_os_str)
        .ok_or_else(|| format!("head option {argument:?}: expected {expected}"))
}

fn checked_operand(argument: &OsStr) -> Result<&str, String> {
    argument
        .to_str()
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            format!("head operand {argument:?}: expected nonempty UTF-8 text for the document API")
        })
}
fn parse_frame_count(count: &OsStr) -> Result<Option<u64>, String> {
    let value = count
        .to_str()
        .filter(|value| !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit()))
        .and_then(|value| value.parse::<u64>().ok())
        .ok_or_else(|| {
            format!("head frame count {count:?}: expected an unsigned 64-bit decimal integer")
        })?;
    Ok((value != 0).then_some(value))
}
