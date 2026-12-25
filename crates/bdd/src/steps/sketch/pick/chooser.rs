// SPDX-License-Identifier: GPL-2.0-only
//! The list of the candidates at one place of the sketch (#4401).

use crate::{a11y::A11yNode, steps::expect, wait::wait_for, world::BddWorld};
use std::time::Duration;

/// Title of the list in the application.
const CHOOSER: &str = "Select Other";
/// The arrow of the cue that names the selected item.
const ARROW: &str = "Show candidates";
const CHOOSER_TIME: Duration = Duration::from_millis(1500);

/// Open the list of candidates with the arrow of the cue beside the last click.
///
/// # Example
/// `pick::chooser_open(world)`
pub(in crate::steps::sketch) fn chooser_open(world: &mut BddWorld) {
    expect::label_shown(world, ARROW);
    world
        .click_widget(ARROW)
        .expect("click the arrow of the cue");
    expect::text_shown(world, &[CHOOSER]);
}

/// The list has the first candidate of each kind of `kinds`, in this order.
///
/// # Example
/// `pick::chooser_lists(world, &["Point", "Curve"])`
pub(in crate::steps::sketch) fn chooser_lists(world: &BddWorld, kinds: &[&str]) {
    expect::text_shown(world, &[CHOOSER]);
    let nodes = world.query_widgets().expect("query widgets");
    let place = |kind: &&str| {
        let row = candidate(&nodes, kind, 0);
        let row = row.unwrap_or_else(|| panic!("{CHOOSER:?} list: expected a {kind:?}"));
        row.center().map(|[_, y]| y)
    };
    let places: Vec<_> = kinds.iter().map(place).collect();
    assert!(
        places.is_sorted(),
        "{kinds:?}: expected this order, got rows at {places:?}"
    );
}

/// The application closed the list.
///
/// # Example
/// `pick::chooser_closed(world)`
pub(in crate::steps::sketch) fn chooser_closed(world: &BddWorld) {
    expect::text_absent(world, &[CHOOSER]);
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
