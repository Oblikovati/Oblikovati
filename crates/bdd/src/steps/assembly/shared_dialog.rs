// SPDX-License-Identifier: GPL-2.0-only
//! Assembly behavior of generic dialog steps whose step text the drawing area also uses
//! ("I choose OK", "I choose Cancel", "I acknowledge the warning/message"). Cucumber binds
//! one function per step text, so the drawing binding delegates here when the active
//! document is not a drawing (#4302).

use super::helpers::{assert_widget_absent, click_last_widget};
use crate::world::BddWorld;

/// Titles of the assembly modals that "I acknowledge the warning/message" closes.
const ASSEMBLY_NOTICE_TITLES: [&str; 2] = [
    // Item Renumber warning in the Bill of Materials (assembly_bom_dialog/modals.rs).
    "Item Renumber Warning",
    // Empty-name message of Create In-Place Component (assembly_in_place_dialog/subdialogs.rs).
    "Create In-Place Component##empty-name",
];

/// Whether the active document is a drawing, so a shared step keeps its drawing behavior.
pub(crate) fn active_document_is_drawing(world: &BddWorld) -> bool {
    crate::steps::shell::active_document_type(world).as_deref() == Some("drawing")
}

/// Acknowledges the open assembly warning or message with its own OK and proves it closed.
pub(crate) fn acknowledge_assembly_notice(world: &mut BddWorld) {
    let title = ASSEMBLY_NOTICE_TITLES
        .into_iter()
        .find(|t| world.find_widget(t).is_ok())
        .unwrap_or_else(|| {
            panic!("expected an open assembly notice, one of {ASSEMBLY_NOTICE_TITLES:?}, got none")
        });
    click_last_widget(world, "OK");
    assert_widget_absent(world, title);
}

/// Presses the top-most `button` (`OK` or `Cancel`) of the open assembly dialog.
pub(crate) fn choose_assembly_dialog_button(world: &mut BddWorld, button: &str) {
    click_last_widget(world, button);
    world.assembly.active_dialog = None;
}
