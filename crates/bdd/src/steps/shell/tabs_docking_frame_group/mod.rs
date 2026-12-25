// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell steps for document tabs, home/recent, docking, QAT, and main window frame (#4307).

mod docking_system_01;
mod docking_system_02;
mod docking_system_03;
mod docking_system_04;
mod document_tabs_01;
mod document_tabs_02;
mod document_tabs_03;
mod document_tabs_04;
mod document_tabs_05;
mod document_tabs_06;
mod document_tabs_07;
mod document_tabs_08;
mod document_tabs_09;
mod document_tabs_10;
mod home_recent_01;
mod home_recent_02;
mod home_recent_03;
mod home_recent_04;
mod home_recent_05;
mod home_recent_06;
mod home_recent_07;
mod home_recent_08;
mod home_recent_09;
mod home_recent_10;
mod main_window_frame_01;
mod main_window_frame_02;
mod main_window_frame_03;
mod ops;
mod quick_access_toolbar_01;
mod quick_access_toolbar_02;
mod quick_access_toolbar_03;
mod quick_access_toolbar_04;
mod tab_close_steps;
mod tab_driver;
mod tab_home_steps;
mod tab_menu_steps;
mod tab_order_steps;
mod tab_overflow_steps;
mod tab_preview_steps;
mod tab_second_window_steps;
mod tab_sketch_steps;
mod tab_switch_steps;
mod tab_window_steps;

pub(super) use tab_sketch_steps::{
    assert_sketch_environment, assert_sketch_unchanged, edit_sketch,
};
