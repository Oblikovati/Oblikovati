// SPDX-License-Identifier: GPL-2.0-only
//! The Material Browser and the Appearance Browser have the same regions (#4429).

use super::form::part_of;
use super::windows::{BROWSER, await_window, window};
use crate::{
    a11y::A11yNode,
    steps::shell::{
        browser_tree::docking::right_target,
        live_controls::{click, click_node, eventually, nodes},
        shared::{ensure_live_part, type_live_text},
    },
    world::BddWorld,
};

pub(crate) const MATERIALS: &str = "Material Browser";
/// The pointer can hold an edge some points beside it.
const EDGE: i16 = 4;

/// Open the browser with this title by its button.
///
/// # Example
/// `appearance::asset_windows::open(world, "Material Browser")`
pub(crate) fn open(world: &mut BddWorld, title: &str) {
    ensure_live_part(world);
    if window(world, title).is_none() {
        click(world, "button", title);
    }
    await_window(world, title);
}

/// The browser that is open; a step that says "the browser" speaks of it.
pub(crate) fn shown(world: &BddWorld) -> &'static str {
    eventually("open asset browser", || {
        let mut titles = [MATERIALS, BROWSER].into_iter();
        let found = titles.find(|title| window(world, title).is_some());
        found.ok_or_else(|| "expected the Material or the Appearance Browser open".into())
    })
}

/// "Materials" or "Appearances", as the headings of the browser have it.
pub(crate) fn kind(title: &str) -> &'static str {
    if title == MATERIALS {
        "Materials"
    } else {
        "Appearances"
    }
}

/// The controls of a browser, which can be docked.
pub(crate) fn controls(world: &BddWorld, title: &str) -> Vec<A11yNode> {
    part_of(&nodes(world), title)
}

/// The region of the browser: its heading is "Document" or "Library".
fn heading_top(controls: &[A11yNode], region: &str, kind: &str) -> Result<i16, String> {
    let name = format!("{region} {kind}");
    let node = controls.iter().find(|node| node.name == name);
    let place = node.and_then(|node| node.bounds);
    let place = place.ok_or_else(|| format!("{name}: expected this heading, got {controls:?}"))?;
    Ok(place[1])
}

/// The rows with facts in one region, from the top. A row of a tree or a list has no facts.
pub(crate) fn rows(world: &BddWorld, title: &str, region: &str) -> Result<Vec<A11yNode>, String> {
    let controls = controls(world, title);
    let kind = kind(title);
    let middle = heading_top(&controls, "Library", kind)?;
    let top = heading_top(&controls, "Document", kind)?;
    let is_inside = |node: &A11yNode| {
        node.bounds.is_some_and(|[_, y, _, _]| match region {
            "Document" => (top..middle).contains(&y),
            _ => y > middle,
        })
    };
    let is_row = |node: &&A11yNode| node.role == "list item" && node.value.contains(is_letter);
    let found = controls.iter().filter(is_row);
    Ok(found
        .filter(|node| node.name != "Library" && is_inside(node))
        .cloned()
        .collect())
}

fn is_letter(sign: char) -> bool {
    sign.is_alphabetic()
}

/// Wait until a region has a row, and give its rows.
pub(crate) fn await_rows(world: &BddWorld, title: &str, region: &str) -> Vec<A11yNode> {
    eventually("rows of an asset region", || {
        let found = rows(world, title, region)?;
        let message = || format!("{title}: expected a row in the {region} region");
        (!found.is_empty()).then_some(found).ok_or_else(message)
    })
}

/// Write in the search field of the browser that is open. The field keeps the last search.
pub(crate) fn search(world: &mut BddWorld, term: &str) {
    let title = shown(world);
    let field = format!("Search {}", kind(title));
    let is_old = |node: &A11yNode| node.name == field && !node.value.is_empty();
    if controls(world, title).iter().any(is_old) {
        click(world, "button", "Clear search");
    }
    click(world, "text", &field);
    type_live_text(world, term);
}

/// Choose a library in the list of the browser.
pub(crate) fn choose_library(world: &mut BddWorld, library: &str) {
    let title = shown(world);
    let row = match library {
        "project" => "Project Library",
        _ => "Oblikovati Material Library",
    };
    let list = eventually("list of libraries", || {
        let controls = controls(world, title);
        let found = controls
            .into_iter()
            .find(|it| it.name == "Library" && it.bounds.is_some());
        found.ok_or_else(|| format!("{title}: expected the list of libraries"))
    });
    if list.value == row {
        return;
    }
    click_node(world, &list);
    click(world, "list item", row);
}

/// Drag the browser by its title to the right side of the workspace.
pub(crate) fn dock(world: &mut BddWorld, title: &str) {
    let [x, y, width, _] = await_window(world, title).bounds.expect("a window area");
    let to = right_target(world);
    let moved = world.drag_between([x + width / 2, y + 10], to, 24);
    moved.expect("drag the title of the browser");
    eventually("docked browser", || {
        let [left, _, full, _] = world.window_bounds()?;
        let place = await_window(world, title).bounds;
        let [x, _, width, _] = place.ok_or("expected an area")?;
        let gap = left + full - x - width;
        let message = || format!("expected it at the right side, got {place:?}");
        (gap.abs() <= 2 * EDGE).then_some(()).ok_or_else(message)
    });
}

/// Drag the edge of the browser that is beside the view until the browser has this width.
pub(crate) fn narrow(world: &mut BddWorld, title: &str, wanted: i16) {
    let [x, y, width, height] = await_window(world, title).bounds.expect("a window area");
    let [left, _, full, _] = world.window_bounds().expect("main window");
    let is_at_right = x + width / 2 > left + full / 2;
    let (edge, end) = if is_at_right {
        (x, x + width - wanted)
    } else {
        (x + width - 1, x + wanted - 1)
    };
    let level = y + height / 2;
    let moved = world.drag_between([edge, level], [end, level], 8);
    moved.expect("drag the edge of the browser");
    eventually("narrow browser", || {
        let [_, _, now, _] = await_window(world, title)
            .bounds
            .ok_or("expected an area")?;
        let message = || format!("expected at most {wanted} points, got {now}");
        (now <= wanted + EDGE).then_some(()).ok_or_else(message)
    });
}
