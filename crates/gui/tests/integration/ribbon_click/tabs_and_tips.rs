// SPDX-License-Identifier: GPL-2.0-only
//! The tab in front stays when the ribbon moves, and the key tips have a name (#4429, #4404).

use super::command_menu::{part_ribbon, press, widget};
use super::*;

const AREA: &str = "Modify additional commands";

fn dock(engine: &mut GuiFrameEngine, request: &mut GuiFrameRequest, tab: &str, side: &str) {
    press(engine, request, tab, GuiPointerButton::Right);
    for row in ["Docking Positions", side] {
        press(engine, request, row, GuiPointerButton::Left);
    }
}

#[test]
fn the_tab_in_front_at_a_side_stays_in_front_at_the_top() {
    let (mut engine, mut request) = part_ribbon();
    dock(&mut engine, &mut request, "3D Model", "Left");
    press(&mut engine, &mut request, "Tools", GuiPointerButton::Left);
    dock(&mut engine, &mut request, "Tools", "Top");
    let tab = widget(&mut engine, &mut request, "Tools").expect("Tools tab");
    assert_eq!(tab.checked, Some(true));
}

#[test]
fn a_command_of_the_ribbon_leaves_the_additional_commands_open() {
    let (mut engine, mut request) = part_ribbon();
    let more = "More Modify commands";
    press(&mut engine, &mut request, more, GuiPointerButton::Left);
    press(&mut engine, &mut request, "Shell", GuiPointerButton::Left);
    assert!(widget(&mut engine, &mut request, AREA).is_some());
}

#[test]
fn each_key_tip_has_a_name() {
    let (mut engine, mut request) = part_ribbon();
    settle_ribbon(&mut engine, &mut request);
    for (key, tip) in [(GuiKey::LeftAlt, "Key tip M"), (GuiKey::M, "Key tip Y")] {
        for pressed in [true, false] {
            request.events = vec![GuiInputEvent::Key { key, pressed }];
            engine.frame(&request).unwrap();
        }
        request.events.clear();
        assert!(widget(&mut engine, &mut request, tip).is_some(), "{tip}");
    }
}
