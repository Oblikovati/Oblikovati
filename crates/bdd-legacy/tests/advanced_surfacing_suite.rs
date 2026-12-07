// SPDX-License-Identifier: GPL-2.0-only
//! Compiled legacy white-box advanced-surfacing Cucumber BDD suites pending migration
//! into `crates/bdd` (#4298).

#[cfg(any(target_os = "linux", target_os = "windows"))]
use oblikovati_head::test_memory_files as files;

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
#[cfg(any(target_os = "linux", target_os = "windows"))]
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
