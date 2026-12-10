// SPDX-License-Identifier: GPL-2.0-only
//! Format Rust panic records for browser `console.error` diagnostics on WebAssembly.

use std::panic::PanicHookInfo;

/// Format a `PanicHookInfo` record with source location and payload message.
/// Example: `let msg = format_panic_hook_info(info);`.
pub fn format_panic_hook_info(info: &PanicHookInfo<'_>) -> String {
    let payload = extract_panic_payload(info);
    match info.location() {
        Some(loc) => format_panic_message(Some((loc.file(), loc.line(), loc.column())), &payload),
        None => format_panic_message(None, &payload),
    }
}

/// Format an extracted panic location and payload into a single diagnostic line.
/// Example: `let msg = format_panic_message(Some(("src/lib.rs", 10, 5)), "boom");`.
pub fn format_panic_message(location: Option<(&str, u32, u32)>, payload: &str) -> String {
    match location {
        Some((file, line, col)) => {
            format!("oblikovati-web panic at {file}:{line}:{col}: {payload}")
        }
        None => format!("oblikovati-web panic: {payload}"),
    }
}

fn extract_panic_payload(info: &PanicHookInfo<'_>) -> String {
    if let Some(text) = info.payload().downcast_ref::<&str>() {
        return (*text).to_owned();
    }
    if let Some(text) = info.payload().downcast_ref::<String>() {
        return text.clone();
    }
    info.to_string()
}

#[cfg(test)]
mod tests {
    use super::format_panic_message;

    #[test]
    fn format_panic_message_includes_file_line_col_when_present() {
        let formatted = format_panic_message(
            Some(("crates/head/src/web_host.rs", 83, 17)),
            "time not implemented on this platform",
        );
        assert_eq!(
            formatted,
            "oblikovati-web panic at crates/head/src/web_host.rs:83:17: time not implemented on this platform"
        );
    }

    #[test]
    fn format_panic_message_handles_missing_location() {
        let formatted = format_panic_message(None, "unexpected state");
        assert_eq!(formatted, "oblikovati-web panic: unexpected state");
    }

    #[test]
    fn panic_hook_captures_real_str_and_string_panics() {
        let captured = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let sink = captured.clone();
        let prev = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            sink.lock()
                .unwrap()
                .push(super::format_panic_hook_info(info));
        }));
        let _ = std::panic::catch_unwind(|| panic!("static payload"));
        let _ = std::panic::catch_unwind(|| panic!("formatted {}", 42));
        std::panic::set_hook(prev);
        let logs = captured.lock().unwrap();
        assert_eq!(logs.len(), 2);
        assert!(logs[0].contains("panic_report.rs:") && logs[0].ends_with(": static payload"));
        assert!(logs[1].contains("panic_report.rs:") && logs[1].ends_with(": formatted 42"));
    }
}
