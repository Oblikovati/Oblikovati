// SPDX-License-Identifier: GPL-2.0-only
//! The list of the candidates at one place of the sketch (#4401).

use crate::{a11y::A11yNode, steps::expect, wait::wait_for, world::BddWorld};
use std::time::Duration;

/// Title of the list in the application.
const CHOOSER: &str = "Select Other";
const CHOOSER_TIME: Duration = Duration::from_millis(1500);

/// The application shows the list of candidates after a click on more than one entity.
///
/// # Example
/// `pick::chooser_open(world)`
pub(in crate::steps::sketch) fn chooser_open(world: &BddWorld) {
    expect::text_shown(world, &[CHOOSER]);
}

/// Click the candidate number `nth` of the kind `kind`; the first one is 0.
///
/// # Example
/// `pick::choose_candidate(world, "Curve", 1)`
pub(in crate::steps::sketch) fn choose_candidate(world: &mut BddWorld, kind: &str, nth: usize) {
    let row = wait_for(CHOOSER_TIME, || {
        let nodes = world.query_widgets().ok()?;
        candidate(&nodes, kind, nth).and_then(A11yNode::center)
    });
    let row = row.unwrap_or_else(|| {
        panic!("{CHOOSER:?} list: expected the candidate {nth} of {kind:?}, found none")
    });
    world.click_at(row).expect("click the candidate");
}

/// The rows of the list come after its title in the accessibility tree.
pub(super) fn candidate<'a>(nodes: &'a [A11yNode], kind: &str, nth: usize) -> Option<&'a A11yNode> {
    let title = nodes.iter().position(|node| node.name == CHOOSER)?;
    let of_kind = |node: &&A11yNode| {
        let name = node.name.trim_start_matches(|c: char| !c.is_alphabetic());
        name.starts_with(kind) && node.center().is_some()
    };
    nodes[title..].iter().filter(of_kind).nth(nth)
}
