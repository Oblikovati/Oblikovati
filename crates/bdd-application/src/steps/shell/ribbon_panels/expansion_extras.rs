// SPDX-License-Identifier: GPL-2.0-only
//! The menus, questions and user commands that open from the additional commands.

use super::{
    checks::check,
    claims::{Claim, Display, Dock},
    drive,
    expansion_actions::in_area,
    setup::establish_claims,
    view::RibbonView,
};
use crate::{
    steps::{
        expect,
        shell::live_controls::{
            await_absent, await_control, center, click, click_node, eventually,
        },
    },
    world::BddWorld,
};
use cucumber::{gherkin::Step, given, then, when};

const USER_COMMAND: &str = "2D Sketches";
const APPEARANCE: &str = "Ribbon Appearance";
const NEWS: &str = "No release highlights available";
const RESET: &str = "Reset UI Layout";

#[when("the user clicks Bend Part outside that menu")]
fn click_bend(world: &mut BddWorld) {
    let command = in_area(world, "Bend Part");
    click_node(world, &command);
}

#[given("the part has no visible unadaptive sketch suitable for Bend Part")]
fn no_sketch_is_visible(world: &mut BddWorld) {
    let row = await_control(world, "tree item", "Profile");
    world
        .right_click_at(center(&row))
        .expect("open the menu of the sketch");
    click(world, "list item", "Visibility");
    await_absent(world, "list item", "Visibility");
    let client = world.client().expect("wire client");
    eventually("visible sketches", || {
        let listed = client.sketch().list().map_err(|it| format!("{it:?}"))?;
        let mut sketches = listed.sketches.unwrap_or_default();
        sketches.retain(|it| it.visible);
        let message = || format!("expected no visible sketch, got {sketches:?}");
        sketches.is_empty().then_some(()).ok_or_else(message)
    });
}

#[then("the context menu closes and a notice says a visible unadaptive sketch is needed")]
fn notice_is_shown(world: &mut BddWorld) {
    check(world, &[Claim::Menu(false)]);
    expect::text_shown(
        world,
        &["A visible unadaptive sketch is needed to bend the part."],
    );
}

#[then("the Modify additional command area remains visible behind the notice")]
fn area_behind_notice(world: &mut BddWorld) {
    check(world, &[Claim::Area(Some("Modify"), true)]);
}

#[when("the user acknowledges the notice")]
fn close_notice(world: &mut BddWorld) {
    click(world, "button", "OK");
}

#[then("the notice closes and the Modify additional command area closes")]
fn notice_and_area_close(world: &mut BddWorld) {
    expect::text_absent(world, &["A visible unadaptive sketch is needed"]);
    check(world, &[Claim::Area(None, false)]);
}

#[then("no bend feature has been created")]
fn no_bend(world: &mut BddWorld) {
    expect::browser_rows(world, &["Bend Part1", "Bend1"], false);
}

#[when("the user right-clicks that icon")]
fn right_click_icon(world: &mut BddWorld) {
    let icon = eventually("user command", || {
        let view = RibbonView::read(world)?;
        let mut buttons = view.ribbon_buttons().into_iter();
        let found = buttons.rfind(|it| it.name == USER_COMMAND).cloned();
        found.ok_or_else(|| format!("expected {USER_COMMAND:?} on the ribbon"))
    });
    world
        .right_click_at(center(&icon))
        .expect("open the menu of the command");
}

#[when("the user right-clicks the expanded icon")]
fn right_click_icon_in_area(world: &mut BddWorld) {
    let icon = in_area(world, USER_COMMAND);
    world
        .right_click_at(center(&icon))
        .expect("open the menu of the command");
}

#[when("the user selects Move to Expanded Panel")]
#[when("the user selects Move to Main Panel")]
fn move_command(world: &mut BddWorld, step: &Step) {
    let to_main = step.value.contains("Main");
    let row = if to_main {
        "Move to Main Panel"
    } else {
        "Move to Expanded Panel"
    };
    click(world, "list item", row);
}

#[then("its context menu offers \"Ungroup Commands from Drop-Down Menu\"")]
fn plane_can_be_ungrouped(world: &mut BddWorld) {
    let plane = in_area(world, "Plane");
    world
        .right_click_at(center(&plane))
        .expect("open the menu of the command");
    let _ = await_control(world, "list item", "Ungroup Commands from Drop-Down Menu");
}

#[then("Create Block is available")]
fn block_is_ready(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Create Block"], true);
}

/// The icons lose their text, but the ribbon keeps the names of its panels.
#[then("the panel titles remain visible")]
fn titles_stay(world: &mut BddWorld) {
    let panels = ["Create", "Modify"].map(|it| Claim::Panel(it, true));
    check(world, &panels);
    check(world, &[Claim::Display(Display::Full)]);
}

