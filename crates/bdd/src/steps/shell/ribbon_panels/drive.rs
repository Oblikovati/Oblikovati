// SPDX-License-Identifier: GPL-2.0-only
//! Mouse work on the ribbon, its lists, and its additional commands.

use super::{
    checks::{check, holds, remember},
    claims::{Claim, Display, Dock},
    view::RibbonView,
};
use crate::{
    steps::shell::{
        live_controls::{center, click, click_node, control, eventually},
        shared as ops,
    },
    world::BddWorld,
};

const SELECTOR: &str = "Ribbon panel selector";

pub(super) fn view(world: &BddWorld) -> RibbonView {
    RibbonView::read(world).expect("accessible widgets")
}

pub(super) fn show_tab(world: &mut BddWorld, tab: &'static str) {
    if view(world).tab() != Some(tab) {
        click(world, "tab", tab);
    }
    check(world, &[Claim::Tab(tab, true)]);
}

pub(super) fn click_selector(world: &mut BddWorld) {
    remember(world);
    click(world, "button", SELECTOR);
}

/// Open the list with the button at the end of the ribbon.
pub(super) fn open_selector(world: &mut BddWorld) {
    click_selector(world);
    check(world, &[Claim::List(true)]);
}

/// Open the context menu of the ribbon on a panel title, or on a tab when no title is there.
pub(super) fn open_menu(world: &mut BddWorld) {
    let titles = view(world).panels();
    let Some((name, _)) = titles.first() else {
        let tab = view(world).tab().expect("a ribbon tab in front").to_owned();
        return open_tab_menu(world, &tab);
    };
    open_title_menu(world, name);
}

/// The panels move while the first frames of a tab measure them.
fn await_rest(world: &BddWorld) {
    let mut before = Vec::new();
    eventually("panels at rest", || {
        let now = RibbonView::read(world)?.panels();
        let rests = now == before;
        before = now;
        rests
            .then_some(())
            .ok_or_else(|| "expected the panels at rest".into())
    });
}

pub(super) fn open_title_menu(world: &mut BddWorld, panel: &str) {
    await_rest(world);
    remember(world);
    ops::right_click_control(world, &format!("{panel} panel"));
    check(world, &[Claim::Menu(true)]);
}

pub(super) fn open_tab_menu(world: &mut BddWorld, tab: &str) {
    await_rest(world);
    remember(world);
    let node = eventually("ribbon tab", || control(world, "tab", tab));
    world.right_click_at(center(&node)).expect("open the menu");
    check(world, &[Claim::Menu(true)]);
}

/// Open Show Panels in the context menu, which opens first when it is closed.
pub(super) fn open_show_panels(world: &mut BddWorld) {
    if !view(world).has_context_menu() {
        open_menu(world);
    }
    click(world, "list item", "Show Panels");
    check(world, &[Claim::List(true)]);
}

/// Escape closes one menu at a time.
pub(super) fn close_menus(world: &mut BddWorld) {
    for _ in 0..4 {
        let current = view(world);
        let open_count = current.menu_rows().len();
        if open_count == 0 && !current.has_context_menu() && current.list().is_none() {
            break;
        }
        ops::tap_live_key(world, "Escape");
        eventually("closed menu level", || {
            let now = RibbonView::read(world)?;
            let reduced = now.menu_rows().len() < open_count
                || (open_count == 0 && !now.has_context_menu() && now.list().is_none());
            reduced
                .then_some(())
                .ok_or_else(|| format!("expected fewer than {open_count} open menus"))
        });
    }
    check(world, &[Claim::Menu(false)]);
}

/// Click the row of a panel in the open list; without a list, in Show Panels.
pub(super) fn choose_panel(world: &mut BddWorld, panel: &str) {
    if view(world).list().is_none() {
        open_show_panels(world);
    }
    remember(world);
    let row = eventually("panel list", || view(world).row(panel).cloned());
    click_node(world, &row);
    world.shell.rows_in_hand = vec![panel.to_owned()];
}

/// Choose the panel only when its mark is not yet right.
pub(super) fn set_panel(world: &mut BddWorld, panel: &'static str, on: bool) {
    if panel == "User Commands" && view(world).list().is_some() && view(world).row(panel).is_err() {
        close_menus(world);
    }
    if view(world).list().is_none() {
        // A minimized ribbon has no selector, and the selector intentionally hides
        // `User Commands` (see ribbon-panel-visibility), so use Show Panels for it.
        if panel != "User Commands" && view(world).named(SELECTOR).is_some() {
            open_selector(world);
        } else {
            open_show_panels(world);
        }
    }
    if holds(world, &view(world), &Claim::Checked(panel, on)).is_err() {
        choose_panel(world, panel);
    }
    if view(world).list().is_some() {
        check(world, &[Claim::Checked(panel, on)]);
    }
}

