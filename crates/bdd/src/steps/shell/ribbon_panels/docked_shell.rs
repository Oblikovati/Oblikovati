// SPDX-License-Identifier: GPL-2.0-only
//! A Shell command goes on while the user moves the ribbon to a side of the window.

use super::{
    checks::check,
    claims::{Claim, Dock},
    drive,
    expansion_actions::{in_area, move_to_expanded},
    view::RibbonView,
};
use crate::{
    a11y::A11yNode,
    steps::{
        expect,
        shell::{
            live_controls::{center, click, control, eventually},
            ribbon_custom_group::add_user_command,
            shared as ops,
        },
    },
    world::BddWorld,
};
use cucumber::{gherkin::Step, given, then, when};

const THICKNESS: &str = "Thickness";
const USER_COMMAND: &str = "2D Sketches";
const PLACES: &str = "Docking Positions";

#[when("the user opens its expanded-title context menu")]
fn open_area_menu(world: &mut BddWorld) {
    let title = in_area(world, "Modify");
    let place = center(&title);
    world.right_click_at(place).expect("open the menu");
    check(world, &[Claim::Menu(true)]);
}

#[when("the user opens \"Docking Positions\" from the Tools tab context menu")]
fn open_places(world: &mut BddWorld) {
    drive::open_tab_menu(world, "Tools");
    click(world, "list item", PLACES);
}

#[when("the user selects \"Left\"")]
#[when("the user selects \"Top\"")]
fn choose_place(world: &mut BddWorld, step: &Step) {
    let is_left = step.value.contains("Left");
    click(world, "list item", if is_left { "Left" } else { "Top" });
}

#[then("the 3D Model ribbon is docked vertically on the left of the model browser")]
fn ribbon_is_beside_browser(world: &mut BddWorld) {
    let claims = [Claim::Tab("3D Model", true), Claim::Dock(Dock::Left)];
    check(world, &claims);
    eventually("ribbon beside the browser", || {
        let view = RibbonView::read(world)?;
        let place = |name| view.named(name).and_then(|it| it.bounds).ok_or(name);
        let [x, _, width, height] = place("Ribbon")?;
        let browser = place("Origin")?[0];
        let is_right = height > width && x + width <= browser;
        let message = || format!("ribbon {x} + {width} x {height}, browser row at {browser}");
        is_right.then_some(()).ok_or_else(message)
    });
}

#[when("the user selects the Tools tab on the left-docked ribbon")]
fn choose_tools(world: &mut BddWorld) {
    drive::show_tab(world, "Tools");
}

#[then("the Tools ribbon groups are displayed on the left")]
#[then("the left-docked Tools ribbon remains selected")]
fn tools_are_left(world: &mut BddWorld) {
    let tab = Claim::Tab("Tools", true);
    let panel = Claim::Panel("Options", true);
    check(world, &[tab, Claim::Dock(Dock::Left), panel]);
}

#[then("the Tools ribbon appears at the top")]
fn tools_are_at_top(world: &mut BddWorld) {
    check(world, &[Claim::Tab("Tools", true), Claim::Dock(Dock::Top)]);
}

#[then("the command prompt returns to Ready")]
fn prompt_is_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[given("the 3D Model Modify additional command area is open using Alt, \"M\", and \"Y\"")]
fn open_area_with_keys(world: &mut BddWorld) {
    drive::show_tab(world, "3D Model");
    for key in ["Alt", "m", "y"] {
        ops::tap_live_key(world, key);
    }
    check(world, &[Claim::Area(Some("Modify"), true)]);
}

#[then("the original solid remains visible without a new Shell or Move Bodies feature")]
fn no_new_feature(world: &mut BddWorld) {
    expect::solid_count(world, 1);
    expect::solid_visible(world);
    expect::browser_rows(world, &["Shell1", "Move Bodies1"], false);
}

fn thickness(world: &BddWorld) -> Result<A11yNode, String> {
    control(world, "edit", THICKNESS)
}

#[when("the user clicks the Shell thickness field")]
fn click_thickness(world: &mut BddWorld) {
    click(world, "edit", THICKNESS);
}

/// A digit replaces a selected value, but it goes into a value that is not selected.
#[then("the thickness value is selected in the field")]
fn thickness_is_selected(world: &mut BddWorld) {
    let old = eventually("field in use", || {
        let node = thickness(world)?;
        let message = || format!("{THICKNESS}: expected the keyboard in it, got {node:?}");
        node.focused.then(|| node.value.clone()).ok_or_else(message)
    });
    world.type_text("3").expect("type a digit");
    eventually("replaced value", || {
        let now = thickness(world)?.value;
        let message = || format!("{THICKNESS}: expected \"3\" in place of {old:?}, got {now:?}");
        (now == "3").then_some(()).ok_or_else(message)
    });
    crate::steps::part::replace_part_field_text(world, THICKNESS, &old);
}

#[given("2D Sketches has been added to the Part Tools custom panel")]
fn command_is_added(world: &mut BddWorld) {
    add_user_command(world, USER_COMMAND);
    check(world, &[Claim::Tab("Tools", true)]);
}

#[given("2D Sketches has been moved into the User Commands expanded area")]
fn command_is_in_area(world: &mut BddWorld) {
    move_to_expanded(world, USER_COMMAND);
}
