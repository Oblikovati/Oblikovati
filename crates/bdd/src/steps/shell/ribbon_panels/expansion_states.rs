// SPDX-License-Identifier: GPL-2.0-only
//! What stays in the window while the additional commands of a panel are open, or after them.

use super::{
    checks::check,
    claims::{Claim, Dock},
    expansion_actions::in_area,
    view::RibbonView,
};
use crate::{
    steps::{
        expect,
        shell::live_controls::{await_absent, await_control, click, eventually},
    },
    world::BddWorld,
};
use cucumber::{gherkin::Step, then, when};

const USER_COMMAND: &str = "2D Sketches";

#[then("the sketch and model browser remain visible")]
#[then("sketch edit remains active")]
fn sketch_goes_on(world: &mut BddWorld) {
    check(world, &[Claim::Sketch(true)]);
    expect::browser_rows(world, &["Origin"], true);
}

#[then("the solid body and model browser remain visible")]
fn solid_and_browser(world: &mut BddWorld) {
    expect::solid_visible(world);
    expect::browser_rows(world, &["Origin"], true);
}

#[then("the active part and model browser remain visible")]
fn part_and_browser(world: &mut BddWorld) {
    check(world, &[Claim::Part]);
    expect::browser_rows(world, &["Origin"], true);
}

#[then("the original part geometry remains visible")]
fn solid_remains(world: &mut BddWorld) {
    expect::solid_count(world, 1);
    expect::solid_visible(world);
}

#[then("the Docking Positions submenu closes and the title context menu remains open")]
fn places_are_closed(world: &mut BddWorld) {
    await_absent(world, "list item", "Left");
    check(world, &[Claim::Menu(true)]);
}

/// The window of the area starts at the lower edge of the ribbon or below it.
#[then("the Modify additional command area opens below the ribbon over the browser area")]
#[then("it appears beneath the Options panel over the viewport")]
#[then("the additional area appears below the Sketch ribbon")]
fn area_is_below(world: &mut BddWorld) {
    check(world, &[Claim::Dock(Dock::Top)]);
    eventually("place of the additional commands", || {
        let view = RibbonView::read(world)?;
        let area = view.below(None, "additional commands");
        let area = area.and_then(|it| it.bounds).ok_or("expected them open")?;
        let ribbon = view.named("Ribbon").and_then(|it| it.bounds);
        let ribbon = ribbon.ok_or("expected the ribbon")?;
        let lower = area[1] + 2 >= ribbon[1] + ribbon[3];
        lower
            .then_some(())
            .ok_or_else(|| format!("expected {area:?} below {ribbon:?}"))
    });
}

#[then("the pin control is highlighted")]
fn pin_is_set(world: &mut BddWorld) {
    check(world, &[Claim::Pinned(true)]);
}

#[then("the Modify additional command area is not automatically displayed")]
#[then("the Options additional command area is not automatically reopened")]
#[then("the Tools expanded area is no longer visible")]
fn no_area(world: &mut BddWorld) {
    check(world, &[Claim::Area(None, false)]);
}

#[then("the Sketch ribbon is visible with its Constrain additional area closed")]
fn sketch_without_area(world: &mut BddWorld) {
    let closed = Claim::Area(Some("Constrain"), false);
    check(world, &[Claim::Tab("Sketch", true), closed]);
}

#[then("the expanded panel remains open and no command opens")]
#[then("the additional area remains open and no command starts")]
fn nothing_started(world: &mut BddWorld) {
    check(world, &[Claim::Area(None, true)]);
    expect::dialog_open(world, false);
}

#[then("the unavailable Copy command appears in the Clipboard main panel again")]
fn copy_is_back(world: &mut BddWorld) {
    eventually("Copy on the ribbon", || {
        let view = RibbonView::read(world)?;
        let buttons = view.ribbon_buttons();
        let copy = buttons.iter().find(|it| it.name == "Copy");
        let disabled = copy.is_some_and(|it| !it.enabled);
        disabled
            .then_some(())
            .ok_or_else(|| format!("expected Copy without a function, got {copy:?}"))
    });
}

#[then("the temporary command area displays the Tools panels")]
#[then("the temporary command area displays the 3D Model panels")]
fn temporary_has_panels(world: &mut BddWorld, step: &Step) {
    let tools = step.value.contains("Tools");
    let tab = if tools { "Tools" } else { "3D Model" };
    let panel = if tools { "Options" } else { "Modify" };
    let panel = Claim::Panel(panel, true);
    check(
        world,
        &[Claim::Temporary(true), Claim::Tab(tab, true), panel],
    );
}

#[then("the additional commands appear below the temporary ribbon")]
fn area_below_temporary(world: &mut BddWorld) {
    check(world, &[Claim::Temporary(true), Claim::Area(None, true)]);
}

#[then("the face selection is cleared")]
fn no_face(world: &mut BddWorld) {
    expect::text_absent(world, &["1 Face"]);
}

#[then("the face context menu is displayed")]
fn face_menu_is_open(world: &mut BddWorld) {
    expect::menu_open(world, true);
}

