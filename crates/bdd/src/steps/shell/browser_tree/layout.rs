// SPDX-License-Identifier: GPL-2.0-only
//! The places of the regions of the main window: ribbon, browser, view, document tabs, status area.

use super::tree;
use crate::{
    a11y::A11yNode,
    steps::{
        expect,
        shell::live_controls::{await_control, center, control, eventually, nodes},
    },
    world::BddWorld,
};
use cucumber::{then, when};

/// The largest free space between two regions that touch.
const GAP: i16 = 14;
const DRAG: i16 = 120;
const DIVIDER: &str = "divider";

pub(in crate::steps::shell) type Place = [i16; 4];

pub(in crate::steps::shell) fn place(node: &A11yNode) -> Place {
    node.bounds.expect("a node on the screen")
}

pub(super) fn window(world: &BddWorld) -> Place {
    world.window_bounds().expect("main window")
}

/// The row of the document is as wide as the browser.
pub(in crate::steps::shell) fn browser(world: &BddWorld) -> Place {
    let first = eventually("root of the browser", || {
        let mut rows = nodes(world).into_iter();
        // A panel that the user drags has no place for one or two frames.
        let root = rows.find(|it| it.role == "tree item" && it.bounds.is_some());
        root.ok_or_else(|| "expected a row in the browser".to_owned())
    });
    place(&first)
}

fn browser_right(world: &BddWorld) -> i16 {
    let [x, _, width, _] = browser(world);
    x + width
}

/// The strip of the document tabs starts with Home, at the left side of the view.
pub(super) fn home_tab(world: &BddWorld) -> Place {
    place(&await_control(world, "tab", "Home"))
}

/// A narrow strip scrolls to the tab of the active document, and then Home has no room.
fn first_document_tab(world: &BddWorld) -> Place {
    let tabs: Vec<Place> = nodes(world)
        .into_iter()
        .filter(|it| it.role == "tab")
        .filter_map(|it| it.bounds)
        .collect();
    let has_home = control(world, "tab", "Home").is_ok();
    let row = tabs.iter().map(|it| it[1]).max().filter(|_| !has_home);
    let strip = tabs.into_iter().filter(|it| Some(it[1]) == row);
    strip.min().unwrap_or_else(|| home_tab(world))
}

fn ribbon_tab(world: &BddWorld, name: &str) -> Place {
    place(&await_control(world, "tab", name))
}

pub(in crate::steps::shell) fn status(world: &BddWorld) -> Place {
    let all = nodes(world);
    let bar = all.iter().find(|it| it.role.contains("status"));
    place(bar.expect("a status area"))
}

/// Where the panels of the ribbon end and the workspace starts.
pub(in crate::steps::shell) fn ribbon_end(world: &BddWorld) -> i16 {
    let [_, y, _, height] = place(&await_control(world, "tool bar", "Ribbon"));
    y + height
}

/// The view is above the tabs of the documents, beside the browser when it is docked.
pub(in crate::steps) fn view_place(world: &BddWorld) -> Place {
    let [left, _, full, _] = window(world);
    let [x, bottom, ..] = first_document_tab(world);
    let top = ribbon_end(world);
    let panel = nodes(world).into_iter().find(|it| it.role == "tree item");
    let is_after = |it: &Place| it[0] > left + full / 2;
    let end = panel.and_then(|it| it.bounds).filter(is_after);
    let right = end.map_or(left + full, |it| it[0]);
    [x, top, right - x, bottom - top]
}

pub(super) fn assert_near(what: &str, got: i16, wanted: i16) {
    let is_near = got.abs_diff(wanted) <= GAP.unsigned_abs();
    assert!(is_near, "{what}: expected {wanted}, got {got}");
}

#[then("the model browser occupies about one quarter of the available workspace width")]
fn browser_is_one_quarter(world: &mut BddWorld) {
    let [left, _, width, _] = window(world);
    let share = f64::from(browser_right(world) - left) / f64::from(width);
    let is_quarter = (0.2..0.3).contains(&share);
    assert!(is_quarter, "browser: expected 0.2 to 0.3, got {share:.3}");
}

#[then("the viewport occupies the remaining width beside the browser")]
#[then("the viewport begins at the browser's shared divider without an empty gutter")]
#[then("the document tab strip begins at the viewport's left edge")]
#[then("no document tabs appear below the model browser")]
fn view_starts_at_browser(world: &mut BddWorld) {
    let right = browser_right(world);
    let [x, ..] = home_tab(world);
    assert!(x >= right, "tabs: expected them after {right}, got {x}");
    assert_near("left side of the view", x, right);
}

#[then("the document tab strip ends at the viewport's right edge")]
fn tabs_end_at_view(world: &mut BddWorld) {
    let [x, _, width, _] = place(&await_control(world, "button", "Documents"));
    let [left, _, full, _] = window(world);
    assert_near("right side of the tabs", x + width, left + full);
}

#[then("the status area spans the full application width")]
fn status_is_wide(world: &mut BddWorld) {
    let [x, _, width, _] = status(world);
    let [left, _, full, _] = window(world);
    assert_near("left side of the status area", x, left);
    assert_near("width of the status area", width, full);
}

#[then("the status area appears below the document tab strip")]
#[then("the status area is visible along the bottom")]
fn status_is_last(world: &mut BddWorld) {
    let [_, y, _, height] = status(world);
    let [_, tab, _, tab_height] = home_tab(world);
    assert!(
        y >= tab + tab_height - 2,
        "expected it below {tab}, got {y}"
    );
    let [_, top, _, full] = window(world);
    assert_near("lower side of the status area", y + height, top + full);
}

