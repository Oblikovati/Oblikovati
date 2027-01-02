// SPDX-License-Identifier: GPL-2.0-only
//! The work of a user with the Format Text window and with the texts on the sheet (#4434).

use super::{helpers::click_menu_item_live, view_ui::middle};
use crate::world::BddWorld;
pub(crate) use oblikovati_bdd_core::steps::drawing::text_ui::{
    FORMAT_TEXT, focus_text, text_area_holds, text_in_window, wait_for_text, write_text,
};

/// The place of a text on the sheet: left, top, width, height.
pub(crate) fn text_on_sheet(world: &BddWorld, text: &str, style: &str) -> [i16; 4] {
    wait_for_text(world, false, text, style)
}

/// Open the menu of a text of the sheet.
pub(crate) fn right_click_text(world: &mut BddWorld, text: &str) {
    let at = middle(text_on_sheet(world, text, "regular"));
    let clicked = world.right_click_at(at);
    clicked.unwrap_or_else(|cause| panic!("right-click {text:?} at {at:?}: {cause}"));
}

pub(crate) fn choose_in_text_menu(world: &mut BddWorld, text: &str, command: &str) {
    right_click_text(world, text);
    click_menu_item_live(world, command);
}
