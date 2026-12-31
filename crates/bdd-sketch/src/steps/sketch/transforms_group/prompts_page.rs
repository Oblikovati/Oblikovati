// SPDX-License-Identifier: GPL-2.0-only
//! The list Prompts in the Application Options, where the user restores a suppressed question
//! (#4430).

use super::super::shared::{click_ui, open_ribbon_tool};
use super::done_button;
use crate::steps::expect;
use crate::world::BddWorld;
use oblikovati_bdd_core::steps::part::panel_scroll::reveal;

const OPTIONS: &str = "Application Options";
const SEARCH: &str = "Search";
const NEXT_SESSION: &str = "Next Session";
const ALWAYS: &str = "Always Prompt";
const THIS_SESSION: &str = "Do not show this message again this session";
/// A question page of a sketch command does not permit these choices.
const GRAY: [&str; 2] = [
    "Prompt only once per operation",
    "Do not show this message again ever",
];
/// A prompt that the search text does not match.
const OTHER: &str = "Save changes at close";
const QUESTION: &str = "Relax dimensions in Scale and Stretch";
const KEYSYM_ALT_L: u32 = 0xffe9;
const KEYSYM_F4: u32 = 0xffc1;

/// Open the options from the ribbon at the list Prompts.
///
/// # Example
/// `prompts_page::open(world)`
pub(super) fn open(world: &mut BddWorld) {
    open_ribbon_tool(world, "Tools", OPTIONS);
    expect::panel_open(world, &[OPTIONS], true);
    let page = world.click_widget_with_role("General", "tab");
    page.expect("the page General of Application Options");
    reveal(world, SEARCH);
    expect::text_shown(world, &[OTHER]);
}

/// Type the three letters one after the other; the list keeps only the questions that match.
///
/// # Example
/// `prompts_page::search_rel(world)`
pub(super) fn search_rel(world: &mut BddWorld) {
    click_ui(world, SEARCH);
    for letter in ["r", "e", "l"] {
        world.type_text(letter).expect("type into the search");
    }
    expect::field_value(world, SEARCH, "rel");
    expect::text_absent(world, &[OTHER]);
    expect::text_shown(world, &[QUESTION]);
}

/// The question answers No, and comes back in the next session.
///
/// # Example
/// `prompts_page::is_suppressed(world)`
pub(super) fn is_suppressed(world: &BddWorld) {
    expect::text_shown(world, &[QUESTION, "No", NEXT_SESSION]);
}

/// Right-click the cell of the suppressed question in the column Prompt.
///
/// # Example
/// `prompts_page::open_menu(world)`
pub(super) fn open_menu(world: &mut BddWorld) {
    let cell = world.right_click_widget(NEXT_SESSION);
    cell.unwrap_or_else(|cause| panic!("right-click {NEXT_SESSION:?}: {cause}"));
    expect::menu_open(world, true);
}

/// The menu permits two choices, and the other two are gray.
///
/// # Example
/// `prompts_page::menu_permits_two(world)`
pub(super) fn menu_permits_two(world: &BddWorld) {
    expect::widget_enabled(world, &[ALWAYS, THIS_SESSION], true);
    expect::widget_enabled(world, &GRAY, false);
}

/// Choose Always Prompt in the open menu; the cell shows it.
///
/// # Example
/// `prompts_page::choose_always(world)`
pub(super) fn choose_always(world: &mut BddWorld) {
    click_ui(world, ALWAYS);
    expect::menu_open(world, false);
    expect::text_shown(world, &[ALWAYS]);
    expect::text_absent(world, &[NEXT_SESSION]);
}

/// Click Apply, and then Close, which the button Cancel becomes.
///
/// # Example
/// `prompts_page::apply_and_close(world)`
pub(super) fn apply_and_close(world: &mut BddWorld) {
    click_ui(world, "Apply");
    is_applied(world);
    done_button::close_with(world, OPTIONS, "Close");
}

/// The options have no open change.
///
/// # Example
/// `prompts_page::is_applied(world)`
pub(super) fn is_applied(world: &BddWorld) {
    done_button::is_offered(world, OPTIONS, "Close");
    expect::widget_enabled(world, &["Apply"], false);
}

/// Press Alt+A for Apply.
///
/// # Example
/// `prompts_page::apply_with_key(world)`
pub(super) fn apply_with_key(world: &mut BddWorld) {
    let pressed = world.key_combo(&[KEYSYM_ALT_L], u32::from(b'a'));
    pressed.expect("press Alt+A");
}

/// Press Alt+F4, which closes the options and not the application.
///
/// # Example
/// `prompts_page::close_with_key(world)`
pub(super) fn close_with_key(world: &mut BddWorld) {
    let pressed = world.key_combo(&[KEYSYM_ALT_L], KEYSYM_F4);
    pressed.expect("press Alt+F4");
    expect::panel_open(world, &[OPTIONS], false);
}
