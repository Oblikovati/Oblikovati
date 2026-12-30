// SPDX-License-Identifier: GPL-2.0-only
//! The user works with the additional commands below a panel.

use super::{
    actions::{panel_in, tab_in},
    checks::check,
    claims::{Claim, Display},
    drive,
    view::RibbonView,
};
use crate::{
    a11y::A11yNode,
    steps::shell::{
        live_controls::{center, click, click_node, control, eventually},
        shared as ops,
    },
    world::BddWorld,
};
use cucumber::{gherkin::Step, given, when};

const TO_AREA: &str = "Move to Expanded Panel";
const TO_MAIN: &str = "Move to Main Panel";
/// The commands that the steps point at.
const COMMANDS: [&str; 7] = [
    "Constraint Inference Scope",
    "Edit Coordinate System",
    "Move Bodies",
    "Bend Part",
    "Copy",
    "Shell",
    "Plane",
];

fn command_in(step: &Step) -> &'static str {
    let found = COMMANDS.into_iter().find(|it| step.value.contains(it));
    found.unwrap_or_else(|| panic!("step {:?}: expected one of {COMMANDS:?}", step.value))
}

/// A button in the window of the additional commands.
pub(super) fn in_area(world: &BddWorld, name: &str) -> A11yNode {
    eventually("additional command", || {
        let view = RibbonView::read(world)?;
        let names = view.area_buttons();
        let found = names.iter().find(|it| it.name == name);
        let all = || names.iter().map(|it| &*it.name).collect::<Vec<_>>();
        let message = || format!("additional commands: expected {name:?}, got {:?}", all());
        found.map(|it| (*it).clone()).ok_or_else(message)
    })
}

fn click_lower(world: &mut BddWorld, panel: &str) {
    let title = in_area(world, panel);
    click_node(world, &title);
}

fn set_pin(world: &mut BddWorld, on: bool) {
    set_pin_of(world, None, on);
}

fn set_pin_of(world: &mut BddWorld, panel: Option<&str>, on: bool) {
    let pin = eventually("pin", || {
        RibbonView::read(world).and_then(|it| it.pin(panel).cloned())
    });
    if pin.checked != on {
        drive::click_pin_of(world, panel);
    }
}

#[when("the user selects the expansion arrow on the Create panel title")]
#[when("the user opens the Constrain panel expansion")]
#[when("the user clicks the Simplification panel expansion arrow")]
#[when("the user opens the \"Modify\" panel expansion")]
#[when("the user opens the Modify expanded panel")]
#[when("the user opens the Modify additional-command area")]
#[when("the user opens the Modify additional-command area again")]
#[when("the user opens the Modify additional command area again")]
#[when("the user opens the Modify panel's additional commands")]
#[when("the user opens the Modify additional area")]
#[when("the user opens the Clipboard expanded panel")]
#[when("the user opens the Constrain panel additional area")]
#[when("the user opens the Constrain additional-command area")]
fn open_area(world: &mut BddWorld, step: &Step) {
    drive::open_area(world, panel_in(step));
}

#[when("the user opens and pins the Simplification additional command area")]
#[when("the user opens the Modify additional command area and pins it")]
#[when("the user opens and pins the Modify additional command area")]
#[when("the user opens and pins the Modify additional-command area")]
fn open_and_pin(world: &mut BddWorld, step: &Step) {
    drive::open_area(world, panel_in(step));
    set_pin_of(world, Some(panel_in(step)), true);
}

#[given("the 3D Model Modify panel is expanded with its pin control unselected")]
#[given("the full 3D Model ribbon has the Modify additional-command area open and unpinned")]
#[given("the full 3D Model ribbon has the Modify additional-command area open and pinned")]
#[given(
    "the Modify additional command area is pinned and remains open after a click in empty viewport space"
)]
fn modify_area_is_open(world: &mut BddWorld, step: &Step) {
    let pinned = [" and pinned", " is pinned"];
    drive::show_tab(world, "3D Model");
    drive::set_display(world, Display::Full);
    drive::open_area(world, "Modify");
    check(world, &[Claim::Area(Some("Modify"), true)]);
    set_pin(world, pinned.iter().any(|it| step.value.contains(it)));
    if step.value.contains("after a click") {
        drive::click_free_space(world);
        check(world, &[Claim::Area(Some("Modify"), true)]);
    }
}

