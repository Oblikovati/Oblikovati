// SPDX-License-Identifier: GPL-2.0-only
//! The shortcut menu of a ribbon command: button size and the quick access toolbar.

use super::drive::{open_panel_menu, show_ribbon_tab};
use crate::{
    a11y::A11yNode,
    steps::{
        expect,
        shell::{
            live_controls::{await_absent, center, click, click_node, control, eventually},
            shared as ops,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const SHELL: &str = "Shell";
const ADD: &str = "Add to Quick Access Toolbar";
const REMOVE: &str = "Remove from Quick Access Toolbar";
/// A command below Shell or beside it, which moves when Shell becomes large.
const NEIGHBORS: [&str; 3] = ["Hole", "Fillet", "Chamfer"];

/// The buttons with this name, from the top of the window to the bottom.
fn buttons(world: &BddWorld, name: &str) -> Result<Vec<A11yNode>, String> {
    let nodes = world.query_widgets()?;
    let same =
        |node: &A11yNode| node.role == "button" && node.name == name && node.bounds.is_some();
    let mut found: Vec<_> = nodes.into_iter().filter(same).collect();
    found.sort_by_key(|node| node.bounds.map(|[_, y, _, _]| y));
    Ok(found)
}

/// The toolbar is above the ribbon tabs, thus the tabs separate the two buttons.
fn button(world: &BddWorld, name: &str, on_toolbar: bool) -> Result<A11yNode, String> {
    let tabs = center(&control(world, "tab", "3D Model")?)[1];
    let mut found = buttons(world, name)?.into_iter();
    let place = if on_toolbar {
        "quick access toolbar"
    } else {
        "ribbon"
    };
    let here = found.find(|node| (center(node)[1] < tabs) == on_toolbar);
    here.ok_or_else(|| format!("{name:?}: expected its button on the {place}"))
}

fn ribbon_button(world: &BddWorld, name: &str) -> A11yNode {
    eventually("ribbon button", || button(world, name, false))
}

fn size(node: &A11yNode) -> [i16; 2] {
    let [_, _, width, height] = node.bounds.expect("a button with an area");
    [width, height]
}

fn open_command_menu(world: &mut BddWorld, name: &str) {
    let node = ribbon_button(world, name);
    world
        .right_click_at(center(&node))
        .expect("open the shortcut menu");
    eventually("shortcut menu", || {
        control(world, "list item", "Move to Expanded Panel")
    });
}

fn viewport_center(world: &BddWorld) -> [i16; 2] {
    let window = world.shell.os_window.as_ref();
    window.expect("main window").center()
}

/// Escape closes one level: first the list of the sizes, then the menu of the command.
fn close_menu(world: &mut BddWorld) {
    if control(world, "list item", "Large").is_ok() {
        // The list opens again while the pointer is on its row in the first menu.
        let viewport = viewport_center(world);
        world.hover_at(viewport).expect("move the pointer away");
        ops::tap_live_key(world, "Escape");
        await_absent(world, "list item", "Large");
    }
    ops::tap_live_key(world, "Escape");
    expect::menu_open(world, false);
}

fn open_sizes(world: &mut BddWorld) {
    if control(world, "list item", "Button Size").is_err() {
        open_command_menu(world, SHELL);
    }
    click(world, "list item", "Button Size");
    eventually("button sizes", || control(world, "list item", "Large"));
}

fn choose_size(world: &mut BddWorld, size: &str) {
    if control(world, "list item", size).is_err() {
        open_sizes(world);
    }
    click(world, "list item", size);
}

fn expect_size_marked(world: &BddWorld, marked: &str, other: &str) {
    expect::widget_checked(world, &[marked], true);
    expect::widget_checked(world, &[other], false);
}

fn remember(world: &mut BddWorld) {
    for name in NEIGHBORS.into_iter().chain([SHELL]) {
        let place = ribbon_button(world, name)
            .bounds
            .expect("a button with an area");
        world.shell.places_before.insert(name.to_owned(), place);
    }
}

fn before(world: &BddWorld, name: &str) -> [i16; 4] {
    let place = world.shell.places_before.get(name).copied();
    place.unwrap_or_else(|| panic!("{name:?}: expected its place from the first step"))
}

#[given("\"Shell\" is a standard-sized button in the 3D Model \"Modify\" main panel")]
#[given("Shell uses the Standard button size in the Modify panel")]
#[given("Shell is displayed at Standard button size in the Modify panel")]
fn shell_is_standard(world: &mut BddWorld) {
    show_ribbon_tab(world, "3D Model");
    open_sizes(world);
    expect_size_marked(world, "Standard", "Large");
    close_menu(world);
    remember(world);
}

#[when("the user right-clicks \"Shell\" and opens \"Button Size\"")]
#[when("the user opens the Shell button size submenu")]
fn open_shell_sizes(world: &mut BddWorld) {
    open_sizes(world);
}

#[then("\"Standard\" is selected and \"Large\" is available")]
fn standard_is_marked(world: &mut BddWorld) {
    expect_size_marked(world, "Standard", "Large");
    expect::widget_enabled(world, &["Large"], true);
}

#[when("the user selects \"Large\"")]
#[when("the user chooses Large from the Shell button size menu")]
#[when("the user changes the Shell button size to Large")]
fn choose_large(world: &mut BddWorld) {
    choose_size(world, "Large");
}

#[when("the user selects \"Standard\"")]
#[when("the user chooses Standard from that menu")]
#[when("the user selects Standard for Shell")]
fn choose_standard(world: &mut BddWorld) {
    choose_size(world, "Standard");
}

#[then("\"Large\" is selected")]
#[then("Large is checked")]
fn large_is_marked(world: &mut BddWorld) {
    expect_size_marked(world, "Large", "Standard");
}

#[then("its button size menu marks Large as selected")]
fn menu_marks_large(world: &mut BddWorld) {
    open_sizes(world);
    expect_size_marked(world, "Large", "Standard");
}

#[when("the user selects the Tools tab and then returns to 3D Model")]
fn change_tabs(world: &mut BddWorld) {
    show_ribbon_tab(world, "Tools");
    show_ribbon_tab(world, "3D Model");
}

fn expect_large(world: &BddWorld) -> A11yNode {
    let old = before(world, SHELL);
    eventually("large Shell button", || {
        let node = button(world, SHELL, false)?;
        let grown = 2 * size(&node)[1] > 3 * old[3];
        grown.then_some(node.clone()).ok_or_else(|| {
            format!(
                "Shell: expected a larger button than {old:?}, got {:?}",
                node.bounds
            )
        })
    })
}

#[then("\"Shell\" is displayed with a larger icon and its label below")]
#[then("Shell is still shown as a large button")]
#[then("Shell appears as a large labeled button")]
fn shell_is_large(world: &mut BddWorld) {
    let _ = expect_large(world);
}

#[then("the other commands in the panel reflow")]
fn neighbors_move(world: &mut BddWorld) {
    eventually("place of the other commands", || {
        let moved = |name: &&str| {
            button(world, name, false).is_ok_and(|it| it.bounds != Some(before(world, name)))
        };
        let any = NEIGHBORS.iter().any(moved);
        any.then_some(())
            .ok_or_else(|| format!("expected one of {NEIGHBORS:?} to move"))
    });
}

#[then("\"Shell\" returns to a small icon with its label beside it")]
#[then("Shell returns to its standard button presentation")]
#[then("Shell returns to its standard labeled presentation")]
fn shell_is_standard_again(world: &mut BddWorld) {
    let old = before(world, SHELL);
    eventually("standard Shell button", || {
        let place = button(world, SHELL, false)?.bounds;
        let same = place == Some(old);
        same.then_some(())
            .ok_or_else(|| format!("Shell: expected {old:?}, got {place:?}"))
    });
}

fn choose_appearance(world: &mut BddWorld, name: &str) {
    open_panel_menu(world, "Modify");
    click(world, "list item", "Ribbon Appearance");
    click(world, "list item", name);
}

#[when("the user selects Text Off from Ribbon Appearance")]
fn hide_labels(world: &mut BddWorld) {
    choose_appearance(world, "Text Off");
}

#[when("the user restores Normal ribbon appearance")]
fn restore_labels(world: &mut BddWorld) {
    choose_appearance(world, "Normal");
}

/// A button keeps its accessible name without a label, thus its width tells the difference.
#[then("command labels are hidden and the Modify panel title remains visible")]
fn labels_are_hidden(world: &mut BddWorld) {
    let old = before(world, "Chamfer");
    eventually("buttons without labels", || {
        let shown = button(world, "Chamfer", false)?;
        let narrow = 2 * size(&shown)[0] < old[2] + 10;
        narrow
            .then_some(())
            .ok_or_else(|| format!("Chamfer: {:?}, before {old:?}", shown.bounds))
    });
    expect::text_shown(world, &["Modify panel"]);
}

#[then("Shell appears as a large icon without its label")]
fn large_icon_only(world: &mut BddWorld) {
    let [_, _, _, old_height] = before(world, SHELL);
    let node = ribbon_button(world, SHELL);
    let [width, height] = size(&node);
    assert!(
        height > old_height,
        "Shell: expected an icon higher than {old_height}, got {height}"
    );
    assert!(
        width <= height + 4,
        "Shell: expected only an icon, got {width} x {height}"
    );
}

#[given("\"Shell\" is visible in the 3D Model Modify panel")]
#[then("\"Shell\" remains in the Modify panel")]
fn shell_on_ribbon(world: &mut BddWorld) {
    ops::ensure_live_part(world);
    show_ribbon_tab(world, "3D Model");
    let _ = ribbon_button(world, SHELL);
}

#[given("\"Shell\" is absent from the quick-access toolbar")]
#[then("the added Shell icon disappears from the toolbar")]
fn shell_not_on_toolbar(world: &mut BddWorld) {
    eventually("quick access toolbar", || {
        match button(world, SHELL, true) {
            Ok(node) => Err(format!("expected no Shell button, got {node:?}")),
            Err(_) => Ok(()),
        }
    });
}

#[when("the user right-clicks \"Shell\" and selects \"Add to Quick Access Toolbar\"")]
fn add_to_toolbar(world: &mut BddWorld) {
    open_command_menu(world, SHELL);
    click(world, "list item", ADD);
}

#[then("a Shell icon appears in the quick-access toolbar")]
fn shell_on_toolbar(world: &mut BddWorld) {
    let _ = eventually("quick access toolbar", || button(world, SHELL, true));
}

#[when("the user reopens the ribbon command context menu")]
fn reopen_command_menu(world: &mut BddWorld) {
    open_command_menu(world, SHELL);
}

#[then("\"Add to Quick Access Toolbar\" is unavailable")]
fn cannot_add_again(world: &mut BddWorld) {
    expect::widget_enabled(world, &[ADD], false);
    close_menu(world);
}

#[when("the user right-clicks the added Shell icon in the quick-access toolbar")]
fn open_toolbar_menu(world: &mut BddWorld) {
    let node = eventually("quick access toolbar", || button(world, SHELL, true));
    world
        .right_click_at(center(&node))
        .expect("open the toolbar menu");
}

#[then("its menu offers \"Remove from Quick Access Toolbar\"")]
fn menu_offers_removal(world: &mut BddWorld) {
    expect::widget_enabled(world, &[REMOVE], true);
}

#[when("the user selects \"Remove from Quick Access Toolbar\"")]
fn remove_from_toolbar(world: &mut BddWorld) {
    let row = eventually("toolbar menu", || control(world, "list item", REMOVE));
    click_node(world, &row);
}

#[then("the ribbon command context menu offers \"Add to Quick Access Toolbar\" again")]
fn can_add_again(world: &mut BddWorld) {
    open_command_menu(world, SHELL);
    expect::widget_enabled(world, &[ADD], true);
}
