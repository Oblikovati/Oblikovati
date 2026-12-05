// SPDX-License-Identifier: GPL-2.0-only
//! Command-line argument parsing for the `oblikovati` desktop binary.

use std::{ffi::OsString, path::PathBuf};

/// Parsed startup options for the desktop composition root.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HeadOptions {
    pub open_path: Option<PathBuf>,
    pub capture_png_path: Option<PathBuf>,
    pub headless: bool,
    pub width: u32,
    pub height: u32,
}

/// Top-level command mode for `oblikovati`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HeadCommand {
    Run(HeadOptions),
    Help,
    Version,
}

/// Parse OS arguments into a typed `HeadCommand`.
pub fn parse_arguments(args: &[OsString]) -> Result<HeadCommand, String> {
    let mut opts = HeadOptions {
        width: 1280,
        height: 720,
        ..HeadOptions::default()
    };
    let mut i = 0usize;
    while i < args.len() {
        let arg = args[i].to_str().unwrap_or("");
        match arg {
            "-h" | "--help" | "help" => return Ok(HeadCommand::Help),
            "-V" | "--version" | "version" => return Ok(HeadCommand::Version),
            "--headless" => opts.headless = true,
            "--open" => {
                i += 1;
                let path = args.get(i).ok_or("--open: expected a file path")?;
                opts.open_path = Some(PathBuf::from(path));
            }
            "--capture" => {
                i += 1;
                let path = args
                    .get(i)
                    .ok_or("--capture: expected an output PNG path")?;
                opts.capture_png_path = Some(PathBuf::from(path));
            }
            "--width" => {
                i += 1;
                let raw = args
                    .get(i)
                    .and_then(|s| s.to_str())
                    .ok_or("--width: expected integer pixels")?;
                opts.width = raw
                    .parse::<u32>()
                    .map_err(|e| format!("--width {raw:?}: {e}"))?;
            }
            "--height" => {
                i += 1;
                let raw = args
                    .get(i)
                    .and_then(|s| s.to_str())
                    .ok_or("--height: expected integer pixels")?;
                opts.height = raw
                    .parse::<u32>()
                    .map_err(|e| format!("--height {raw:?}: {e}"))?;
            }
            other if other.starts_with('-') => {
                return Err(format!("oblikovati: unknown flag {other:?}"));
            }
            _ => {
                opts.open_path = Some(PathBuf::from(&args[i]));
            }
        }
        i += 1;
    }
    Ok(HeadCommand::Run(opts))
}
