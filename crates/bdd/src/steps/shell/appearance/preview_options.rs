// SPDX-License-Identifier: GPL-2.0-only
//! The menu that changes the body and the light of the preview.

use super::{
    looks, pictures,
    windows::{self, EDITOR},
    words::{between, names},
};
use crate::{
    steps::shell::live_controls::{await_control, click},
    world::BddWorld,
};
use cucumber::{gherkin::Step, then, when};

fn open_menu(world: &mut BddWorld) {
    pictures::remember(world);
    windows::press(world, EDITOR, "Preview Options");
}

#[when("I open the preview options menu")]
fn open_options(world: &mut BddWorld) {
    open_menu(world);
}

#[then("it contains Scene, Environment and Render Settings submenus")]
fn has_submenus(world: &mut BddWorld, step: &Step) {
    for name in names(between(&step.value, "contains ", " submenus")) {
        await_control(world, "list item", name);
    }
}

#[when("I choose Cube from the Scene submenu")]
fn choose_cube(world: &mut BddWorld) {
    click(world, "list item", "Scene");
    click(world, "list item", "Cube");
}

#[then("the appearance preview shows a cube")]
fn shows_cube(world: &mut BddWorld) {
    looks::has_scene(world, "Cube");
    pictures::await_change(world, pictures::PREVIEW);
}

#[when("I open the preview Environment submenu")]
#[when("I open the preview Render Settings submenu")]
fn open_submenu(world: &mut BddWorld, step: &Step) {
    let name = between(&step.value, "preview ", " submenu");
    if name == "Environment" {
        open_menu(world);
    }
    click(world, "list item", name);
    // The new menu follows its row in the tree.
    world.shell.appearance.list = Some("Menu".into());
}

#[then("Quick is shown as the selected setting")]
fn quick_is_on(world: &mut BddWorld) {
    let row = await_control(world, "list item", "Quick");
    assert!(row.checked, "Quick: expected a mark at the present setting");
}
