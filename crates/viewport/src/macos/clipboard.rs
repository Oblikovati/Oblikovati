// SPDX-License-Identifier: GPL-2.0-only
//! macOS UTF-8 text clipboard backed by `NSPasteboard::generalPasteboard()`.
use crate::ViewportClipboard;
use objc2_app_kit::{NSPasteboard, NSPasteboardTypeString};
use objc2_foundation::NSString;

const LIMIT: usize = 1024 * 1024;

/// macOS general pasteboard text clipboard bounded to 1 MiB.
#[derive(Clone, Copy, Debug, Default)]
pub struct MacosClipboard;

impl ViewportClipboard for MacosClipboard {
    fn read_text(&self) -> Result<Option<String>, String> {
        let pasteboard = NSPasteboard::generalPasteboard();
        // SAFETY: NSPasteboardTypeString is an immutable AppKit constant string.
        let string_type = unsafe { NSPasteboardTypeString };
        let Some(ns_text) = pasteboard.stringForType(string_type) else {
            return Ok(None);
        };
        let text = ns_text.to_string().replace("\r\n", "\n");
        if text.len() > LIMIT {
            return Err(format!(
                "macOS clipboard text {} bytes: expected at most {LIMIT}",
                text.len()
            ));
        }
        Ok(Some(text))
    }

    fn write_text(&self, text: &str) -> Result<(), String> {
        if text.len() > LIMIT || text.contains('\0') {
            return Err(format!(
                "macOS clipboard text {} bytes: expected at most {LIMIT} and no embedded NUL",
                text.len()
            ));
        }
        let pasteboard = NSPasteboard::generalPasteboard();
        pasteboard.clearContents();
        let ns_text = NSString::from_str(text);
        // SAFETY: NSPasteboardTypeString is an immutable AppKit constant string.
        let string_type = unsafe { NSPasteboardTypeString };
        if !pasteboard.setString_forType(&ns_text, string_type) {
            return Err("publish macOS clipboard text: NSPasteboard refused string payload".into());
        }
        Ok(())
    }
}
