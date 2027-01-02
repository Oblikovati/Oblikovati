// SPDX-License-Identifier: GPL-2.0-only
//! The wheel in a property panel that is longer than its window (#4432).

use crate::a11y::A11yNode;
use crate::wait::wait_for;
use crate::world::BddWorld;
use std::time::Duration;

/// Turn the mouse wheel over the open panel until it shows the control `name`: a panel with many
/// fields is longer than its window. Without that control the next step tells what is missing.
///
/// # Example
/// `panel::reveal(world, "Member Angle")`
pub fn reveal(world: &mut BddWorld, name: &str) {
    // A field that the last input adds can be late, and a wheel turn would move the next click.
    const LATE_FIELD: Duration = Duration::from_secs(3);
    if wait_for(LATE_FIELD, || is_shown(world, name)).is_some() {
        return;
    }
    // The way down first; if the control is already visible at the bottom, keep it there rather
    // than scrolling all the way back up.
    if scroll_to(world, name, -2) || is_present(world, name) {
        return;
    }
    let _found = scroll_to(world, name, 2);
}

pub fn is_present(world: &BddWorld, name: &str) -> bool {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    nodes
        .iter()
        .any(|node| node.name == name && node.role != "label" && node.center().is_some())
}

pub fn is_shown(world: &BddWorld, name: &str) -> Option<()> {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let dialog = nodes
        .iter()
        .find(|node| node.role == "dialog")
        .and_then(|n| n.bounds);
    let is_footer = matches!(name, "OK" | "Apply" | "Cancel");
    let shown = |node: &A11yNode| {
        if node.name != name || node.role == "label" {
            return false;
        }
        let Some([cx, cy]) = node.center() else {
            return false;
        };
        if is_footer {
            return true;
        }
        match dialog {
            Some([left, top, width, height])
                if height > 120 && (left..left + width).contains(&cx) =>
            {
                cy <= top + height - 44
            }
            _ => true,
        }
    };
    nodes.iter().any(shown).then_some(())
}

/// Turn the wheel in one direction until the panel shows `name` or does not move more.
pub fn scroll_to(world: &mut BddWorld, name: &str, notches: i16) -> bool {
    // The preview can delay a frame. The next turn waits for the result of the last one, because
    // late turns together move the panel away from the control that a step found.
    const ONE_TURN: Duration = Duration::from_secs(10);
    const LONGEST_PANEL: usize = 20;
    for _ in 0..LONGEST_PANEL {
        let before = panel_content(world);
        let Some(([left, top, width, height], _)) = before else {
            return false;
        };
        let place = [left + width / 2, top + height / 2];
        let turned = world.scroll_at(place[0], place[1], notches);
        turned.expect("turn the wheel");
        let has_moved = || (panel_content(world) != before).then_some(());
        if wait_for(ONE_TURN, has_moved).is_none() {
            return false;
        }
        if is_shown(world, name).is_some() {
            return true;
        }
    }
    false
}

/// The place of the open panel, and the names and the places of the controls in it.
pub type PanelContent = ([i16; 4], Vec<(String, [i16; 4])>);

pub fn panel_content(world: &BddWorld) -> Option<PanelContent> {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let panel = nodes.iter().find(|node| node.role == "dialog")?.bounds?;
    let [left, top, width, height] = panel;
    let is_inside =
        |[x, y, ..]: &[i16; 4]| (left..left + width).contains(x) && (top..top + height).contains(y);
    let placed = nodes.iter().filter_map(|node| {
        let bounds = node.bounds.filter(is_inside)?;
        Some((node.name.clone(), bounds))
    });
    Some((panel, placed.collect()))
}
