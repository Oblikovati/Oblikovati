// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn a_note_of_the_kernel_goes_to_no_printer() {
    report_only_warnings();
    let printers = Message::default_messenger().printers();
    assert_eq!(printers.len(), 1);
    assert_eq!(printers[0].trace_level(), Gravity::Warning);
}