#[when("the user opens the User Commands expansion")]
#[when("the user opens the User Commands expanded area")]
fn open_user_area(world: &mut BddWorld) {
    click(world, "button", "More User Commands commands");
}

fn open_appearances(world: &mut BddWorld) {
    let title = in_area(world, "Modify");
    world
        .right_click_at(center(&title))
        .expect("open the menu of the title");
    check(world, &[Claim::Menu(true)]);
    click(world, "list item", APPEARANCE);
}

#[when("the user right-clicks the lower Modify title and opens \"Ribbon Appearance\"")]
fn open_appearances_of_title(world: &mut BddWorld) {
    open_appearances(world);
}

#[when("the user opens the \"Ribbon Appearance\" submenu")]
fn open_submenu(world: &mut BddWorld) {
    click(world, "list item", APPEARANCE);
}

#[when("the user selects the checked \"Normal\" option")]
fn choose_normal(world: &mut BddWorld) {
    assert!(
        await_control(world, "list item", "Normal").checked,
        "mark of Normal"
    );
    click(world, "list item", "Normal");
}

#[then("\"Text Off\" is checked")]
fn text_off_is_marked(world: &mut BddWorld) {
    assert!(
        await_control(world, "list item", "Text Off").checked,
        "mark of Text Off"
    );
}

/// A command with its text is much wider than high; an icon alone is a square.
fn expect_labels(world: &BddWorld, there: bool) {
    eventually("text of the commands", || {
        let view = RibbonView::read(world)?;
        let buttons = view.ribbon_buttons();
        let hole = buttons.iter().find(|it| it.name == "Hole");
        let place = hole
            .and_then(|it| it.bounds)
            .ok_or("expected Hole on the ribbon")?;
        let is_right = (place[2] > 2 * place[3]) == there;
        let message = || format!("expected the text there = {there}, got Hole at {place:?}");
        is_right.then_some(()).ok_or_else(message)
    });
}

#[given("the ribbon appearance is \"Normal\"")]
#[then("the full ribbon displays its command labels again")]
#[then("the full ribbon remains visible with command labels")]
fn labels_are_shown(world: &mut BddWorld) {
    check(world, &[Claim::Display(Display::Full)]);
    expect_labels(world, true);
}

#[then("the ribbon displays command icons without their command labels")]
fn labels_are_hidden(world: &mut BddWorld) {
    expect_labels(world, false);
}

#[when("the user opens the Highlight New drop-down in the main Options panel")]
fn open_news(world: &mut BddWorld) {
    click(world, "button", "Highlight New ▼");
}

#[then("the drop-down menu appears over the additional command area")]
fn news_are_shown(world: &mut BddWorld) {
    expect::text_shown(world, &[NEWS]);
}

#[then("the drop-down menu closes")]
fn news_are_closed(world: &mut BddWorld) {
    expect::text_absent(world, &[NEWS]);
}

#[then("the Options additional command area remains visible behind the menu")]
fn options_behind_menu(world: &mut BddWorld) {
    check(world, &[Claim::Area(Some("Options"), true)]);
}

#[then("iLogic Configuration is displayed")]
#[then("Reset UI Layout and iLogic Configuration are displayed")]
fn options_have_commands(world: &mut BddWorld) {
    for name in [RESET, "iLogic Configuration"] {
        let _ = in_area(world, name);
    }
}

#[when("the user activates Reset UI Layout")]
fn ask_reset(world: &mut BddWorld) {
    click(world, "button", RESET);
}

#[then("a confirmation dialog warns that the UI layout will be reset to its default")]
fn reset_asks(world: &mut BddWorld) {
    let _ = await_control(world, "dialog", "Reset Ribbon");
    expect::text_shown(world, &["The ribbon will return to its default layout."]);
}

#[then("the dialog offers Yes and No")]
fn reset_has_answers(world: &mut BddWorld) {
    for name in ["Yes", "No"] {
        assert!(await_control(world, "button", name).enabled, "{name}");
    }
}

#[when("the user clicks No")]
fn refuse_reset(world: &mut BddWorld) {
    click(world, "button", "No");
}

#[then("the confirmation dialog closes")]
fn reset_is_closed(world: &mut BddWorld) {
    await_absent(world, "dialog", "Reset Ribbon");
}

#[given("the full Tools ribbon uses the Cycle Through All display policy")]
fn tools_cycle(world: &mut BddWorld) {
    let claims = vec![Claim::Tab("Tools", true), Claim::Dock(Dock::Top)];
    establish_claims(world, claims);
    super::display_actions::control_cycles(world);
}

#[given("clicking outside the panel leaves the additional area open")]
fn pinned_area_stays(world: &mut BddWorld) {
    drive::click_free_space(world);
    check(world, &[Claim::Area(Some("Options"), true)]);
}
