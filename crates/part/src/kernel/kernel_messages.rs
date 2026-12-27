// SPDX-License-Identifier: GPL-2.0-only
//! What the kernel prints. Its own default writes each note, such as the statistics of a file
//! transfer, to the standard output, where the command line tool gives its results (#4392).
use martensite_tkdestep::stepcaf_control::STEPCAFControlController;
use martensite_tkernel::message::{Gravity, Message, PrinterOStream};
use std::{
    io,
    sync::{Arc, Once, OnceLock},
};

/// Send warnings and failures of the kernel to the error output, and drop its notes.
/// Example: `report_only_warnings()` before a file transfer.
pub(super) fn report_only_warnings() {
    static DONE: Once = Once::new();
    DONE.call_once(|| {
        let printer = PrinterOStream::with_writer(Box::new(io::stderr()), false, Gravity::Warning);
        *Message::default_messenger().printers_mut() = vec![Arc::new(printer)];
    });
}

/// Prepare the kernel for a STEP file, one time in the process.
///
/// The writer with names and colors and the reader use one entry of the kernel for STEP. The first
/// one stays in it, and the writer cannot use the entry of the reader (#4461).
/// Example: `prepare_step_transfer()?` before the first reader or writer.
pub(super) fn prepare_step_transfer() -> Result<(), String> {
    static DONE: OnceLock<Result<(), String>> = OnceLock::new();
    let prepare = || {
        report_only_warnings();
        let step = STEPCAFControlController::init();
        step.map(drop)
            .map_err(|cause| format!("STEP preparation: {cause}"))
    };
    DONE.get_or_init(prepare).clone()
}

#[cfg(test)]
#[path = "kernel_messages_tests.rs"]
mod tests;
