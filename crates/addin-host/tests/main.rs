// SPDX-License-Identifier: GPL-2.0-only
#[cfg(target_os = "linux")]
#[allow(dead_code)]
#[path = "support/compiler.rs"]
mod compiler;
#[cfg(target_os = "linux")]
#[allow(dead_code)]
#[path = "support/isolation.rs"]
mod isolation;
#[cfg(target_os = "linux")]
#[allow(dead_code)]
#[path = "support/resources.rs"]
mod resources;
#[cfg(target_os = "linux")]
#[allow(dead_code)]
#[path = "typed_workflow/compiler.rs"]
mod workflow_compiler;

#[cfg(target_os = "linux")]
#[allow(unsafe_code)]
mod callbacks;
mod compatibility;
#[cfg(target_os = "linux")]
#[allow(unsafe_code)]
mod lifecycle;
#[cfg(target_os = "linux")]
#[allow(unsafe_code)]
mod native_probe;
#[cfg(target_os = "linux")]
#[allow(unsafe_code)]
mod native_runtime;
#[cfg(target_os = "linux")]
#[allow(unsafe_code)]
mod registry;
#[cfg(target_os = "linux")]
#[allow(unsafe_code)]
mod typed_workflow;