#[given("the full Tools ribbon shows an unavailable Copy command in the Clipboard main panel")]
fn copy_is_on_ribbon(world: &mut BddWorld) {
    drive::show_tab(world, "Tools");
    drive::set_display(world, Display::Full);
    let copy = eventually("Copy on the ribbon", || control(world, "button", "Copy"));
    assert!(
        !copy.enabled,
        "expected Copy without a function, got {copy:?}"
    );
}

#[when("the user opens the Work Features expansion")]
fn open_work_features(world: &mut BddWorld) {
    drive::open_area(world, "Work Features");
}

#[when("the user selects the pin control")]
#[when("the user selects the pin control again")]
fn click_pin(world: &mut BddWorld) {
    drive::click_pin(world);
}

#[when("the user pins the additional area")]
fn pin(world: &mut BddWorld) {
    set_pin(world, true);
}

#[when("the user unpins the additional command area")]
#[when("the user unpins the additional-command area")]
fn unpin(world: &mut BddWorld) {
    set_pin(world, false);
}

#[when("the user unpins Modify and clicks empty viewport space")]
#[when("the user unpins Simplification and clicks empty viewport space")]
#[when("the user unpins the additional-command area and clicks empty viewport space")]
fn unpin_and_leave(world: &mut BddWorld, step: &Step) {
    let named = ["Modify", "Simplification"];
    let panel = named.into_iter().find(|it| step.value.contains(it));
    set_pin_of(world, panel, false);
    drive::click_free_space(world);
}

/// The title at the bottom of the area closes it, and it has the name of the panel.
#[when("the user clicks the Modify title at the bottom of the expanded area")]
#[when("the user clicks the Modify title at the bottom of the additional area")]
#[when("the user clicks its Modify title again")]
#[when("the user clicks the lower Modify title")]
#[when("the user clicks its Modify title")]
fn click_lower_title(world: &mut BddWorld) {
    click_lower(world, "Modify");
}

#[when("the user unpins the area and clicks its lower title")]
fn unpin_and_close(world: &mut BddWorld) {
    set_pin(world, false);
    click_lower(world, "Modify");
}

#[when("the user right-clicks the lower Constrain title")]
#[when("the user right-clicks the lower Modify title")]
fn right_click_lower_title(world: &mut BddWorld, step: &Step) {
    let title = in_area(world, panel_in(step));
    world
        .right_click_at(center(&title))
        .expect("right-click the lower title");
    check(world, &[Claim::Menu(true)]);
}

#[when("the user clicks the Modify panel title")]
fn click_title(world: &mut BddWorld) {
    click(world, "label", "Modify panel");
}

#[when("the user right-clicks Edit Coordinate System")]
#[when("the user right-clicks \"Shell\" in the expanded area")]
#[when("the user right-clicks Copy in the expanded panel")]
#[when("the user right-clicks \"Move Bodies\" in the additional area")]
#[when("the user right-clicks Move Bodies in the additional area")]
#[when("the user right-clicks Constraint Inference Scope in the additional area")]
fn right_click_command(world: &mut BddWorld, step: &Step) {
    let command = in_area(world, command_in(step));
    world
        .right_click_at(center(&command))
        .expect("right-click the command");
    // Without the menu, the next step opened a different menu from a title.
    check(world, &[Claim::Menu(true)]);
}

pub(super) fn move_to_expanded(world: &mut BddWorld, command: &str) {
    move_command(world, command, TO_AREA);
}

fn move_command(world: &mut BddWorld, command: &str, row: &str) {
    let node = if row == TO_MAIN {
        in_area(world, command)
    } else {
        eventually("command on the ribbon", || {
            control(world, "button", command)
        })
    };
    world
        .right_click_at(center(&node))
        .expect("right-click the command");
    click(world, "list item", row);
}

#[when("the user right-clicks \"Shell\" and selects \"Move to Expanded Panel\"")]
#[when("the user right-clicks \"Plane\" and selects \"Move to Expanded Panel\"")]
#[when("the user right-clicks Copy and selects \"Move to Expanded Panel\"")]
#[when("the user moves Shell to the expanded panel using its context menu")]
fn move_to_area(world: &mut BddWorld, step: &Step) {
    move_command(world, command_in(step), TO_AREA);
}

/// The step opens the area only when it is closed.
#[when("the user moves Shell back to the main panel using its context menu")]
fn move_to_main(world: &mut BddWorld) {
    move_command(world, "Shell", TO_MAIN);
}

#[when("the user selects \"Move to Main Panel\"")]
#[when("the user selects \"Move to Main Panel\" from that context menu")]
fn choose_main(world: &mut BddWorld) {
    click(world, "list item", TO_MAIN);
}

