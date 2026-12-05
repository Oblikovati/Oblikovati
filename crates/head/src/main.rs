// SPDX-License-Identifier: GPL-2.0-only
//! Thin binary entry point for the `oblikovati` desktop application.

use oblikovati_head::{DesktopHost, HeadCommand, parse_arguments};
use oblikovati_storage::NativeDocumentFiles;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args == [std::ffi::OsString::from(oblikovati_script::WORKER_ARGUMENT)] {
        return match oblikovati_script::worker_stdio() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("{e}");
                ExitCode::FAILURE
            }
        };
    }
    match parse_arguments(&args) {
        Ok(HeadCommand::Help) => {
            println!(
                "oblikovati [--open <path>] [--capture <out.png>] [--headless] [--width N] [--height N]"
            );
            ExitCode::SUCCESS
        }
        Ok(HeadCommand::Version) => {
            println!("oblikovati {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Ok(HeadCommand::Run(opts)) => {
            let host = DesktopHost::default();
            if let Some(path) = opts.open_path.as_deref()
                && let Err(e) = host
                    .workspace_host()
                    .workspace_mut()
                    .open_package(&mut NativeDocumentFiles, path)
            {
                eprintln!("open {}: {e}", path.display());
                return ExitCode::FAILURE;
            }
            let _frame = host.step_frame(None);
            if let Some(out) = opts.capture_png_path.as_deref() {
                match host.capture_viewport_png(opts.width, opts.height) {
                    Ok(bytes) => {
                        if let Err(e) = std::fs::write(out, bytes) {
                            eprintln!("capture write {}: {e}", out.display());
                            return ExitCode::FAILURE;
                        }
                    }
                    Err(e) => {
                        eprintln!("capture: {e}");
                        return ExitCode::FAILURE;
                    }
                }
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
