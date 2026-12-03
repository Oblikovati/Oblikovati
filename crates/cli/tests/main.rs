// SPDX-License-Identifier: GPL-2.0-only
#[cfg(target_os = "linux")]
#[allow(dead_code)]
#[path = "support/drawing_fixture.rs"]
mod drawing_fixture;
#[allow(dead_code)]
#[path = "new_command/fake.rs"]
mod fake;

mod commands;
mod document_commands;
mod native_cli;
#[cfg(target_os = "linux")]
mod native_documents;
#[cfg(target_os = "linux")]
mod native_new;
#[cfg(target_os = "linux")]
mod native_scripts;
mod new_command;
#[cfg(any(target_os = "linux", target_os = "windows"))]
mod script_command;
