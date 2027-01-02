// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `image` (#4306).

use super::image_tool::{self, LOWER_RIGHT};
use super::ops;
use crate::steps::expect;
use crate::steps::shell::browser_tree::tree;
use crate::steps::shell::live_controls::click;
use crate::steps::sketch::image_view;
use crate::steps::sketch::view_colors;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "writable copies of `fixtures/cad/sketch-image/i.bmp`, `fixtures/cad/sketch-image/i-updated.bmp` and `fixtures/cad/sketch-image/p.png` are staged in a temporary directory"
)]
fn stage_writable_copies(world: &mut BddWorld) {
    for file in ["i.bmp", "i-updated.bmp", "p.png"] {
        ops::stage_file(world, &format!("fixtures/cad/sketch-image/{file}"));
    }
}

#[given(
    "the user inserts a writable copy of i.bmp with Link checked as Image1; a writable copy of i-updated.bmp is available for replacement"
)]
fn insert_linked_i_bmp_for_update(world: &mut BddWorld) {
    image_tool::insert(world, ("i.bmp", true), LOWER_RIGHT, "Image1");
}

#[given("Image1 was inserted with Link checked from the generated i.bmp")]
fn verify_image1_linked(world: &mut BddWorld) {
    image_tool::is_linked(world, "Image1");
}

#[when("the controlled source fixture replaces the working i.bmp bytes with i-updated.bmp")]
fn replace_i_bmp_with_updated(world: &mut BddWorld) {
    // The user works in another program, and then comes back.
    click(world, "button", "Minimize");
    image_tool::replace_file(world, "i.bmp", "i-updated.bmp");
    world.activate_from_taskbar().expect("activate the window");
}

fn cyan_is_shown(world: &mut BddWorld) {
    let area = image_tool::area_at(world, LOWER_RIGHT);
    view_colors::area_shows(world, area, image_view::CYAN, true);
}

#[then("the next reference already shows cyan before explicit Update")]
fn next_reference_shows_cyan(world: &mut BddWorld) {
    cyan_is_shown(world);
}

#[when("the user invoke Image1 Update")]
fn invoke_image1_update(world: &mut BddWorld) {
    tree::choose_in_menu(world, "Image1", "Update");
}

#[then("the menu closes with the cyan image still visible")]
fn menu_closes_cyan_visible(world: &mut BddWorld) {
    expect::menu_open(world, false);
    cyan_is_shown(world);
}
