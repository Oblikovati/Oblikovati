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
    // The way down first; if the control is already visible at the bottom, keep it there rather
    // than scrolling all the way back up.
    if scroll_to(world, name, -2) || is_present(world, name) {
        return;
    }
    let _found = scroll_to(world, name, 2);
}

fn is_present(world: &BddWorld, name: &str) -> bool {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    nodes
        .iter()
        .any(|node| node.name == name && node.role != "label" && node.center().is_some())
}

fn is_shown(world: &BddWorld, name: &str) -> Option<()> {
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
fn scroll_to(world: &mut BddWorld, name: &str, notches: i16) -> bool {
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

/// The middle of the browser row of a feature, scrolling the model browser when needed.
pub(super) fn feature_row(world: &mut BddWorld, feature: &str, timeout: Duration) -> [i16; 2] {
    if let Some(pos) = find_feature_row(world, feature, Duration::from_secs(3)) {
        return pos;
    }
    if let Some(pos) = scroll_browser_to_row(world, feature) {
        return pos;
    }
    find_feature_row(world, feature, timeout)
        .unwrap_or_else(|| panic!("browser row {feature:?}: expected on the screen, found none"))
}

fn find_feature_row(world: &BddWorld, feature: &str, timeout: Duration) -> Option<[i16; 2]> {
    wait_for(timeout, || {
        let nodes = world.query_widgets().expect("query AccessKit widgets");
        let is_row = |node: &&A11yNode| node.role == "tree item" && node.name == feature;
        nodes.iter().find(is_row).and_then(A11yNode::center)
    })
}

fn scroll_browser_to_row(world: &mut BddWorld, feature: &str) -> Option<[i16; 2]> {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let anchor = nodes
        .iter()
        .find(|n| n.role == "tree item")
        .and_then(A11yNode::center)?;
    for notches in [-4, 4] {
        for _ in 0..12 {
            let _ = world.scroll_at(anchor[0], anchor[1], notches);
            if let Some(pos) = find_feature_row(world, feature, Duration::from_millis(250)) {
                return Some(pos);
            }
        }
    }
    None
}
