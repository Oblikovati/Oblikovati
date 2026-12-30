// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the left dock: their tabs, the menu that adds them, and the User Interface menu.

use super::{docking, layout, search, tree};
use crate::{
    steps::{
        expect,
        shell::live_controls::{
            await_absent, await_control, click, click_menu_row, control, eventually, expect_mark,
        },
    },
    wait::wait_for,
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_bdd_core::steps::shell::live_controls::PATIENCE;

const MODEL: &str = "Model";
const LOG: &str = "Log";
const ADD: &str = "Open dockable windows";
const INTERFACE: &str = "User Interface";
const BROWSER_ROW: &str = "Model Browser";
/// The middle of the close mark of a tab, from the right side of the tab.
const CLOSE: i16 = 10;
/// The control that adds a panel is not farther than this from the corner of the workspace.
const CORNER: i16 = 60;

/// Close a panel with the mark on its tab, which is there while the tab is in front.
fn close_tab(world: &mut BddWorld, name: &str) {
    layout::change_layout(world);
    // A second click on the tab in front could be a double-click, thus it gets none.
    if !await_control(world, "tab", name).checked {
        click(world, "tab", name);
    }
    let tab = await_control(world, "tab", name).bounds;
    let [x, y, width, height] = tab.expect("a tab on the screen");
    let mark = [x + width - CLOSE, y + height / 2];
    world.click_at(mark).expect("click the close mark");
}

/// One tab is in front and the other one stays beside it in the same dock.
fn expect_front(world: &BddWorld, front: &str, behind: &str) {
    eventually("tab in front", || {
        let [first, second] = [front, behind].map(|it| await_control(world, "tab", it));
        let row = |it: &crate::a11y::A11yNode| it.bounds.map(|it| it[1]);
        let is_right = first.checked && !second.checked && row(&first) == row(&second);
        let message = || format!("expected {front} in front, got {first:?} and {second:?}");
        is_right.then_some(()).ok_or_else(message)
    });
}

#[given("Model and Log occupy one dock tab bar with Log active")]
fn log_starts_in_front(world: &mut BddWorld) {
    add_log(world);
    expect_front(world, LOG, MODEL);
}

#[when("the user clicks the search icon in that dock tab bar")]
fn click_search(world: &mut BddWorld) {
    click(world, "button", "Find in Model Browser");
}

#[then("Model becomes active and its empty search field has keyboard focus")]
fn empty_field_has_focus(world: &mut BddWorld) {
    field_has_focus(world, String::new());
}

#[then(expr = "Model becomes active with {string} still in the focused search field")]
fn field_has_focus(world: &mut BddWorld, query: String) {
    expect_front(world, MODEL, LOG);
    expect::field_value(world, search::FIELD, &query);
    eventually("field with the focus", || {
        let field = await_control(world, "text", search::FIELD);
        let message = || format!("expected the keyboard focus, got {field:?}");
        field.focused.then_some(()).ok_or_else(message)
    });
}

#[then("the Find criteria dialog remains closed")]
fn find_is_closed(world: &mut BddWorld) {
    expect::dialog_absent(world, "Find");
}

#[when(expr = "the user types {string} without clicking another control")]
fn write_at_focus(world: &mut BddWorld, text: String) {
    search::write_query(world, &text);
}

#[when("the user switches to Log and clicks the dock tab bar search icon again")]
fn search_from_log(world: &mut BddWorld) {
    click(world, "tab", LOG);
    expect_front(world, LOG, MODEL);
    click_search(world);
}

#[when("the user selects the browser tab's close control")]
#[when("I select the browser tab's close control")]
fn close_browser(world: &mut BddWorld) {
    close_tab(world, MODEL);
}

#[then("the browser tree is hidden")]
#[then("the model browser is hidden")]
fn browser_is_closed(world: &mut BddWorld) {
    await_absent(world, "tab", MODEL);
    tree::expect_none(world);
}

#[then("the drawing occupies the space previously used by the browser")]
#[then("the viewport extends into the space it occupied")]
#[then("the drawing area extends into the space it occupied")]
#[then("the viewport occupies the space previously used by the docked browser")]
#[then("the sketch viewport extends into the freed space")]
fn view_is_wide(world: &mut BddWorld) {
    docking::view_is_wide(world);
}

#[then("a plus control remains at the upper left of the workspace")]
#[then("a panel-add control remains at the upper left of the workspace")]
fn add_control_is_shown(world: &mut BddWorld) {
    let [left, ..] = layout::window(world);
    let top = layout::ribbon_end(world);
    let place = await_control(world, "button", ADD).bounds;
    let [x, y, ..] = place.expect("a control on the screen");
    let is_there = x - left < CORNER && y - top < CORNER;
    assert!(is_there, "expected it at {left}, {top}, got {place:?}");
}

#[when("the user opens the plus control")]
#[when("I open the plus control")]
#[when("the user opens the panel-add control")]
fn open_panel_menu(world: &mut BddWorld) {
    click(world, "button", ADD);
}

#[then("the panel list offers Model Browser")]
fn browser_is_offered(world: &mut BddWorld) {
    tree::expect_menu(world, &[BROWSER_ROW]);
}

#[when("the user selects Model Browser")]
#[when("I select Model Browser")]
fn add_browser(world: &mut BddWorld) {
    layout::change_layout(world);
    click_menu_row(world, BROWSER_ROW);
}

#[then("the model browser returns to the left of the workspace")]
#[then("the browser returns to the left")]
#[then("the model browser returns to the left")]
#[then("the browser docks at the left edge")]
#[then("the drawing browser docks on the left")]
fn browser_is_left(world: &mut BddWorld) {
    docking::is_left(world);
}

#[then("the drawing browser docks on the right")]
fn browser_is_right(world: &mut BddWorld) {
    docking::is_right(world);
}

#[then("the browser floats over the drawing sheet")]
#[then("the browser remains floating over the sheet")]
fn browser_floats(world: &mut BddWorld) {
    docking::is_floating(world);
}

#[when("the user drags the browser header into the drawing area")]
#[when("I drag the browser header into the drawing area")]
fn drag_free(world: &mut BddWorld) {
    docking::float(world);
}

#[given("the drawing browser floats over the drawing sheet")]
fn browser_starts_free(world: &mut BddWorld) {
    docking::float(world);
    docking::is_floating(world);
}

#[when("the user drags the drawing browser header to the right edge of the workspace")]
#[when("I drag the drawing browser header to the right edge of the workspace")]
fn drag_right(world: &mut BddWorld) {
    docking::dock_right(world);
}

#[when("the user drags the drawing browser header to the left edge of the workspace")]
#[when("I drag the drawing browser header to the left edge of the workspace")]
fn drag_left(world: &mut BddWorld) {
    docking::dock_left(world);
}

#[given("its browser is docked to the left of the drawing")]
#[given("its model browser is docked on the left")]
#[given("the drawing browser is docked on the left")]
#[given("its Model browser is docked on the left")]
#[given("the model browser is visible at the left of the workspace")]
#[given("the model browser is docked to the left edge of the workspace")]
#[given("the model browser is docked to the left of the viewport")]
#[given("the model browser is docked at the left")]
#[given("the model browser is visible")]
pub(in crate::steps::shell) fn browser_starts_left(world: &mut BddWorld) {
    start_shown(world);
    // A log panel that a scenario before added keeps the dock open without the browser (#4429).
    if control(world, "tab", LOG).is_ok() {
        close_tab(world, LOG);
        await_absent(world, "tab", LOG);
        start_shown(world);
    }
    // The application keeps the place of the browser from the scenario before.
    if !docking::starts_left(world) {
        docking::dock_left(world);
    }
    docking::is_left(world);
}

/// Open the browser when it is closed. A window that just opened has no tabs in its first frames.
fn start_shown(world: &mut BddWorld) {
    if wait_for(PATIENCE, || control(world, "tab", MODEL).ok()).is_none() {
        open_panel_menu(world);
        click_menu_row(world, BROWSER_ROW);
    }
    let tab = await_control(world, "tab", MODEL);
    if !tab.checked {
        click(world, "tab", MODEL);
    }
}

#[given("an additional log panel is available in the browser's plus menu")]
fn log_is_available(world: &mut BddWorld) {
    open_panel_menu(world);
    tree::expect_menu(world, &["Log Panel"]);
    tree::close_menus(world);
}

#[when("the user adds the log panel from the plus menu")]
#[when("I add the log panel from the plus menu")]
pub(in crate::steps::shell) fn add_log(world: &mut BddWorld) {
    layout::change_layout(world);
    open_panel_menu(world);
    click_menu_row(world, "Log Panel");
}

#[then("the log panel becomes active in the same dock")]
#[then("the log area is displayed in the dock")]
#[then("the Model browser remains available as a tab")]
fn log_is_in_front(world: &mut BddWorld) {
    expect_front(world, LOG, MODEL);
}

#[when("the user selects the Model browser tab")]
#[when("I select the Model browser tab")]
fn choose_browser_tab(world: &mut BddWorld) {
    click(world, "tab", MODEL);
}

#[when("the user selects the log panel tab")]
#[when("I select the log panel tab")]
fn choose_log_tab(world: &mut BddWorld) {
    click(world, "tab", LOG);
}

#[when("the user closes the log panel tab")]
#[when("I close the log panel tab")]
fn close_log(world: &mut BddWorld) {
    close_tab(world, LOG);
}

#[then("the Model browser is displayed")]
fn browser_is_shown(world: &mut BddWorld) {
    await_absent(world, "tab", LOG);
    let tab = await_control(world, "tab", MODEL);
    assert!(tab.checked, "expected Model in front, got {tab:?}");
}

#[given("the View ribbon tab is active")]
fn view_tab_is_active(world: &mut BddWorld) {
    click(world, "tab", "View");
    eventually("View tab", || {
        let tab = control(world, "tab", "View")?;
        let message = || format!("expected View in front, got {tab:?}");
        tab.checked.then_some(()).ok_or_else(message)
    });
}

#[when("the user opens the User Interface menu")]
#[when("the user opens the User Interface menu from the View ribbon tab")]
#[when("I open the User Interface menu from the View ribbon tab")]
#[when("the user reopens the User Interface menu")]
fn open_interface_menu(world: &mut BddWorld) {
    tree::close_menus(world);
    click(world, "tab", "View");
    click(world, "button", INTERFACE);
    tree::expect_menu(world, &[BROWSER_ROW]);
}

#[when("the user clears the Model Browser option")]
#[when("I clear the Model Browser option")]
#[when("the user selects the Model Browser option again")]
#[when("I select the Model Browser option again")]
fn switch_browser(world: &mut BddWorld) {
    layout::change_layout(world);
    click_menu_row(world, BROWSER_ROW);
}

#[then("the Model Browser option is unchecked")]
fn browser_row_is_off(world: &mut BddWorld) {
    expect_mark(world, BROWSER_ROW, false);
}

#[then("the Model Browser option is checked")]
fn browser_row_is_on(world: &mut BddWorld) {
    expect_mark(world, BROWSER_ROW, true);
}

#[then(
    "the viewport orientation control, navigation bar, status bar, document tabs, marking menu and model browser are checked"
)]
fn shown_regions_are_on(world: &mut BddWorld) {
    for row in [
        "ViewCube",
        "Navigation Bar",
        "Status Bar",
        "Document Tabs",
        "Marking Menu",
        BROWSER_ROW,
    ] {
        expect_mark(world, row, true);
    }
}

#[then(
    "the menu lists the viewport orientation control, navigation bar, contextual command toolbar, status bar, document tabs, marking menu, model browser, rule log, rule automation and favorites"
)]
fn menu_lists_regions(world: &mut BddWorld) {
    tree::expect_menu(
        world,
        &[
            "ViewCube",
            "Navigation Bar",
            "Mini-Toolbar",
            "Status Bar",
            "Document Tabs",
            "Marking Menu",
            BROWSER_ROW,
            "Rule Log",
            "Rule Automation",
            "Favorites",
        ],
    );
}

#[then("the contextual command toolbar, rule log, rule automation and favorites are unchecked")]
fn hidden_regions_are_off(world: &mut BddWorld) {
    for row in ["Mini-Toolbar", "Rule Log", "Rule Automation", "Favorites"] {
        expect_mark(world, row, false);
    }
}
