// SPDX-License-Identifier: GPL-2.0-only
//! The Command Search window of the title bar: the steps type in it and read its rows (#4431).

use crate::world::BddWorld;
use cucumber::{then, when};
use std::time::Duration;

const SEARCH_TIME: Duration = Duration::from_secs(3);
/// The place of the work points, axes, and planes in the tab of an open 3D sketch.
const SPATIAL_WORK: &str = "3D Sketch > Work Features";

/// Open Command Search, type `query`, and keep the rows that it shows.
///
/// # Example
/// `command_search::search(world, "X Parallel")`
pub(super) fn search(world: &mut BddWorld, query: &str) {
    super::geometry_trace::note_first(world);
    open_search(world);
    type_query(world, query);
}

/// Click the row of the open window with the name `name` and the path `path`.
///
/// # Example
/// `command_search::click_row(world, "Equal", "3D Sketch > Constrain > Equal")`
pub(super) fn click_row(world: &mut BddWorld, name: &str, path: &str) {
    let exact = format!("{name}  ({path})");
    if world.click_widget(&exact).is_ok() {
        return;
    }
    let root_category = path.split(" > ").next().unwrap_or(path);
    let prefix = format!("{name}  (");
    let found = crate::wait::wait_for(SEARCH_TIME, || {
        let nodes = world.query_widgets().ok()?;
        let matching = |n: &crate::a11y::A11yNode| {
            n.role != "button" && n.name.starts_with(&prefix) && n.enabled
        };
        nodes
            .iter()
            .find(|n| matching(n) && n.name.contains(root_category))
            .or_else(|| nodes.iter().find(|n| matching(n)))
            .and_then(|n| n.center())
    });
    let center =
        found.unwrap_or_else(|| panic!("Command Search row {exact:?}: matching row not found"));
    world
        .click_at(center)
        .unwrap_or_else(|cause| panic!("Command Search row {exact:?}: {cause}"));
}

/// Type `query` in the open window and keep the rows that it shows.
///
/// # Example
/// `command_search::type_query(world, "Dimension")`
pub(super) fn type_query(world: &mut BddWorld, query: &str) {
    world
        .type_text(query)
        .unwrap_or_else(|cause| panic!("Command Search query {query:?}: {cause}"));
    let wanted = query.to_lowercase();
    let fits = |row: &String| row.to_lowercase().contains(&wanted);
    // The window filters its rows while the user types, thus it can show other rows at first.
    let rows = crate::wait::wait_for(SEARCH_TIME, || {
        let rows = shown_rows(world);
        (!rows.is_empty() && rows.iter().all(fits)).then_some(rows)
    })
    .unwrap_or_else(|| shown_rows(world));
    world.shell.last_search_hits = rows;
}

/// The rows from top to bottom, such as "Fix  (3D Sketch > Constrain > Fix)".
fn shown_rows(world: &BddWorld) -> Vec<String> {
    let nodes = world.query_widgets().expect("accessible widgets");
    let names = nodes.into_iter().map(|node| node.name);
    names.filter(|name| path_of(name).is_some()).collect()
}

/// The place of the command that a row names.
fn path_of(row: &str) -> Option<&str> {
    let (_, path) = row.split_once("  (")?;
    path.strip_suffix(')').filter(|path| path.contains(" > "))
}

/// A row has the path that the text of a step quotes. The words "first" and "top" ask for the
/// first row, "one command result" for one row only, and "begin" for the start of a path.
///
/// # Example
/// `command_search::step_names_a_row(world, "the first result is under \"3D Sketch > Draw > Arc\"")`
pub(super) fn step_names_a_row(world: &BddWorld, step: &str) {
    let path = quoted(step).find(|text| text.contains(" > "));
    let path = path.unwrap_or_else(|| panic!("step {step:?}: expected a quoted path"));
    let rows = &world.shell.last_search_hits;
    let paths: Vec<&str> = rows.iter().filter_map(|row| path_of(row)).collect();
    let fits = |found: &&str| match step.contains("begin") {
        true => found.starts_with(path),
        false => *found == path,
    };
    let at = paths.iter().position(fits);
    assert!(
        at.is_some(),
        "Command Search: expected {path:?}, got {paths:?}"
    );
    if path.starts_with(SPATIAL_WORK) {
        work_features_are_in_ribbon(world);
    }
    if step.contains("the first") || step.contains("the top") {
        assert_eq!(at, Some(0), "first row of {paths:?}: expected {path:?}");
    }
    if step.starts_with("one command result") {
        assert_eq!(paths.len(), 1, "expected only {path:?}, got {paths:?}");
    }
}

/// Exactly `count` rows have the name `name`.
///
/// # Example
/// `command_search::rows_with_name(world, "Parallel to Line through Point", 2)`
pub(super) fn rows_with_name(world: &BddWorld, name: &str, count: usize) {
    let rows = &world.shell.last_search_hits;
    let named = rows
        .iter()
        .filter(|row| row.split("  (").next() == Some(name));
    assert_eq!(named.count(), count, "rows named {name:?} in {rows:?}");
}

fn quoted(step: &str) -> impl Iterator<Item = &str> {
    step.split('"').skip(1).step_by(2)
}

#[when("the user clicks Command Search")]
fn open_search(world: &mut BddWorld) {
    super::geometry_trace::note_first(world);
    world
        .click_widget("Search Commands")
        .unwrap_or_else(|cause| panic!("open Command Search: {cause}"));
    // The input takes the keys one frame after it appears; a key before that is lost.
    let is_input = |node: &crate::a11y::A11yNode| {
        node.role != "button" && ["Command name", "Search Commands"].contains(&node.name.as_str())
    };
    let shown = crate::wait::wait_for(SEARCH_TIME, || {
        world.query_widgets().ok()?.into_iter().find(is_input)
    });
    assert!(shown.is_some(), "Command Search: expected its input");
    std::thread::sleep(Duration::from_millis(100));
}

#[when(expr = "types {string}")]
fn types(world: &mut BddWorld, query: String) {
    type_query(world, &query);
}

#[then(expr = "the matching results appear under the {string} heading")]
fn results_under_heading(world: &mut BddWorld, heading: String) {
    let rows = &world.shell.last_search_hits;
    assert!(!rows.is_empty(), "Command Search: expected rows");
    crate::steps::expect::text_shown(world, &[heading.as_str()]);
}

#[then(expr = "a result appears under {string}")]
#[then(expr = "another result appears under {string}")]
fn result_under(world: &mut BddWorld, path: String) {
    step_names_a_row(world, &format!("{path:?}"));
}

#[cfg(test)]
#[path = "command_search_tests.rs"]
mod tests;

/// A row must not name a place that the ribbon does not have (#4430). A small panel is one button.
fn work_features_are_in_ribbon(world: &BddWorld) {
    let nodes = world.query_widgets().expect("accessible widgets");
    let has = |name: &str| {
        let mut buttons = nodes.iter().filter(|node| node.role == "button");
        buttons.any(|node| node.name == name)
    };
    assert!(
        has("Work Features panel") || has("Axis") && has("UCS"),
        "{SPATIAL_WORK}: expected this panel in the ribbon"
    );
}