pub(super) fn open_area(world: &mut BddWorld, panel: &str) {
    // Each of these panels is on one tab only; the other panels are on the tab in front.
    match panel {
        "Options" | "Clipboard" => show_tab(world, "Tools"),
        "Constrain" => show_tab(world, "Sketch"),
        "Simplification" | "Work Features" => show_tab(world, "3D Model"),
        _ => {}
    }
    await_rest(world);
    remember(world);
    let arrow = format!("More {panel} commands");
    // A ribbon at a side shows the panel, with its arrow, only after a click on its button.
    if view(world).named(&arrow).is_none() {
        click(world, "button", &format!("{panel} panel"));
    }
    click(world, "button", &arrow);
}

pub(super) fn click_pin(world: &mut BddWorld) {
    click_pin_of(world, None);
}

pub(super) fn click_pin_of(world: &mut BddWorld, panel: Option<&str>) {
    // The window gets its height from its commands, thus the pin moves in the first frames.
    let mut before = None;
    let pin = eventually("pin at rest", || {
        let view = RibbonView::read(world)?;
        let pin = view.pin(panel)?.clone();
        let rests = before == Some(pin.bounds);
        before = Some(pin.bounds);
        rests
            .then_some(pin)
            .ok_or_else(|| "expected the pin at rest".into())
    });
    let on = pin.checked;
    click_node(world, &pin);
    eventually("pin", || {
        let now = RibbonView::read(world)?.pin(panel)?.checked;
        let message = || format!("expected the pin on = {}, got {now}", !on);
        (now != on).then_some(()).ok_or_else(message)
    });
}

/// Choose a row of the context menu, in one of its lists when `list` has a name.
pub(super) fn choose_in_menu(world: &mut BddWorld, list: Option<&str>, row: &str) {
    if !view(world).has_context_menu() {
        open_menu(world);
    }
    if let Some(list) = list {
        click(world, "list item", list);
    }
    click(world, "list item", row);
}

pub(super) fn set_dock(world: &mut BddWorld, dock: Dock) {
    match dock {
        Dock::Floating => choose_in_menu(world, None, "Undock Ribbon"),
        Dock::Top => choose_in_menu(world, Some("Docking Positions"), "Top"),
        Dock::Left | Dock::Side => choose_in_menu(world, Some("Docking Positions"), "Left"),
        Dock::Right => choose_in_menu(world, Some("Docking Positions"), "Right"),
    }
    check(world, &[Claim::Dock(dock)]);
}

/// The row of the display menu for a small form of the ribbon; the full form has no row.
fn row_of(display: Display) -> Option<&'static str> {
    match display {
        Display::Tabs => Some("Minimize to Tabs"),
        Display::Titles => Some("Minimize to Panel Titles"),
        Display::Buttons => Some("Minimize to Panel Buttons"),
        Display::Full => None,
    }
}

/// The control goes between the full ribbon and only this small form after its row is chosen,
/// also when it went through all forms before.
pub(super) fn set_policy(world: &mut BddWorld, small: Display) {
    let row = row_of(small).expect("a small form of the ribbon");
    click(world, "button", "Ribbon Display Options");
    click(world, "list item", row);
    check(world, &[Claim::Display(small)]);
}

pub(super) fn set_display(world: &mut BddWorld, display: Display) {
    let Some(row) = row_of(display) else {
        return show_full(world);
    };
    click(world, "button", "Ribbon Display Options");
    let cycles = eventually("display menu", || {
        control(world, "list item", "Cycle through All")
    });
    if cycles.checked {
        ops::tap_live_key(world, "Escape");
        return cycle_to(world, display);
    }
    click(world, "list item", row);
    check(world, &[Claim::Display(display)]);
}

/// The control goes to the next form of the ribbon, and each form has the full one behind it.
fn show_full(world: &mut BddWorld) {
    cycle_to(world, Display::Full);
}

/// A row of the menu ends the cycle through all forms, thus only the control keeps it.
fn cycle_to(world: &mut BddWorld, wanted: Display) {
    for _ in 0..4 {
        let form = view(world).display();
        if form == wanted {
            return;
        }
        click(world, "button", "Ribbon Display");
        eventually("next form of the ribbon", || {
            let now = view(world).display();
            let changed = (now != form).then_some(());
            changed.ok_or_else(|| format!("display of the ribbon: expected no longer {now:?}"))
        });
    }
    check(world, &[Claim::Display(wanted)]);
}

/// A point on the left face of the block, away from the lines of its visible sketch: a line that
/// lies on the face is nearer to the user, thus a click on it does not choose the face.
pub(crate) fn face_of_block(world: &BddWorld) -> [i16; 2] {
    let [x, y] = crate::steps::part::part_viewport_center(world);
    [x - 230, y - 70]
}

/// A click in the free part of the view, away from the model and from each open list.
pub(crate) fn click_free_space(world: &mut BddWorld) {
    let [x, y, width, height] = world
        .window_bounds()
        .unwrap_or_else(|_| world.shell.os_window.as_ref().expect("main window").bounds);
    let free = [x + width * 9 / 10, y + height * 8 / 10];
    world
        .click_at(free)
        .expect("click the free part of the view");
}
