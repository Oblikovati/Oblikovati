// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the ribbon: their lists, their additional commands, and the place of the ribbon.

mod actions;
mod appearance_menu;
mod appearance_titles;
mod checks;
mod claims;
mod display_actions;
mod display_checks;
mod display_given;
mod display_model;
mod display_states;
mod display_then;
mod display_window;
mod docked_groups;
mod docked_shell;
mod docking;
mod drive;
mod expansion_actions;
mod expansion_checks;
mod expansion_extras;
mod expansion_given;
mod expansion_keys;
mod expansion_sketch;
mod expansion_states;
mod expansion_then;
mod phrases;
mod setup;
mod specials;
mod view;
mod visibility_given;
mod visibility_then;
mod words;

pub(crate) use appearance_menu::choose_appearance;
pub(crate) use drive::{click_free_space, face_of_block};

pub(crate) fn ensure_full_ribbon(world: &mut crate::world::BddWorld, tab: &'static str) {
    setup::establish_claims(
        world,
        vec![
            claims::Claim::Part,
            claims::Claim::Dock(claims::Dock::Top),
            claims::Claim::Tab(tab, true),
            claims::Claim::Display(claims::Display::Full),
        ],
    );
}

#[cfg(test)]
#[path = "claims_tests.rs"]
mod tests;
