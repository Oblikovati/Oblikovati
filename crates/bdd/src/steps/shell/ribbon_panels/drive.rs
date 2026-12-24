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

fn view(world: &BddWorld) -> RibbonView {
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

pub(super) fn close_selector(world: &mut BddWorld) {
    click(world, "button", SELECTOR);
    check(world, &[Claim::List(false)]);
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

pub(super) fn open_title_menu(world: &mut BddWorld, panel: &str) {
    remember(world);
    ops::right_click_control(world, &format!("{panel} panel"));
    check(world, &[Claim::Menu(true)]);
}

pub(super) fn open_tab_menu(world: &mut BddWorld, tab: &str) {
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
    if view(world).list().is_none() {
        open_selector(world);
    }
    if holds(world, &view(world), &Claim::Checked(panel, on)).is_err() {
        choose_panel(world, panel);
    }
    if view(world).list().is_some() {
        check(world, &[Claim::Checked(panel, on)]);
    }
}

pub(super) fn open_area(world: &mut BddWorld, panel: &str) {
    remember(world);
    click(world, "button", &format!("More {panel} commands"));
}

pub(super) fn click_pin(world: &mut BddWorld) {
    click(world, "button", "Pin");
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

pub(super) fn set_display(world: &mut BddWorld, display: Display) {
    let row = match display {
        Display::Tabs => "Minimize to Tabs",
        Display::Titles => "Minimize to Panel Titles",
        Display::Buttons => "Minimize to Panel Buttons",
        // The control goes back to the full ribbon from each other form.
        Display::Full => {
            click(world, "button", "Ribbon Display");
            return check(world, &[Claim::Display(display)]);
        }
    };
    click(world, "button", "Ribbon Display Options");
    click(world, "list item", row);
    check(world, &[Claim::Display(display)]);
}

/// A click in the free part of the view, away from the model and from each open list.
pub(crate) fn click_free_space(world: &mut BddWorld) {
    let window = world.shell.os_window.as_ref().expect("main window");
    let [x, y, width, height] = window.bounds;
    let free = [x + width * 9 / 10, y + height * 8 / 10];
    world
        .click_at(free)
        .expect("click the free part of the view");
}
