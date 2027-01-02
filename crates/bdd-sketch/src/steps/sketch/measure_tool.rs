// SPDX-License-Identifier: GPL-2.0-only
//! The Measure command in the live window (#4430). Each step works with the mouse and reads the
//! rows of the panel; no step asks the API for a size.

use super::{
    pick::{self, Target},
    shared::{click_ui, open_ribbon_tool},
};
use crate::{steps::expect, wait::wait_for, world::BddWorld};
use std::time::Duration;

/// The panel asks for the first item: in the open sketch, and on the model.
const PROMPTS: [&str; 2] = [
    "Select a point or a curve.",
    "Select a face, an edge, or a curve.",
];
/// One unit of the last digit, and the error of its binary number.
const LAST_DIGIT_MM: f64 = 1.0e-3 + 1.0e-9; // tol:test
const DONE: &str = "Done";
const PANEL_TIME: Duration = Duration::from_millis(3000);

/// Start Measure from the ribbon, with an empty report.
///
/// # Example
/// `measure_tool::open(world)`
pub(super) fn open(world: &mut BddWorld) {
    if rows(world).is_empty() {
        open_ribbon_tool(world, "Inspect", "Measure");
    }
    clear(world);
}

/// Start Measure and select the items at `targets`.
///
/// # Example
/// `measure_tool::select(world, &[Target::CirclePerimeter])`
pub(super) fn select(world: &mut BddWorld, targets: &[Target]) {
    open(world);
    for (number, target) in (1..).zip(targets) {
        pick::click(world, *target);
        let title = format!("Selection {number}: ");
        let is_there = || {
            rows(world)
                .iter()
                .any(|row| row.starts_with(&title))
                .then_some(())
        };
        let found = wait_for(PANEL_TIME, is_there);
        found.unwrap_or_else(|| {
            panic!(
                "Measure: expected {title:?} after the click on {target:?} of {targets:?}, got {:?}",
                rows(world)
            )
        });
    }
}

/// Start Measure and click the first candidate in `candidates` that selects a curve or point.
pub(super) fn select_any(world: &mut BddWorld, candidates: &[Target]) {
    open(world);
    for target in candidates {
        pick::click(world, *target);
        let found = wait_for(Duration::from_millis(800), || {
            rows(world)
                .iter()
                .any(|row| row.starts_with("Selection 1: "))
                .then_some(())
        });
        if found.is_some() {
            return;
        }
    }
    panic!("Measure: expected \"Selection 1: \" after trying {candidates:?}");
}

/// Forget the selected items, and wait until the panel asks for the next one.
///
/// # Example
/// `measure_tool::clear(world)`
pub(super) fn clear(world: &mut BddWorld) {
    expect::text_shown(world, &["Clear Selections"]);
    click_ui(world, "Clear Selections");
    let asks = || {
        let shown = rows(world);
        let first = shown.first()?;
        PROMPTS.contains(&first.as_str()).then_some(())
    };
    let empty = wait_for(PANEL_TIME, asks);
    empty.unwrap_or_else(|| {
        panic!(
            "Measure: expected one of {PROMPTS:?}, got {:?}",
            rows(world)
        )
    });
}

/// The panel must have each of these rows, such as "Radius 20.000 mm".
///
/// # Example
/// `measure_tool::reports(world, &["Length 10.000 mm"])`
pub(super) fn reports(world: &BddWorld, expected: &[&str]) {
    let missing = |shown: &[String]| {
        let absent = expected
            .iter()
            .filter(|row| !shown.iter().any(|name| name == *row));
        absent.map(|row| (*row).to_owned()).collect::<Vec<_>>()
    };
    let complete = wait_for(PANEL_TIME, || {
        missing(&rows(world)).is_empty().then_some(())
    });
    if complete.is_none() {
        let shown = rows(world);
        panic!(
            "Measure: expected the rows {:?}, found {shown:?}",
            missing(&shown)
        );
    }
}

