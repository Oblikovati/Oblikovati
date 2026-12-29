// SPDX-License-Identifier: GPL-2.0-only
//! A narrow window makes buttons of some panels, and puts the last tabs into a list.

use super::{
    checks::check,
    claims::{Claim, Display},
    drive, setup,
    view::RibbonView,
};
use crate::{
    steps::{
        expect,
        shell::{
            live_controls::{await_control, center, click, control, eventually, still_control},
            window_frame::LEAST,
        },
    },
    world::BddWorld,
};
use cucumber::{gherkin::Step, given, then, when};

/// The window refuses a smaller size.
const LEAST_WIDTH: i16 = LEAST[0];
const NOTCH: i16 = 60;
const ROUNDING: i16 = 4;
/// The button behind the last tab that has room.
const MORE_TABS: &str = ">>";
const HIDDEN_TAB: &str = "View";

/// Wait for the asked width, then until the ribbon has the same place two times.
fn await_width(world: &BddWorld, wanted: i16) -> RibbonView {
    let mut before = None;
    eventually("width of the window", || {
        let view = RibbonView::read(world)?;
        let [_, _, width, _] = world.window_bounds()?;
        if (width - wanted).abs() > ROUNDING {
            return Err(format!("expected {wanted} points, got {width}"));
        }
        let panels = view.panels();
        let rests = before.as_ref() == Some(&panels);
        before = Some(panels);
        rests
            .then_some(view)
            .ok_or_else(|| "expected the ribbon at rest".into())
    })
}

/// Make the window narrower step by step, as a user does with its edge.
fn narrow_until(world: &mut BddWorld, what: &str, is_ready: impl Fn(&RibbonView) -> bool) {
    let mut view = RibbonView::read(world).expect("accessible widgets");
    let [_, _, mut width, height] = world.window_bounds().expect("main window");
    while !is_ready(&view) {
        width -= NOTCH;
        assert!(
            width >= LEAST_WIDTH,
            "{what}: expected it in a wider window"
        );
        let size = [width, height].map(|it| it as u32);
        world.resize_window(size).expect("size of the window");
        view = await_width(world, width);
    }
}

fn is_button(view: &RibbonView, panel: &str) -> bool {
    let name = format!("{panel} panel");
    let mut buttons = view.ribbon_buttons().into_iter();
    buttons.any(|it| it.name == name)
}

fn has_tab(view: &RibbonView, tab: &str) -> bool {
    let mut tabs = view.nodes.iter().filter(|it| it.role == "tab");
    tabs.any(|it| it.name == tab)
}

const PANELS: [&str; 5] = ["Appearance", "Windows", "Options", "Modify", "Insert"];

fn panels_in(step: &Step) -> Vec<&'static str> {
    let mut panels = PANELS.to_vec();
    panels.retain(|it| step.value.contains(it));
    panels
}

#[given("the narrow window shows Appearance and Windows as compact panel buttons")]
#[given("the narrow window shows Options as a compact panel button")]
#[given("the narrow window shows Modify as a compact panel button")]
#[when("the user narrows the application window until Insert becomes a compact panel button")]
fn panels_are_buttons(world: &mut BddWorld, step: &Step) {
    let panels = panels_in(step);
    narrow_until(world, "small panels", |view| {
        panels.iter().all(|it| is_button(view, it))
    });
}

/// The scenario takes View from the list of the tabs without room, and its panels have more room
/// than its tab, thus the window must be narrow enough for both.
#[given("the narrow window shows Windows as a compact panel button")]
fn windows_and_its_tab_have_no_room(world: &mut BddWorld) {
    narrow_until(world, "a small panel and a hidden tab", |view| {
        is_button(view, "Windows") && !has_tab(view, HIDDEN_TAB)
    });
}

#[when("the user narrows the window until groups must compact")]
fn some_panel_is_button(world: &mut BddWorld) {
    // The few commands of Annotate have room in the smallest window, thus no group compacts there.
    drive::show_tab(world, "3D Model");
    narrow_until(world, "a small panel", |view| {
        let mut titles = view.panel_titles().into_iter();
        titles.any(|(node, _)| node.role == "button")
    });
}

#[given("the application window is narrow enough that View is outside the visible tab row")]
#[given("the narrow application window places View in the tab overflow menu")]
fn view_has_no_room(world: &mut BddWorld) {
    narrow_until(world, "a hidden tab", |view| !has_tab(view, HIDDEN_TAB));
}

#[given("View is active but outside the visible tab row because the window is narrow")]
fn front_tab_has_no_room(world: &mut BddWorld) {
    setup::establish_claims(world, vec![Claim::Tab(HIDDEN_TAB, true)]);
    view_has_no_room(world);
}

