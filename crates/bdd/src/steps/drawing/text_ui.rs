// SPDX-License-Identifier: GPL-2.0-only
//! The work of a user with the Format Text window and with the texts on the sheet (#4434).

use super::{helpers::click_menu_item_live, view_ui::middle};
use crate::{a11y::A11yNode, steps::expect, wait::wait_for, world::BddWorld};
use std::time::Duration;

pub(crate) const FORMAT_TEXT: &str = "Format Text";
/// The software display of a computer with other work can need seconds for the frames of the keys.
const SHOW_TIME: Duration = Duration::from_secs(10);

/// Click in the text area and type a text at the cursor.
pub(crate) fn write_text(world: &mut BddWorld, text: &str) {
    focus_text(world);
    let typed = world.type_text(text);
    typed.unwrap_or_else(|cause| panic!("type {text:?} in Format Text: {cause}"));
    text_area_holds(world, text);
}

/// The text area has this text. The ribbon command has the same name, thus the role decides.
pub(crate) fn text_area_holds(world: &BddWorld, text: &str) {
    let mut seen = None;
    let same = wait_for(SHOW_TIME, || {
        let nodes = world.query_widgets().ok()?;
        let area = nodes.iter().find(|n| n.role == "text" && n.name == "Text");
        seen = area.map(|n| n.value.clone());
        (seen.as_deref() == Some(text)).then_some(())
    });
    assert!(same.is_some(), "text area: expected {text:?}, got {seen:?}");
}

/// Give the keyboard to the text area.
pub(crate) fn focus_text(world: &mut BddWorld) {
    expect::panel_open(world, &[FORMAT_TEXT], true);
    let clicked = world.click_widget_with_role("Text", "text");
    clicked.unwrap_or_else(|cause| panic!("text area of Format Text: {cause}"));
}

/// The pieces of text with a style, in the window (`true`) or on the sheet (`false`).
fn styled_texts(world: &BddWorld, in_window: bool) -> Vec<A11yNode> {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let frame = nodes
        .iter()
        .find(|n| n.role == "dialog" && n.name == FORMAT_TEXT);
    let frame = frame.and_then(|n| n.bounds);
    let inside = |node: &A11yNode| {
        let Some(([x, y, width, height], [cx, cy])) = frame.zip(node.center()) else {
            return false;
        };
        (x..x + width).contains(&cx) && (y..y + height).contains(&cy)
    };
    let texts = nodes
        .iter()
        .filter(|n| n.role == "label" && !n.value.is_empty());
    texts.filter(|n| inside(n) == in_window).cloned().collect()
}

fn wait_for_text(world: &BddWorld, in_window: bool, text: &str, style: &str) -> [i16; 4] {
    let mut seen = Vec::new();
    let found = wait_for(SHOW_TIME, || {
        seen = styled_texts(world, in_window);
        let same = |n: &&A11yNode| n.name == text && n.value == style;
        seen.iter().find(same)?.bounds
    });
    let place = ["the sheet", FORMAT_TEXT][usize::from(in_window)];
    found.unwrap_or_else(|| {
        let seen: Vec<_> = seen.iter().map(|n| (&n.name, &n.value)).collect();
        panic!("{text:?} in {style} letters: expected it on {place}, got {seen:?}")
    })
}

/// The place of a text on the sheet: left, top, width, height.
pub(crate) fn text_on_sheet(world: &BddWorld, text: &str, style: &str) -> [i16; 4] {
    wait_for_text(world, false, text, style)
}

/// The window shows a piece of the text with this style.
pub(crate) fn text_in_window(world: &BddWorld, text: &str, style: &str) {
    wait_for_text(world, true, text, style);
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