#[when("the user selects Create Block from that area")]
#[when("the user selects \"Move Bodies\" from the additional command area")]
#[when("the user selects Move Bodies from that area")]
#[when("the user selects Shell from the expanded panel")]
#[when("the user clicks Copy in the expanded panel")]
#[when("the user clicks the unavailable Edit Coordinate System command")]
fn click_in_area(world: &mut BddWorld, step: &Step) {
    let block = step.value.contains("Create Block");
    let name = if block {
        "Create Block"
    } else {
        command_in(step)
    };
    let command = in_area(world, name);
    click_node(world, &command);
}

#[when("the user cancels the Move Bodies dialog")]
#[when("the user cancels Move Bodies")]
fn cancel_move(world: &mut BddWorld) {
    click(world, "button", "Cancel");
}

#[when("the user clicks Shell in the main Modify panel")]
fn start_shell(world: &mut BddWorld) {
    click(world, "button", "Shell");
}

#[when("the user returns to the Sketch ribbon tab")]
#[when("the user selects the 3D Model ribbon tab")]
#[when("the user clicks the selected 3D Model tab")]
#[when("the user clicks the selected 3D Model tab again")]
#[when("the user clicks the 3D Model tab again")]
#[when("the user selects the Sketch ribbon tab")]
#[when("the user selects the Tools ribbon tab again")]
fn click_tab(world: &mut BddWorld, step: &Step) {
    click(world, "tab", tab_in(step));
}

#[when("the user selects Tools and then returns to 3D Model")]
fn leave_and_return(world: &mut BddWorld) {
    drive::show_tab(world, "Tools");
    drive::show_tab(world, "3D Model");
}

#[when("the user continues the display cycle to restore the full ribbon")]
#[when("the user clicks the ribbon display control to restore the full ribbon")]
fn restore_ribbon(world: &mut BddWorld) {
    drive::set_display(world, Display::Full);
}

#[when("the user minimizes the ribbon to tabs")]
fn minimize(world: &mut BddWorld) {
    drive::set_display(world, Display::Tabs);
}

#[when("the user opens the temporary 3D Model ribbon")]
fn open_temporary(world: &mut BddWorld) {
    click(world, "tab", "3D Model");
    check(world, &[Claim::Temporary(true)]);
}

#[when("the user opens the Options additional command area and clicks outside it")]
fn open_and_leave(world: &mut BddWorld) {
    drive::open_area(world, "Options");
    check(world, &[Claim::Area(Some("Options"), true)]);
    drive::click_free_space(world);
}

#[given("the Shell command is active with its properties and preview visible")]
fn shell_is_active(world: &mut BddWorld) {
    drive::show_tab(world, "3D Model");
    start_shell(world);
    crate::steps::expect::panel_open(world, &["Shell"], true);
}

#[when("the user clicks a visible solid face outside the expanded area")]
fn click_face(world: &mut BddWorld) {
    let face = drive::face_of_block(world);
    world.click_at(face).expect("click a face");
}

/// The panel of Shell is above the left face, thus the user selects the right one.
#[when("the user selects a solid face for Shell")]
fn choose_shell_face(world: &mut BddWorld) {
    let [x, y] = crate::steps::part::part_viewport_center(world);
    world.click_at([x - 30, y - 40]).expect("click a face");
}

#[when("the user right-clicks a visible solid face outside the expanded area")]
fn right_click_face(world: &mut BddWorld) {
    let face = drive::face_of_block(world);
    world.right_click_at(face).expect("right-click a face");
}

#[when("the user returns to the part document tab")]
fn show_part(world: &mut BddWorld) {
    let listed = ops::list_documents(world);
    let part = listed.iter().find(|it| it.type_ == "part");
    click(world, "tab", &part.expect("an open part").name);
    check(world, &[Claim::Part]);
}

#[when("the user opens the \"Show Panels\" submenu")]
fn open_show_panels(world: &mut BddWorld) {
    drive::open_show_panels(world);
}

#[when("the user selects Explore in the submenu")]
#[when("the user selects Layout again")]
fn choose_panel(world: &mut BddWorld, step: &Step) {
    drive::choose_panel(world, panel_in(step));
}

#[when("the user opens Show Panels from the Create panel title context menu")]
fn open_show_panels_on_create(world: &mut BddWorld) {
    drive::open_title_menu(world, "Create");
    drive::open_show_panels(world);
}
