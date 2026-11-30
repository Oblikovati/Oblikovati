// SPDX-License-Identifier: GPL-2.0-only
//! The desktop executable on Windows is a GUI-subsystem program, so launching it opens no terminal.
#![cfg(windows)]

const IMAGE_SUBSYSTEM_WINDOWS_GUI: u16 = 2;

fn subsystem(image: &[u8]) -> u16 {
    let pe_offset = u32::from_le_bytes(image[0x3c..0x40].try_into().unwrap()) as usize;
    assert_eq!(
        &image[pe_offset..pe_offset + 4],
        b"PE\0\0",
        "expected a PE image"
    );
    // The optional header follows the 20-byte COFF header; Subsystem sits 68 bytes into it
    // for both PE32 and PE32+.
    let field = pe_offset + 4 + 20 + 68;
    u16::from_le_bytes(image[field..field + 2].try_into().unwrap())
}
#[test]
fn desktop_executable_uses_the_windows_gui_subsystem() {
    let image = std::fs::read(env!("CARGO_BIN_EXE_oblikovati")).unwrap();
    assert_eq!(
        subsystem(&image),
        IMAGE_SUBSYSTEM_WINDOWS_GUI,
        "oblikovati.exe must not be a console-subsystem executable"
    );
}
