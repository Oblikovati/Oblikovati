// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the ribbon: their lists, their additional commands, and the place of the ribbon.

mod actions;
mod checks;
mod claims;
mod drive;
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
