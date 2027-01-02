// SPDX-License-Identifier: GPL-2.0-only
#[cfg(target_os = "linux")]
#[allow(dead_code)]
#[path = "../../addin-host/tests/common/workflow_compiler/mod.rs"]
mod workflow_compiler;
#[cfg(target_os = "linux")]
use workflow_compiler as compiler;

#[cfg(target_os = "linux")]
mod addin_startup;
#[cfg(target_os = "linux")]
mod app_command;
mod arguments;
#[cfg(target_os = "linux")]
mod automation;
#[cfg(target_os = "linux")]
mod native;
#[cfg(target_os = "linux")]
mod scan;
mod script_run;
#[cfg(windows)]
mod windows_subsystem;