/// Each of `parts` is in a row of the panel, such as "0.000, 13.005, 15.355" of a position.
///
/// # Example
/// `measure_tool::reports_parts(world, &["17.120 mm"])`
pub(super) fn reports_parts(world: &BddWorld, parts: &[&str]) {
    let has = |part: &str| rows(world).iter().any(|row| row.contains(part));
    let complete = wait_for(PANEL_TIME, || {
        parts.iter().all(|part| has(part)).then_some(())
    });
    assert!(
        complete.is_some(),
        "Measure: expected rows with {parts:?}, found {:?}",
        rows(world)
    );
}

/// The panel has a row that starts with `title`, and its number is `expected` mm within 0.001 mm.
///
/// # Example
/// `measure_tool::reports_near(world, "Length", 15.657)`
pub(super) fn reports_near(world: &BddWorld, title: &str, expected: f64) {
    let number = |row: &String| {
        row.strip_prefix(title)?
            .trim_end_matches("mm")
            .trim()
            .parse()
            .ok()
    };
    let is_near = |found: f64| (found - expected).abs() < LAST_DIGIT_MM;
    let complete = wait_for(PANEL_TIME, || {
        rows(world)
            .iter()
            .filter_map(number)
            .any(is_near)
            .then_some(())
    });
    assert!(
        complete.is_some(),
        "Measure: expected {title:?} {expected} mm within 0.001 mm, found {:?}",
        rows(world)
    );
}

/// The first selected curve has its center at the text `place`, such as "(0.000, 1.500, 2.000) mm".
///
/// # Example
/// `measure_tool::first_center_is(world, "(0.000, 1.500, 2.000) mm")`
pub(super) fn first_center_is(world: &BddWorld, place: &str) {
    let center = || {
        let mut rows = rows(world).into_iter();
        let row = rows.find_map(|row| Some(row.strip_prefix("Center Point ")?.to_owned()));
        row.unwrap_or_default()
    };
    let complete = wait_for(PANEL_TIME, || (center() == place).then_some(()));
    assert!(
        complete.is_some(),
        "Measure: expected the first center {place:?}, found {:?}",
        rows(world)
    );
}

/// The panel must have the row `expected` `count` times, such as the same length of two curves.
///
/// # Example
/// `measure_tool::reports_times(world, "Length 10.000 mm", 2)`
pub(super) fn reports_times(world: &BddWorld, expected: &str, count: usize) {
    let found = || rows(world).iter().filter(|row| *row == expected).count();
    let complete = wait_for(PANEL_TIME, || (found() == count).then_some(()));
    assert!(
        complete.is_some(),
        "Measure: expected {expected:?} {count} time(s), found {:?}",
        rows(world)
    );
}

/// Press Done, and wait until the panel is away.
///
/// # Example
/// `measure_tool::close(world)`
pub(super) fn close(world: &mut BddWorld) {
    click_ui(world, DONE);
    let closed = wait_for(PANEL_TIME, || rows(world).is_empty().then_some(()));
    closed.unwrap_or_else(|| {
        panic!(
            "Measure: expected no panel after Done, found {:?}",
            rows(world)
        )
    });
}

/// The texts from the title of the panel to its button Done; empty without the panel.
///
/// # Example
/// `measure_tool::rows(world)`
pub(super) fn rows(world: &BddWorld) -> Vec<String> {
    let nodes = world.query_widgets().unwrap_or_default();
    let names: Vec<String> = nodes.into_iter().map(|node| node.name).collect();
    let is_first =
        |name: &String| PROMPTS.contains(&name.as_str()) || name.starts_with("Selection 1: ");
    let Some(first) = names.iter().position(is_first) else {
        return Vec::new();
    };
    let rest = &names[first..];
    let end = rest.iter().position(|name| name == "Clear Selections");
    rest[..end.unwrap_or(rest.len())].to_vec()
}