#[when("the user maximizes the application window")]
fn maximize(world: &mut BddWorld) {
    let [_, _, before, _] = world.window_bounds().expect("main window");
    click(world, "button", "Maximize");
    eventually("maximized window", || {
        let [_, _, now, _] = world.window_bounds()?;
        let message = || format!("expected more than {before} points, got {now}");
        (now > before).then_some(()).ok_or_else(message)
    });
}

#[when("the user clicks the compact Insert panel button")]
fn click_insert(world: &mut BddWorld) {
    click(world, "button", "Insert panel");
}

#[then("a temporary Insert panel opens below the ribbon with its commands")]
fn insert_is_open(world: &mut BddWorld) {
    check(world, &[Claim::Temporary(true)]);
    eventually("commands of Insert", || {
        let view = RibbonView::read(world)?;
        let some = !view.temporary_commands().is_empty();
        some.then_some(()).ok_or_else(|| "expected commands".into())
    });
}

#[then("the temporary panel closes and the compact Insert button remains visible")]
fn insert_is_closed(world: &mut BddWorld) {
    check(world, &[Claim::Temporary(false)]);
    let view = RibbonView::read(world).expect("accessible widgets");
    assert!(is_button(&view, "Insert"), "expected the button of Insert");
}

#[given("the Insert panel displays its commands directly at the wider window size")]
#[then("the Insert commands appear directly in the ribbon again")]
#[then("the Modify commands are displayed directly in the ribbon")]
fn panel_is_wide(world: &mut BddWorld, step: &Step) {
    for panel in panels_in(step) {
        check(world, &[Claim::Panel(panel, true)]);
        eventually("commands on the ribbon", || {
            let small = is_button(&RibbonView::read(world)?, panel);
            let message = || format!("{panel}: expected its commands, got a button");
            (!small).then_some(()).ok_or_else(message)
        });
    }
}

#[when("the user clicks the ribbon tab overflow control")]
#[when("the user opens the ribbon tab overflow menu")]
#[when("the user reopens the ribbon tab overflow menu")]
#[when("the user clicks the overflow control again")]
fn click_more_tabs(world: &mut BddWorld) {
    click(world, "button", MORE_TABS);
}

#[then("a menu lists the tabs that do not fit in the row, including View")]
fn hidden_tabs_are_listed(world: &mut BddWorld) {
    let _ = await_control(world, "list item", HIDDEN_TAB);
    let view = RibbonView::read(world).expect("accessible widgets");
    let rows = view.menu_rows().concat();
    let twice = rows.iter().find(|it| has_tab(&view, it));
    assert_eq!(twice, None, "row of a tab that has room, in {rows:?}");
}

#[when("the user selects View from the overflow menu")]
#[when("the user opens the tab overflow menu and selects View")]
#[when("the user selects View from the tab overflow menu")]
fn choose_hidden_tab(world: &mut BddWorld) {
    if control(world, "list item", HIDDEN_TAB).is_err() {
        click_more_tabs(world);
    }
    click(world, "list item", HIDDEN_TAB);
}

#[then("the overflow menu closes")]
fn tab_menu_is_closed(world: &mut BddWorld) {
    expect::menu_open(world, false);
}

fn shows_view_commands(world: &mut BddWorld) {
    let shown = Claim::Panel("Windows", true);
    check(world, &[shown, Claim::Panel("Options", false)]);
}

#[then("the View command groups remain displayed")]
#[then("the View ribbon groups are displayed")]
fn view_commands_stay(world: &mut BddWorld) {
    shows_view_commands(world);
}

#[then("the overflow menu closes and the View command groups remain displayed")]
#[then("the menu closes and the View command groups replace the Manage command groups")]
fn menu_is_closed_with_view(world: &mut BddWorld) {
    tab_menu_is_closed(world);
    shows_view_commands(world);
    check(world, &[Claim::Panel("Insert", false)]);
}

#[then("Tools becomes active and its command groups replace the View groups")]
fn tools_replace_view(world: &mut BddWorld) {
    let options = Claim::Panel("Options", true);
    let windows = Claim::Panel("Windows", false);
    check(world, &[Claim::Tab("Tools", true), options, windows]);
}

#[then("View remains outside the visible tab row at this window width")]
fn view_stays_hidden(world: &mut BddWorld) {
    let view = RibbonView::read(world).expect("accessible widgets");
    assert!(!has_tab(&view, HIDDEN_TAB), "expected no room for View");
}

#[then("View is visible and active in the tab row")]
#[then("View is visible as the active tab")]
fn view_has_room(world: &mut BddWorld) {
    check(world, &[Claim::Tab(HIDDEN_TAB, true)]);
}

