// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the ribbon: their lists, their additional commands, and the place of the ribbon.

mod actions;
mod checks;
mod claims;
mod display_actions;
mod display_checks;
mod display_given;
mod display_then;
mod docked_groups;
mod docked_shell;
mod docking;
mod drive;
mod expansion_actions;
mod expansion_checks;
mod expansion_given;
mod expansion_states;
mod expansion_then;
mod phrases;
mod setup;
mod specials;
mod view;
mod visibility_given;
mod visibility_then;
mod words;

pub(crate) use drive::click_free_space;

#[cfg(test)]
#[path = "claims_tests.rs"]
mod tests;
