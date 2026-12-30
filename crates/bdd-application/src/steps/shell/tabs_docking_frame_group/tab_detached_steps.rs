// SPDX-License-Identifier: GPL-2.0-only
//! Steps for a drawing that the user moved out of the tab strip into its own window (#4421).

use super::{ops, tab_driver as tabs};
use crate::{a11y::A11yNode, input::OsWindowInfo, world::BddWorld};
use cucumber::{given, then, when};
use tabs::OpenTab;

const DRAG_STEPS: usize = 24;
/// Paper is almost white; the area around it and the controls are not.
const PAPER: u8 = 235;
/// The tabs that only one kind of document has. A part and a drawing both have an Annotate tab.
const PART_TABS: &[&str] = &["3D Model", "Sketch"];
const DRAWING_TABS: &[&str] = &["Place Views"];

#[cfg(target_os = "linux")]
fn windows(world: &BddWorld) -> Result<Vec<OsWindowInfo>, String> {
    crate::input_windows::windows_of_process(world.app()?.pid())
}

#[cfg(not(target_os = "linux"))]
fn windows(_world: &BddWorld) -> Result<Vec<OsWindowInfo>, String> {
    Err("windows of the application: expected an X11 display".into())
}

#[cfg(target_os = "linux")]
fn pixels(window: &OsWindowInfo) -> Result<Vec<[u8; 3]>, String> {
    crate::input_windows::window_pixels(window)
}

#[cfg(not(target_os = "linux"))]
fn pixels(window: &OsWindowInfo) -> Result<Vec<[u8; 3]>, String> {
    Err(format!("pixels of {window:?}: expected an X11 display"))
}

#[cfg(target_os = "linux")]
fn is_on_top(window: &OsWindowInfo, place: [i16; 2]) -> Result<bool, String> {
    Ok(crate::input_windows::windows_at(place)?.contains(&window.window_id))
}

#[cfg(not(target_os = "linux"))]
fn is_on_top(window: &OsWindowInfo, place: [i16; 2]) -> Result<bool, String> {
    Err(format!("{window:?} at {place:?}: expected an X11 display"))
}

/// The two windows cover each other. A person takes the necessary one from the taskbar first.
fn bring_to_front(world: &BddWorld, window: &OsWindowInfo, place: [i16; 2]) {
    tabs::eventually("window on top", || {
        let _ = world.activate_window(window);
        is_on_top(window, place)?
            .then_some(())
            .ok_or_else(|| format!("expected {window:?} on top at {place:?}, got another window"))
    });
}

fn click_main_tab(world: &mut BddWorld, tab: &OpenTab) {
    let place = tabs::center(&tabs::tab_node(world, tab));
    bring_to_front(world, &main_window(world), place);
    tabs::click_tab(world, tab);
}

fn find_window(world: &BddWorld, title: impl Fn(&str) -> bool) -> Result<OsWindowInfo, String> {
    let shown = windows(world)?;
    let found = shown
        .iter()
        .filter(|window| title(&window.title))
        .max_by_key(|window| window.window_id)
        .cloned();
    found.ok_or_else(|| format!("expected a different window, got {shown:?}"))
}

fn main_window(world: &BddWorld) -> OsWindowInfo {
    tabs::eventually("main window", || {
        find_window(world, |title| title.contains("Oblikovati"))
    })
}

fn drawing(world: &BddWorld) -> OpenTab {
    tabs::opened_kind(world, "drawing")
}

fn drawing_window(world: &BddWorld) -> OsWindowInfo {
    let name = drawing(world).name;
    tabs::eventually("window of the drawing", || {
        find_window(world, |title| title == name)
    })
}

fn is_inside(node: &A11yNode, window: &OsWindowInfo) -> bool {
    let [x, y] = tabs::center(node);
    let [left, top, width, height] = window.bounds;
    (left..left + width).contains(&x) && (top..top + height).contains(&y)
}

/// The only tab of the drawing is in its own window, not in the main strip.
fn tab_in_own_window(world: &BddWorld) -> A11yNode {
    let name = drawing(world).name;
    let window = drawing_window(world);
    tabs::eventually("tab of the drawing window", || {
        let nodes = tabs::nodes(world);
        let mut own = nodes
            .iter()
            .filter(|node| node.role.contains("tab") && node.name == name);
        match (own.next(), own.next()) {
            (Some(tab), None) if is_inside(tab, &window) => Ok(tab.clone()),
            found => Err(format!("expected one tab in {window:?}, got {found:?}")),
        }
    })
}

fn detach_drawing(world: &mut BddWorld) {
    let target = drawing(world);
    let before: Vec<u32> = windows(world)
        .unwrap_or_default()
        .into_iter()
        .map(|window| window.window_id)
        .collect();
    let from = tabs::center(&tabs::tab_node(world, &target));
    let to = main_window(world).center();
    world
        .drag_between(from, to, DRAG_STEPS)
        .expect("drag the tab into the workspace");
    tabs::eventually("new detached drawing window", || {
        let shown = windows(world)?;
        shown
            .iter()
            .find(|window| window.title == target.name && !before.contains(&window.window_id))
            .cloned()
            .ok_or_else(|| {
                format!(
                    "expected a new {:?} window outside {before:?}, got {shown:?}",
                    target.name
                )
            })
    });
    let _ = tab_in_own_window(world);
}

fn assert_ribbon(world: &mut BddWorld, shown: &[&str], hidden: &[&str]) {
    for name in shown {
        let _ = tabs::await_control(world, "tab", name);
    }
    for name in hidden {
        tabs::await_absent(world, "tab", name);
    }
}

