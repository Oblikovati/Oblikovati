// SPDX-License-Identifier: GPL-2.0-only
#[cfg(target_os = "linux")]
#[allow(dead_code)]
#[path = "../../addin-host/tests/typed_workflow/compiler.rs"]
mod compiler;
#[cfg(target_os = "linux")]
#[allow(dead_code)]
#[path = "owner/files.rs"]
mod files;
#[cfg(target_os = "linux")]
#[allow(dead_code)]
#[path = "../../addin-host/tests/support/resources.rs"]
mod resources;

#[cfg(target_os = "linux")]
mod addin_startup;
#[cfg(target_os = "linux")]
mod advanced_surfacing;
mod advanced_surfacing_bdd_root;
mod advanced_surfacing_cross_platform;
#[cfg(target_os = "linux")]
mod advanced_surfacing_curves;
#[cfg(target_os = "linux")]
mod advanced_surfacing_curves_ext;
#[cfg(target_os = "linux")]
mod advanced_surfacing_eval;
#[cfg(target_os = "linux")]
mod advanced_surfacing_eval_ext1;
#[cfg(target_os = "linux")]
mod advanced_surfacing_eval_ext2;
#[cfg(target_os = "linux")]
mod advanced_surfacing_menu_studio1;
#[cfg(target_os = "linux")]
mod advanced_surfacing_menu_studio2;
#[cfg(target_os = "linux")]
mod advanced_surfacing_menu_ws1;
#[cfg(target_os = "linux")]
mod advanced_surfacing_menu_ws2;
#[cfg(target_os = "linux")]
mod advanced_surfacing_nav_pick;
#[cfg(target_os = "linux")]
mod advanced_surfacing_ops;
#[cfg(target_os = "linux")]
mod advanced_surfacing_parity_gate;
#[cfg(target_os = "linux")]
mod advanced_surfacing_primary;
#[cfg(target_os = "linux")]
mod advanced_surfacing_studio;
#[cfg(target_os = "linux")]
mod advanced_surfacing_subd_mesh;
#[cfg(target_os = "linux")]
mod advanced_surfacing_subd_mesh_ext;
#[cfg(target_os = "linux")]
mod advanced_surfacing_surfaces_ext;
#[cfg(target_os = "linux")]
mod advanced_surfacing_transform;
mod arguments;
#[cfg(target_os = "linux")]
mod history_browser;
#[cfg(target_os = "linux")]
mod native;
#[cfg(target_os = "linux")]
mod piston_frame_perf;
#[cfg(any(target_os = "linux", target_os = "windows"))]
mod rule_panels_native;
#[cfg(target_os = "linux")]
#[allow(unsafe_code)]
mod scripts;
#[cfg(any(target_os = "linux", target_os = "windows"))]
mod scripts_native;
#[cfg(target_os = "linux")]
mod selection_filter;
#[cfg(target_os = "linux")]
mod sketch_drag_frame_perf;
#[cfg(windows)]
mod windows_subsystem;
