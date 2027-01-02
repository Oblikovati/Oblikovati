// SPDX-License-Identifier: GPL-2.0-only
//! The wheel in a property panel that is longer than its window (#4432).

use crate::{a11y::A11yNode, wait::wait_for, world::BddWorld};
pub(crate) use oblikovati_bdd_core::steps::part::panel_scroll::reveal;
use std::time::Duration;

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