#[given("the drawing is active in the main document tab strip")]
fn drawing_is_in_the_main_strip(world: &mut BddWorld) {
    let drawing = drawing(world);
    tabs::make_active(world, &drawing);
    let tab = tabs::tab_node(world, &drawing);
    assert!(is_inside(&tab, &main_window(world)), "{tab:?}");
}

#[when("I drag the drawing tab from the strip into the workspace")]
#[when("the user drags the drawing tab from the strip into the workspace")]
#[given("the user drags its tab into the workspace to detach it into a separate window")]
#[given("the user drags the drawing tab into the workspace to detach it into a separate window")]
fn drag_the_drawing_out(world: &mut BddWorld) {
    detach_drawing(world);
}

#[given("a drawing is open in a separate window in the MCAD Software")]
fn a_drawing_has_its_own_window(world: &mut BddWorld) {
    ops::ensure_open_document(world, "drawing", "Drawing1");
    detach_drawing(world);
}

#[then("the drawing is displayed in a separate window with its own document tab")]
#[given("the drawing has a document tab in that window")]
fn drawing_window_has_its_tab(world: &mut BddWorld) {
    let _ = tab_in_own_window(world);
    let (main, own) = (main_window(world), drawing_window(world));
    assert_ne!(main.window_id, own.window_id, "{own:?}");
}

#[then("the drawing sheet remains visible in that window")]
fn drawing_window_shows_paper(world: &mut BddWorld) {
    let window = drawing_window(world);
    tabs::eventually("sheet in the drawing window", || {
        let shown = pixels(&window)?;
        let white = |pixel: &&[u8; 3]| pixel.iter().all(|channel| *channel > PAPER);
        let paper = shown.iter().filter(white).count();
        let most = paper > shown.len() / 3;
        most.then_some(())
            .ok_or_else(|| format!("{paper} of {} pixels are paper", shown.len()))
    });
}

#[then("the part remains open in the main workspace")]
#[given("a part is open in the main workspace")]
fn part_is_open_in_the_main_window(world: &mut BddWorld) {
    let part = tabs::opened_kind(world, "part");
    tabs::assert_open(world, &part);
    let tab = tabs::tab_node(world, &part);
    assert!(is_inside(&tab, &main_window(world)), "{tab:?}");
}

#[when("I select another open part tab in the main workspace")]
#[when("the user selects another open part tab in the main workspace")]
fn select_another_part(world: &mut BddWorld) {
    let rows = ops::list_documents(world);
    let other = rows.iter().find(|row| row.type_ == "part" && !row.active);
    let id = other.unwrap_or_else(|| panic!("expected a part in the background: {rows:?}"));
    let other = tabs::live_tab(world, id.id).expect("a listed document");
    click_main_tab(world, &other);
    world.shell.active_document_id = Some(other.id);
}

#[then("that part becomes active in the main workspace")]
fn selected_part_is_active(world: &mut BddWorld) {
    let id = world.shell.active_document_id.expect("the selected part");
    let part = tabs::live_tab(world, id).expect("the selected part is open");
    tabs::assert_active(world, &part);
    tabs::assert_browser_shows(world, &part);
}

#[then("the drawing remains open in its separate window")]
#[then("the detached drawing remains open")]
fn drawing_window_stays_open(world: &mut BddWorld) {
    tabs::await_absent(world, "list item", "Close Tabs");
    let _ = tab_in_own_window(world);
}

#[when("I open the detached drawing tab context menu")]
#[when("the user opens the detached drawing tab context menu")]
fn open_the_menu_of_the_drawing_window(world: &mut BddWorld) {
    let tab = tab_in_own_window(world);
    let place = tabs::center(&tab);
    bring_to_front(world, &drawing_window(world), place);
    world.right_click_at(place).expect("right-click the tab");
    let row = tabs::await_control(world, "list item", "Properties");
    assert!(is_inside(&row, &drawing_window(world)), "{row:?}");
}

#[given("the part context is active in the main workspace")]
#[when("I select the part tab in the main workspace")]
#[when("the user selects the part tab in the main workspace")]
fn select_the_part(world: &mut BddWorld) {
    let part = tabs::opened_kind(world, "part");
    click_main_tab(world, &part);
    tabs::assert_active(world, &part);
}

#[when("I click the detached drawing sheet")]
#[when("the user clicks the detached drawing sheet")]
fn click_the_sheet(world: &mut BddWorld) {
    let window = drawing_window(world);
    let place = window.center();
    bring_to_front(world, &window, place);
    world.click_at(place).expect("click the sheet");
}

#[then("the main application browser displays the drawing tree")]
fn browser_shows_the_drawing(world: &mut BddWorld) {
    let drawing = drawing(world);
    tabs::assert_active(world, &drawing);
    tabs::assert_browser_shows(world, &drawing);
}

#[then("the main application ribbon displays drawing-context tabs")]
fn ribbon_is_for_the_drawing(world: &mut BddWorld) {
    assert_ribbon(world, DRAWING_TABS, PART_TABS);
}

#[then("the main application browser displays the part tree")]
fn browser_shows_the_part(world: &mut BddWorld) {
    let part = tabs::opened_kind(world, "part");
    tabs::assert_browser_shows(world, &part);
}

#[then("the main application ribbon displays part-context tabs")]
fn ribbon_is_for_the_part(world: &mut BddWorld) {
    assert_ribbon(world, PART_TABS, DRAWING_TABS);
}
