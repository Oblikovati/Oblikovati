// SPDX-License-Identifier: GPL-2.0-only
//! The state of the lists, the sliders and the rows of the sketch windows (#4430).

use crate::{a11y::A11yNode, wait::wait_for, world::BddWorld};
use std::time::Duration;

const SETTLE_TIME: Duration = Duration::from_secs(3);
/// The state of the scenario has the first seen values of the sliders under this name.
const SLIDERS: &str = "slider_values";
const FIT_METHODS: [&str; 3] = ["Standard", "AutoCAD", "Minimum Energy"];
/// The problems that Sketch Doctor finds.
const FINDINGS: [&str; 4] = [
    "Self-intersecting loop",
    "Open loop",
    "Redundant point",
    "Missing coincident constraint",
];

fn shown(world: &BddWorld) -> Vec<A11yNode> {
    let nodes = world.query_widgets().unwrap_or_default().into_iter();
    nodes.filter(|node| node.bounds.is_some()).collect()
}

fn settles<T: std::fmt::Debug + PartialEq>(wanted: &T, what: &str, found: impl Fn() -> T) {
    let settled = wait_for(SETTLE_TIME, || (found() == *wanted).then_some(()));
    assert!(
        settled.is_some(),
        "{what}: expected {wanted:?}, got {:?}",
        found()
    );
}

/// The widget `name` has the keyboard focus, as the default button of a question.
///
/// # Example
/// `widget_state::has_focus(world, "No")`
pub(super) fn has_focus(world: &BddWorld, name: &str) {
    settles(&true, &format!("focus of {name:?}"), || {
        let nodes = shown(world);
        nodes.iter().any(|node| node.name == name && node.focused)
    });
}

/// `count` visible widgets have `part` in the name.
///
/// # Example
/// `widget_state::label_count(world, "Intersection", 2)`
pub(super) fn label_count(world: &BddWorld, part: &str, count: usize) {
    settles(&count, &format!("widgets with {part:?}"), || {
        let nodes = shown(world);
        nodes.iter().filter(|node| node.name.contains(part)).count()
    });
}

/// `count` rows of the Model Browser start with `part`.
///
/// # Example
/// `widget_state::browser_count(world, "Image", 2)`
pub(super) fn browser_count(world: &BddWorld, part: &str, count: usize) {
    settles(&count, &format!("browser rows {part:?}"), || {
        let nodes = shown(world);
        let rows = nodes.iter().filter(|node| node.role == "tree item");
        rows.filter(|node| node.name.starts_with(part)).count()
    });
}

fn sliders(world: &BddWorld) -> Vec<String> {
    let nodes = shown(world).into_iter();
    let sliders = nodes.filter(|node| node.role == "slider");
    sliders.map(|node| node.value).collect()
}

/// The open window has `count` sliders. Their first values are noted for `sliders_moved`.
///
/// # Example
/// `widget_state::slider_count(world, 2)`
pub(super) fn slider_count(world: &mut BddWorld, count: usize) {
    settles(&count, "sliders", || sliders(world).len());
    let text = serde_json::to_string(&sliders(world)).expect("values as JSON");
    world.sketch.kv.entry(SLIDERS.into()).or_insert(text);
}

/// Each slider moved away from its first value, or each one has this value again.
///
/// # Example
/// `widget_state::sliders_moved(world, true)`
pub(super) fn sliders_moved(world: &BddWorld, moved: bool) {
    let noted = world.sketch.kv.get(SLIDERS);
    let noted = noted.expect("sliders: expected an earlier step that sees them");
    let noted: Vec<String> = serde_json::from_str(noted).expect("values as JSON");
    let settled = wait_for(SETTLE_TIME, || {
        let now = sliders(world);
        let mut pairs = now.iter().zip(&noted);
        let right = now.len() == noted.len() && pairs.all(|(now, first)| (now != first) == moved);
        right.then_some(())
    });
    assert!(
        settled.is_some(),
        "sliders: expected moved = {moved} from {noted:?}, got {:?}",
        sliders(world)
    );
}

/// Only the row `number` of the list Fit Method has a check mark.
///
/// # Example
/// `widget_state::fit_method_row(world, 1)`
pub(super) fn fit_method_row(world: &BddWorld, number: usize) {
    let wanted = [0, 1, 2].map(|index| index == number);
    settles(&wanted, "check marks of Fit Method", || {
        let nodes = shown(world);
        let is_on = |name: &str| nodes.iter().any(|node| node.name == name && node.checked);
        FIT_METHODS.map(is_on)
    });
}

/// The lowest row of the open list has the text `name`.
///
/// # Example
/// `widget_state::last_list_row_is(world, "Double Dash Triple Dot")`
pub(super) fn last_list_row_is(world: &BddWorld, name: &str) {
    settles(&Some(name.to_owned()), "last row of the list", || {
        let nodes = shown(world).into_iter();
        let rows = nodes.filter(|node| node.role == "list item");
        let lowest = rows.max_by_key(|node| node.bounds.map(|[_, top, ..]| top));
        lowest.map(|node| node.name)
    });
}

/// The highest problem in the list of Sketch Doctor is `name`.
///
/// # Example
/// `widget_state::first_finding_is(world, "Open loop")`
pub(super) fn first_finding_is(world: &BddWorld, name: &str) {
    settles(&Some(name), "first problem", || {
        let nodes = shown(world);
        let finding = |node: &A11yNode| {
            let kind = FINDINGS.into_iter().find(|kind| node.name.contains(kind));
            kind.zip(node.bounds)
                .map(|(kind, [_, top, ..])| (top, kind))
        };
        let highest = nodes.iter().filter_map(finding).min();
        highest.map(|(_, kind)| kind)
    });
}

/// The open window has `count` check boxes, and all are checked.
///
/// # Example
/// `widget_state::checked_boxes_are(world, 5)`
pub(super) fn checked_boxes_are(world: &BddWorld, count: usize) {
    settles(&vec![true; count], "check boxes", || {
        let nodes = shown(world).into_iter();
        let boxes = nodes.filter(|node| node.role == "check box");
        boxes.map(|node| node.checked).collect()
    });
}

/// The bodies in the Model Browser are dim, or they are not.
///
/// # Example
/// `widget_state::browser_is_dim(world, true)`
pub(super) fn browser_is_dim(world: &BddWorld, dim: bool) {
    settles(&Some(!dim), "bodies in the browser enabled", || {
        let nodes = shown(world);
        let mut rows = nodes.iter().filter(|node| node.role == "tree item");
        let bodies = rows.find(|node| node.name.starts_with("Solid Bodies"));
        bodies.map(|node| node.enabled)
    });
}
