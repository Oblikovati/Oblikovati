// SPDX-License-Identifier: GPL-2.0-only
//! What the kernel prints. Its own default writes each note, such as the statistics of a file
//! transfer, to the standard output, where the command line tool gives its results (#4392).
use martensite_tkernel::message::{Gravity, Message, PrinterOStream};
use std::{io, sync::Arc, sync::Once};

/// Send warnings and failures of the kernel to the error output, and drop its notes.
/// Example: `report_only_warnings()` before a file transfer.
pub(super) fn report_only_warnings() {
    static DONE: Once = Once::new();
    DONE.call_once(|| {
        let printer = PrinterOStream::with_writer(Box::new(io::stderr()), false, Gravity::Warning);
        *Message::default_messenger().printers_mut() = vec![Arc::new(printer)];
    });
}

#[cfg(test)]
#[path = "kernel_messages_tests.rs"]
mod tests;
