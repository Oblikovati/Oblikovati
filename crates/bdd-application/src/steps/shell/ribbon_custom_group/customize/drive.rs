// SPDX-License-Identifier: GPL-2.0-only
//! Mouse and keyboard work in the Customize dialog.

use super::view::{CustomizeView, check, dialog_button, same};
use crate::{
    a11y::A11yNode,
    steps::shell::{
        live_controls::{click, click_node, control, eventually},
        shared as ops,
    },
    world::BddWorld,
    world_widgets::widget_center,
};

/// Open the dialog from the ribbon tab `tab`, as a user does.
///
/// Only the Tools tab has a button for the dialog; each other tab has the menu of a panel title.
pub(super) fn open_from(world: &mut BddWorld, tab: &str) {
    ops::ensure_live_part(world);
    show_ribbon_tab(world, tab);
    if tab == "Tools" {
        click(world, "button", "Customize");
    } else {
        open_panel_menu(world, first_panel(world));
        ops::click_control(world, "Customize User Commands");
    }
    wait_open(world);
}

pub(super) fn wait_open(world: &BddWorld) {
    eventually("Customize dialog", || control(world, "dialog", "Customize"));
}

pub(super) fn show_ribbon_tab(world: &mut BddWorld, tab: &str) {
    click(world, "tab", tab);
    eventually("ribbon tab", || {
        let node = control(world, "tab", tab)?;
        let shown = node.checked.then_some(());
        shown.ok_or_else(|| format!("tab {tab:?}: expected it in front"))
    });
}

fn first_panel(world: &BddWorld) -> String {
    eventually("ribbon panel title", || {
        let nodes = world.query_widgets()?;
        let title = |node: &&A11yNode| node.name.ends_with(" panel") && node.bounds.is_some();
        let found = nodes.iter().find(title).map(|node| node.name.clone());
        found.ok_or_else(|| "expected a panel title in the ribbon, got none".to_owned())
    })
}

pub(super) fn open_panel_menu(world: &mut BddWorld, title: impl AsRef<str>) {
    ops::right_click_control(world, title.as_ref());
}

/// Click a button of the dialog; "Close" and "Cancel" are also the names of other controls.
pub(super) fn press(world: &mut BddWorld, name: &str) {
    let node = eventually("button of the dialog", || {
        let button = dialog_button(world, name)?;
        let ready = button.enabled.then_some(button);
        ready.ok_or_else(|| format!("button {name:?}: expected it to be enabled"))
    });
    click_node(world, &node);
}

pub(super) fn wait_closed(world: &BddWorld) {
    eventually("closed Customize dialog", || {
        let open = control(world, "dialog", "Customize").is_ok();
        let gone = (!open).then_some(());
        gone.ok_or_else(|| "expected the dialog to be closed, but it is open".to_owned())
    });
}

/// Close the dialog and discard what is not applied.
pub(super) fn close(world: &mut BddWorld) {
    press(world, "Close");
    wait_closed(world);
}

/// Open one of the lists at the top of the dialog and choose `row`.
fn choose(world: &mut BddWorld, list: &str, row: &str) {
    if choice_row(world, list, row).is_err() {
        open_list(world, list);
    }
    let choice = still_row(world, list, row);
    world.scroll_into_view(choice).expect("show the row");
    let choice = still_row(world, list, row);
    click_node(world, &choice);
    // The next step must not find the rows of this list and take it for open.
    eventually("closed list", || match choice_row(world, list, row) {
        Ok(open) => Err(format!("list {list:?}: expected it closed, got {open:?}")),
        Err(_) => Ok(()),
    });
}

/// An open list scrolls to its selected row in its first frames, thus a row has its place only when
/// two readings agree. A click on the first place selected the row that came there (#4429).
fn still_row(world: &BddWorld, list: &str, row: &str) -> A11yNode {
    let mut before = None;
    eventually("row at rest in the open list", || {
        let node = choice_row(world, list, row)?;
        let last = before.replace(node.bounds);
        let is_still = last == Some(node.bounds);
        let message = format!(
            "row {row:?}: expected it at {last:?}, got {:?}",
            node.bounds
        );
        is_still.then_some(node).ok_or(message)
    })
}

pub(super) fn open_list(world: &mut BddWorld, list: &str) {
    let node = eventually("list of the dialog", || {
        let view = CustomizeView::read(world)?;
        let found = view
            .nodes
            .iter()
            .find(|it| it.name == list && !it.value.is_empty());
        found
            .cloned()
            .ok_or_else(|| format!("list {list:?}: expected it in the dialog"))
    });
    click_node(world, &node);
}

