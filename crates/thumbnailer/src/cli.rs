// SPDX-License-Identifier: GPL-2.0-only
//! Argument parsing and exit-code dispatch for the standalone `oblikovati-thumbnailer` binary.
#![forbid(unsafe_code)]

use crate::render::render_file_to_png;
use std::path::PathBuf;

/// Parsed CLI invocation: `oblikovati-thumbnailer --size <px> <input> <output.png>`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CliArgs {
    pub size: u32,
    pub input: PathBuf,
    pub output: PathBuf,
}

/// Parse CLI arguments without touching global process state.
pub fn parse_cli_args(args: &[String]) -> Result<CliArgs, String> {
    if args.len() != 4 || args[0] != "--size" {
        return Err(format!(
            "args {args:?}: expected `--size <px> <input_path> <output_png_path>`"
        ));
    }
    let size = args[1]
        .parse::<u32>()
        .map_err(|e| format!("--size {:?}: expected positive integer: {e}", args[1]))?;
    Ok(CliArgs {
        size,
        input: PathBuf::from(&args[2]),
        output: PathBuf::from(&args[3]),
    })
}

/// Execute the thumbnailer CLI and return a POSIX exit code (`0` written, `2` no preview, `1` error).
pub fn run_cli(args: &[String]) -> i32 {
    let parsed = match parse_cli_args(args) {
        Ok(p) => p,
        Err(err) => {
            eprintln!("oblikovati-thumbnailer: {err}");
            return 1;
        }
    };
    match render_file_to_png(&parsed.input, &parsed.output, parsed.size) {
        Ok(true) => 0,
        Ok(false) => 2,
        Err(err) => {
            eprintln!("oblikovati-thumbnailer: {err}");
            1
        }
    }
}
