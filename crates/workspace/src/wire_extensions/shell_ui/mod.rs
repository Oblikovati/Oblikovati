// SPDX-License-Identifier: GPL-2.0-only
//! Headless wire state for shell UI messaging, surfaces, options, keymaps, marking menus,
//! browser panes, scene gizmos, UI commands, host services, ribbon, and themes (#4308).

pub(crate) mod browser_panes;
pub(crate) mod commands_list;
pub(crate) mod host_services;
pub(crate) mod keymap;
pub(crate) mod marking_menu;
pub(crate) mod messaging;
pub(crate) mod options_ext;
pub(crate) mod parallel_envs;
pub(crate) mod ribbon;
pub(crate) mod scene_gizmos;
pub(crate) mod surfaces;
mod surfaces_ext;
pub(crate) mod themes;
pub(crate) mod ui_commands;