/// The rows of an open list directly follow the node of the list.
pub(super) fn open_rows(view: &CustomizeView, list: &str) -> Vec<A11yNode> {
    let mut rows = view
        .nodes
        .iter()
        .skip_while(|it| it.name != list || it.value.is_empty());
    rows.next();
    rows.take_while(|it| it.role == "list item")
        .cloned()
        .collect()
}

fn choice_row(world: &BddWorld, list: &str, row: &str) -> Result<A11yNode, String> {
    let rows = open_rows(&CustomizeView::read(world)?, list);
    let found = rows.iter().find(|it| it.name == row).cloned();
    let names: Vec<_> = rows.iter().map(|it| &it.name).collect();
    found.ok_or_else(|| format!("open list {list:?}: expected {row:?}, got {names:?}"))
}

pub(super) const CATEGORY: &str = "Available commands";
pub(super) const TARGET: &str = "Custom panel";

pub(super) fn choose_category(world: &mut BddWorld, category: &str) {
    choose(world, CATEGORY, category);
    check(world, "command category", |view| {
        same(&*view.category, category)
    });
}

pub(super) fn choose_target(world: &mut BddWorld, target: &str) {
    choose(world, TARGET, target);
    check(world, "custom panel", |view| same(&*view.target, target));
}

/// What the pointer does on a row.
#[derive(Clone, Copy)]
pub(super) enum Press {
    Click,
    DoubleClick,
    RightClick,
    Hover,
}

fn point(world: &mut BddWorld, node: A11yNode, press: Press) {
    let node = world.scroll_into_view(node).expect("show the row");
    let at = widget_center(&node, &node.name).expect("a row with an area");
    let done = match press {
        Press::Click => world.click_at(at),
        Press::DoubleClick => world.double_click_at(at),
        Press::RightClick => world.right_click_at(at),
        Press::Hover => world.hover_at(at),
    };
    done.unwrap_or_else(|cause| panic!("row {:?}: {cause}", node.name));
    std::thread::sleep(std::time::Duration::from_millis(80));
}

pub(super) fn point_at_source(world: &mut BddWorld, name: &str, press: Press) {
    let row = eventually("available command", || {
        Ok(CustomizeView::read(world)?.source_row(name)?.node.clone())
    });
    point(world, row, press);
}

pub(super) fn point_at_staged(world: &mut BddWorld, name: &str, press: Press) {
    let row = eventually("staged command", || {
        Ok(CustomizeView::read(world)?.staged_row(name)?.node.clone())
    });
    point(world, row, press);
}

/// Stage each row with the transfer button.
pub(super) fn add(world: &mut BddWorld, names: &[&str]) {
    for name in names {
        let before = CustomizeView::read(world)
            .expect("Customize dialog")
            .staged
            .len();
        point_at_source(world, name, Press::Click);
        press(world, "Add to panel");
        check(world, "staged row", |view| {
            same(view.staged.len(), before + 1)
        });
    }
}

/// Put a command in the custom panel of the Tools tab, as a user does it in the dialog.
pub(crate) fn add_user_command(world: &mut BddWorld, name: &str) {
    open_from(world, "Tools");
    add(world, &[name]);
    press(world, "OK");
    wait_closed(world);
}

pub(super) fn remove(world: &mut BddWorld, names: &[&str]) {
    for name in names {
        let before = CustomizeView::read(world)
            .expect("Customize dialog")
            .staged
            .len();
        point_at_staged(world, name, Press::Click);
        press(world, "Remove from panel");
        check(world, "staged row", |view| {
            same(view.staged.len(), before - 1)
        });
    }
}

/// Set the check box `option` ("Large" or "Text") of one staged row.
pub(super) fn set_option(world: &mut BddWorld, name: &str, option: &str, on: bool) {
    let read = |view: &CustomizeView| -> Result<A11yNode, String> {
        let row = view.staged_row(name)?;
        let cell = if option == "Large" {
            &row.large
        } else {
            &row.text
        };
        Ok(cell.clone())
    };
    let cell = eventually("option of a staged row", || {
        read(&CustomizeView::read(world)?)
    });
    if cell.checked != on {
        click_node(world, &cell);
    }
    check(world, "option", |view| same(read(view)?.checked, on));
}
