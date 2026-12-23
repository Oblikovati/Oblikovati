// SPDX-License-Identifier: GPL-2.0-only
#[cfg(target_os = "linux")]
use oblikovati_addin_host::test_workflow_compiler as compiler;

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
