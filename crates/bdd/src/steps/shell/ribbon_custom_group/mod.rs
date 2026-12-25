// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber step modules for ribbon customization, appearance, keyboard navigation, and refinements (#4307).

mod appearance_01;
mod appearance_02;
mod appearance_03;
mod common;
mod customize;
mod diagnostic_runner;
mod keynav_01;
mod keynav_02;
mod refinements;

pub(crate) use customize::add_user_command;