#[then("the face context menu closes")]
fn face_menu_is_closed(world: &mut BddWorld) {
    expect::menu_open(world, false);
}

#[then("the additional area remains visible with those commands")]
fn area_keeps_commands(world: &mut BddWorld) {
    for name in ["Move Bodies", "Bend Part", "Copy Object"] {
        let _ = in_area(world, name);
    }
}

#[then("Explore is hidden and the ribbon panels reflow")]
fn explore_is_gone(world: &mut BddWorld) {
    check(world, &[Claim::Panel("Explore", false), Claim::Reflow]);
}

#[when("the user selects \"Text Off\"")]
#[when("the user selects \"Normal\"")]
fn choose_appearance(world: &mut BddWorld, step: &Step) {
    let off = step.value.contains("Text Off");
    click(world, "list item", if off { "Text Off" } else { "Normal" });
}

#[then("\"Normal\" is checked and the Modify additional commands remain visible")]
fn normal_is_marked(world: &mut BddWorld) {
    assert!(
        await_control(world, "list item", "Normal").checked,
        "mark of Normal"
    );
    check(world, &[Claim::Area(Some("Modify"), true)]);
}

#[then("its lower title strip shows a pin control and the Modify title")]
fn area_has_pin(world: &mut BddWorld) {
    check(world, &[Claim::PinThere]);
    let _ = in_area(world, "Modify");
}

#[then("the lower title strip shows the Modify title without a visible pin control")]
fn area_has_no_pin(world: &mut BddWorld) {
    let _ = in_area(world, "Modify");
    await_absent(world, "check box", "Pin");
}

#[then("the Constrain area context menu is visible")]
fn area_menu_is_open(world: &mut BddWorld) {
    check(world, &[Claim::Menu(true)]);
}

#[then("the area opens while the Shell face selection and preview remain visible")]
fn area_with_face(world: &mut BddWorld) {
    check(world, &[Claim::Area(None, true)]);
    expect::field_value(world, "Remove Faces", "1 (min 1)");
}

#[then("no Shell feature is created")]
#[then("the Shell properties and preview close without creating a feature")]
fn no_shell(world: &mut BddWorld) {
    expect::panel_open(world, &["Shell"], false);
    expect::browser_rows(world, &["Shell1"], false);
}

#[then("the dialog and preview close")]
fn move_is_closed(world: &mut BddWorld) {
    expect::panel_open(world, &["Move Bodies"], false);
}

#[then("the 2D Sketches icon appears in the User Commands main panel")]
#[then("the 2D Sketches icon returns to the main panel")]
fn user_command_on_ribbon(world: &mut BddWorld) {
    expect_user_command(world, true);
}

#[then("the icon is absent from the main panel")]
#[then("the 2D Sketches icon is absent from its main area")]
fn user_command_not_on_ribbon(world: &mut BddWorld) {
    expect_user_command(world, false);
}

fn expect_user_command(world: &BddWorld, there: bool) {
    eventually("user command", || {
        let view = RibbonView::read(world)?;
        let buttons = view.ribbon_buttons();
        let found = buttons.iter().any(|it| it.name == USER_COMMAND);
        let right = (found == there).then_some(());
        right.ok_or_else(|| format!("{USER_COMMAND}: expected on the ribbon = {there}"))
    });
}

#[then("the 2D Sketches icon appears in the expanded area")]
#[then("the 2D Sketches icon is visible in that area")]
fn user_command_in_area(world: &mut BddWorld) {
    let _ = in_area(world, USER_COMMAND);
}

#[then("the User Commands title offers an expansion control")]
#[then("the User Commands panel is collapsed and offers an expansion control")]
fn user_panel_has_arrow(world: &mut BddWorld) {
    let _ = await_control(world, "button", "More User Commands commands");
}

/// The last two buttons of the area are its pin and its title.
#[then("its visible commands are unavailable outside sketch edit")]
fn area_has_no_function(world: &mut BddWorld) {
    eventually("commands without a function", || {
        let view = RibbonView::read(world)?;
        let mut commands = view.area_buttons();
        commands.retain(|it| !["Pin", "Constrain"].contains(&&*it.name));
        let ready = commands.iter().find(|it| it.enabled);
        match (commands.is_empty(), ready) {
            (false, None) => Ok(()),
            (true, _) => Err("expected additional commands".to_owned()),
            (_, Some(ready)) => Err(format!("expected no function, got {ready:?}")),
        }
    });
}

#[then("sketch commands become available and the Exit group shows Finish")]
fn sketch_is_open(world: &mut BddWorld) {
    assert!(
        await_control(world, "button", "Finish Sketch").enabled,
        "Finish"
    );
    assert!(await_control(world, "button", "Line").enabled, "Line");
}

#[then("sketch edit ends and the part view returns")]
fn sketch_is_finished(world: &mut BddWorld) {
    check(world, &[Claim::Sketch(false), Claim::Part]);
}

#[then("Layout is listed as unchecked in the panel visibility submenu")]
fn layout_is_clear(world: &mut BddWorld) {
    check(world, &[Claim::Checked("Layout", false)]);
}
