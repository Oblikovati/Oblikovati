// SPDX-License-Identifier: GPL-2.0-only
//! The wheel in a property panel that is longer than its window (#4432).

use crate::{a11y::A11yNode, wait::wait_for, world::BddWorld};
use std::time::Duration;

/// Turn the mouse wheel over the open panel until it shows the control `name`: a panel with many
/// fields is longer than its window. Without that control the next step tells what is missing.
///
/// # Example
/// `panel::reveal(world, "Member Angle")`
pub(super) fn reveal(world: &mut BddWorld, name: &str) {
    // A field that the last input adds can be late, and a wheel turn would move the next click.
    const LATE_FIELD: Duration = Duration::from_secs(3);
    if wait_for(LATE_FIELD, || is_shown(world, name)).is_some() {
        return;
    }
    // The way down first, and then the full way back up.
    let _found = scroll_to(world, name, -2) || scroll_to(world, name, 2);
}

fn is_shown(world: &BddWorld, name: &str) -> Option<()> {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let shown = |node: &A11yNode| node.name == name && node.center().is_some();
    nodes.iter().any(shown).then_some(())
}

/// Turn the wheel in one direction until the panel shows `name` or does not move more.
fn scroll_to(world: &mut BddWorld, name: &str, notches: i16) -> bool {
    // The preview can delay a frame. The next turn waits for the result of the last one, because
    // late turns together move the panel away from the control that a step found.
    const ONE_TURN: Duration = Duration::from_secs(10);
    const LONGEST_PANEL: usize = 20;
    for _ in 0..LONGEST_PANEL {
        let before = panel_content(world);
        let Some(([left, top, _, height], _)) = before else {
            return false;
        };
        let place = [left + 20, top + height / 2];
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
type PanelContent = ([i16; 4], Vec<(String, [i16; 4])>);

fn panel_content(world: &BddWorld) -> Option<PanelContent> {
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