#[then("its command groups and the part remain visible")]
fn view_and_part(world: &mut BddWorld) {
    shows_view_commands(world);
    check(world, &[Claim::Part, Claim::Display(Display::Full)]);
}

#[given("`fixtures/cad/docking-visible-solid-current.opd` is open in a wide restored window")]
fn part_in_wide_window(world: &mut BddWorld) {
    let part = "fixtures/cad/docking-visible-solid-current.opd";
    crate::steps::shell::shared::open_fixture_live(world, part);
}

const SEEN_TABS: [&str; 6] = ["3D Model", "Sketch", "Tools", "Manage", "View", "Annotate"];
/// More free room than this must have the commands of a small panel.
const FREE_ROOM: i16 = 120;

fn ribbon_of(world: &mut BddWorld, tab: &'static str) -> RibbonView {
    drive::show_tab(world, tab);
    // The commands of the new tab come some frames after its title.
    check(world, &[Claim::Display(Display::Full)]);
    let [_, _, width, _] = world.window_bounds().expect("main window");
    await_width(world, width)
}

fn height_key(tab: &str) -> String {
    format!("ribbon of the tab {tab}")
}

#[when("the user switches across the 3D Model, Sketch, Tools, Manage, View, and Annotate tabs")]
fn see_each_tab(world: &mut BddWorld) {
    for tab in SEEN_TABS {
        let view = ribbon_of(world, tab);
        let place = view.named("Ribbon").and_then(|it| it.bounds);
        let place = place.expect("the ribbon in the window");
        world.shell.places_before.insert(height_key(tab), place);
    }
}

#[then(
    "the ribbon tab strip and command area retain the same height on every tab without vertical shift or a horizontal scrollbar"
)]
fn heights_are_equal(world: &mut BddWorld) {
    let first = world.shell.places_before[&height_key(SEEN_TABS[0])];
    for tab in SEEN_TABS {
        let place = world.shell.places_before[&height_key(tab)];
        assert_eq!(place, first, "place of the ribbon on the tab {tab}");
        let view = ribbon_of(world, tab);
        let right = first[0] + first[2];
        let far = view
            .panels()
            .into_iter()
            .find(|(_, it)| it[0] + it[2] > right);
        assert_eq!(far, None, "panel behind the right end {right}, on {tab}");
    }
}

fn assert_no_early_button(view: &RibbonView, tab: &str) {
    let panels = view.panel_titles();
    let small = panels.iter().find(|it| it.0.role == "button");
    let small = small.map(|(node, place)| (&*node.name, place));
    let ribbon = view.named("Ribbon").and_then(|it| it.bounds);
    let [x, _, width, _] = ribbon.expect("the ribbon in the window");
    let last = panels.iter().map(|(_, it)| it[0] + it[2]).max();
    let free = x + width - last.expect("a panel on the ribbon");
    assert!(
        small.is_none() || free <= FREE_ROOM,
        "{tab}: {small:?} is a button beside {free} free points"
    );
}

#[then(
    "ribbon groups remain expanded whenever their combined width fits within the available ribbon width"
)]
fn no_tab_has_early_buttons(world: &mut BddWorld) {
    for tab in SEEN_TABS {
        let view = ribbon_of(world, tab);
        assert_no_early_button(&view, tab);
    }
}

#[when("the user switches to the Sketch tab at wide desktop width")]
fn show_sketch_tab(world: &mut BddWorld) {
    drive::show_tab(world, "Sketch");
}

#[then(
    "ribbon panels remain expanded whenever sufficient width exists and do not prematurely collapse trailing groups while more than 120px of empty ribbon remains"
)]
fn sketch_has_no_early_buttons(world: &mut BddWorld) {
    let view = ribbon_of(world, "Sketch");
    assert_no_early_button(&view, "Sketch");
}

/// The menu opens at the right end of the window, thus it must move to the left to have room.
#[then(
    "the trailing ribbon display control menu opens clamped within the application window bounds"
)]
fn display_menu_has_room(world: &mut BddWorld) {
    let button = await_control(world, "button", "Ribbon Display Options");
    world.click_at(center(&button)).expect("open the menu");
    // The rows get their places in the second frame of the menu.
    let row = still_control(world, "list item", "Minimize to Panel Buttons");
    let [left, _, width, _] = world.window_bounds().expect("main window");
    let [x, _, own, _] = row.bounds.expect("place of the row");
    assert!(
        x >= left && x + own <= left + width,
        "row {:?} in the window {left} + {width}",
        row.bounds
    );
}
