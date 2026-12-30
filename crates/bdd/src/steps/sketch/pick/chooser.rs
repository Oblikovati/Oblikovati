// SPDX-License-Identifier: GPL-2.0-only
//! The list of the candidates at one place of the sketch (#4401).

use crate::{a11y::A11yNode, steps::expect, wait::wait_for, world::BddWorld};
use std::time::Duration;

/// Title of the list in the application.
const CHOOSER: &str = "Select Other";
/// The arrow of the cue that names the selected item.
const ARROW: &str = "Show candidates";
/// From the top of the list to the middle of its title, in pixels.
const TITLE_MIDDLE: i16 = 8;
const CHOOSER_TIME: Duration = Duration::from_millis(1500);

/// Open the list of candidates with the arrow of the cue beside the last click.
///
/// # Example
/// `pick::chooser_open(world)`
pub(crate) fn chooser_open(world: &mut BddWorld) {
    expect::label_shown(world, ARROW);
    world
        .click_widget(ARROW)
        .expect("click the arrow of the cue");
    expect::text_shown(world, &[CHOOSER]);
}

/// Click the title of the open list, thus in its area but on no candidate.
///
/// # Example
/// `pick::click_chooser_area(world)`
pub(in crate::steps::sketch) fn click_chooser_area(world: &mut BddWorld) {
    let title = wait_for(CHOOSER_TIME, || {
        world.find_widget(CHOOSER).ok().and_then(|node| node.bounds)
    });
    let [x, y, width, _] =
        title.unwrap_or_else(|| panic!("{CHOOSER:?} list: expected its place on the screen"));
    let clicked = world.click_at([x + width / 2, y + TITLE_MIDDLE]);
    clicked.expect("click the area of the list");
}

/// The list has the first candidate of each kind of `kinds`, in this order.
///
/// # Example
/// `pick::chooser_lists(world, &["Point", "Curve"])`
pub(crate) fn chooser_lists(world: &BddWorld, kinds: &[&str]) {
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
pub(crate) fn chooser_closed(world: &BddWorld) {
    expect::text_absent(world, &[CHOOSER]);
}

/// Click the candidate number `nth` of the kind `kind`; the first one is 0.
///
/// # Example
/// `pick::choose_candidate(world, "Curve", 1)`
pub(crate) fn choose_candidate(world: &mut BddWorld, kind: &str, nth: usize) {
    let row = wait_for(CHOOSER_TIME, || {
        let nodes = world.query_widgets().ok()?;
        candidate(&nodes, kind, nth).and_then(A11yNode::center)
    });
    let row = row.unwrap_or_else(|| {
        panic!("{CHOOSER:?} list: expected the candidate {nth} of {kind:?}, found none")
    });
    world.click_at(row).expect("click the candidate");
}

/// Click the row of the open list whose name starts with `start`, such as "3. Curve".
///
/// # Example
/// `pick::choose_row(world, "3. Curve")`
pub(crate) fn choose_row(world: &mut BddWorld, start: &str) {
    let row = wait_for(CHOOSER_TIME, || {
        let nodes = world.query_widgets().ok()?;
        let title = nodes.iter().position(|node| node.name == CHOOSER)?;
        let mut rows = nodes[title..].iter();
        rows.find(|node| node.name.starts_with(start))?.center()
    });
    let row = row.unwrap_or_else(|| {
        let nodes = world.query_widgets().unwrap_or_default();
        let is_row = |name: &String| name.starts_with(|c: char| c.is_ascii_digit());
        let rows: Vec<_> = nodes
            .into_iter()
            .map(|node| node.name)
            .filter(is_row)
            .collect();
        panic!("{CHOOSER:?} list: expected a row {start:?}, got {rows:?}")
    });
    world.click_at(row).expect("click the row");
}

/// The open list has `count` candidates of the kind `kind`.
///
/// # Example
/// `pick::chooser_counts(world, "Curve", 2)`
pub(crate) fn chooser_counts(world: &BddWorld, kind: &str, count: usize) {
    expect::text_shown(world, &[CHOOSER]);
    let found = candidate_count(world, kind);
    assert_eq!(found, count, "{CHOOSER:?} list: number of {kind:?} rows");
}

/// The cue of the last click names an item of the kind `kind` of a sketch.
///
/// # Example
/// `pick::cue_is_shown(world, "Point")`
pub(in crate::steps::sketch) fn cue_is_shown(world: &BddWorld, kind: &str) {
    let wanted = format!("{kind} (Sketch");
    let find = || {
        let nodes = world.query_widgets().ok()?;
        let mut names = nodes.iter().map(|node| node.name.as_str());
        names.any(|name| name.contains(&wanted)).then_some(())
    };
    assert!(
        wait_for(CHOOSER_TIME, find).is_some(),
        "cue at the pointer: expected {wanted:?} in the view"
    );
}

/// The number of candidates of `kind` in the open list.
///
/// # Example
/// `pick::candidate_count(world, "Curve") == 2` at the end of a spline with a polygon.
pub(in crate::steps::sketch) fn candidate_count(world: &BddWorld, kind: &str) -> usize {
    let nodes = world.query_widgets().expect("query widgets");
    (0..)
        .take_while(|nth| candidate(&nodes, kind, *nth).is_some())
        .count()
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