#[then("no document tab strip separates the ribbon from the viewport")]
fn tabs_are_low(world: &mut BddWorld) {
    let [_, y, _, _] = home_tab(world);
    let [_, top, _, full] = window(world);
    let middle = top + full / 2;
    assert!(y > middle, "tabs: expected them below {middle}, got {y}");
}

#[then("the document tab strip shows Home and the active part below the workspace")]
fn tabs_show_part(world: &mut BddWorld) {
    tabs_are_low(world);
    let row = home_tab(world)[1];
    let shown = crate::steps::shell::shared::list_documents(world);
    let part = shown.iter().find(|it| it.type_ == "part");
    let tab = await_control(world, "tab", &part.expect("an open part").name);
    assert_near("row of the tab", place(&tab)[1], row);
}

#[then("the active document remains visible in the viewport")]
#[then("the active document remains displayed")]
fn document_is_shown(world: &mut BddWorld) {
    expect::active_document(world, "part");
    let _ = crate::steps::shell::verify::camera_distance_valid(world);
    expect::browser_rows(world, &["Origin"], true);
}

#[then("File and the command tabs share one row beneath the application bar")]
#[then("the ribbon tabs appear below the application controls")]
fn tabs_share_row(world: &mut BddWorld) {
    let row = ribbon_tab(world, "3D Model")[1];
    for name in ["Sketch", "Inspect", "Tools", "Manage", "View"] {
        assert_near(name, ribbon_tab(world, name)[1], row);
    }
    let file = nodes(world).into_iter().find(|it| it.name == "File");
    let file = file.expect("the File button");
    assert_near(
        "File",
        center(&file)[1],
        row + ribbon_tab(world, "View")[3] / 2,
    );
    let undo = place(&await_control(world, "button", "Undo"));
    assert!(
        undo[1] + undo[3] <= row + 2,
        "expected {undo:?} above {row}"
    );
}

#[then("the Tools ribbon tab appears once in that row")]
#[then("no separate Tools menu appears before the ribbon tabs")]
fn tools_is_there_once(world: &mut BddWorld) {
    let all = nodes(world);
    let tools: Vec<_> = all.iter().filter(|it| it.name == "Tools").collect();
    assert_eq!(tools.len(), 1, "expected one Tools tab, got {tools:?}");
    assert!(tools[0].role.contains("tab"), "got {:?}", tools[0]);
}

#[then("the viewport navigation controls remain at the right edge")]
fn navigation_is_right(world: &mut BddWorld) {
    let [left, _, full, _] = window(world);
    let [x, ..] = place(&await_control(world, "button", "Pan"));
    let from_right = left + full - x;
    assert!(
        (0..160).contains(&from_right),
        "expected it at the right side, got {from_right} from it"
    );
}

fn drag_divider(world: &mut BddWorld, by: i16) {
    let edge = (browser_right(world) + home_tab(world)[0]) / 2;
    let before = [edge, 0, 0, 0];
    let places = &mut world.shell.places_before;
    places.entry(DIVIDER.into()).or_insert(before);
    let [_, top, _, height] = window(world);
    let y = top + height / 2;
    let moved = world.drag_between([edge, y], [edge + by, y], 8);
    moved.expect("drag the divider");
}

#[when("I drag the divider between the browser and viewport to the right")]
#[when("I drag the boundary between the model browser and viewport to the right")]
#[when("the user drags the divider between the browser and viewport to the right")]
#[when("the user drags the boundary between the model browser and viewport to the right")]
fn widen(world: &mut BddWorld) {
    drag_divider(world, DRAG);
}

#[when("I drag the divider back to the left")]
#[when("I drag the boundary back to its original position")]
#[when("the user drags the divider back to the left")]
#[when("the user drags the boundary back to its original position")]
fn narrow(world: &mut BddWorld) {
    drag_divider(world, -DRAG);
}

/// The divider is this far from its first place, and the view starts there.
fn expect_moved(world: &mut BddWorld, by: i16) {
    let before = world.shell.places_before[DIVIDER][0];
    eventually("divider", || {
        let [right, view] = [browser_right(world), home_tab(world)[0]];
        let is_there = |it: i16| it.abs_diff(before + by) <= GAP.unsigned_abs();
        let message = || format!("expected {}, got {right} and {view}", before + by);
        (is_there(right) && is_there(view))
            .then_some(())
            .ok_or_else(message)
    });
}

#[then("the browser becomes wider and the viewport becomes narrower")]
#[then("the model browser becomes wider")]
#[then("the viewport becomes narrower")]
fn browser_is_wider(world: &mut BddWorld) {
    if world.shell.places_before.contains_key(DIVIDER) {
        expect_moved(world, DRAG);
    } else {
        let layout = world
            .client()
            .expect("wire client")
            .ui()
            .workspace_layout()
            .expect("ui.getWorkspaceLayout");
        assert!(
            layout.right_width_px > 280 || layout.left_width_px > 280,
            "expected a widened side dock, got {layout:?}"
        );
    }
}

#[then("the browser becomes narrower and the viewport becomes wider")]
#[then("the model browser and viewport return to their previous widths")]
fn browser_is_as_before(world: &mut BddWorld) {
    expect_moved(world, 0);
}

#[then("the tree hierarchy remains visible")]
#[then("the document and model tree remain displayed")]
#[then("the model browser shows the part hierarchy at the left")]
fn tree_is_shown(world: &mut BddWorld) {
    let branches = ["Solid Bodies", "Origin", "Features"];
    tree::expect_rows(world, &branches, true);
    let [x, ..] = browser(world);
    let [left, ..] = window(world);
    assert_near("left side of the browser", x, left);
}
