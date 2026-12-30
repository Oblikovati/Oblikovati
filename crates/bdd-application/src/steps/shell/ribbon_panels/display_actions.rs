// SPDX-License-Identifier: GPL-2.0-only
//! The user changes what stays of the ribbon, and opens the commands of a minimized ribbon.

use super::{
    actions::{panel_in, tab_in},
    checks::{check, remember},
    claims::{Claim, Display},
    drive,
    view::RibbonView,
};
use crate::{
    steps::shell::{
        live_controls::{await_control, center, click, control, eventually, nodes},
        live_shell::active_document_type,
        shared as ops,
    },
    world::BddWorld,
};
use cucumber::{gherkin::Step, given, when};
use oblikovati_bdd_core::steps::shell::browser_tree::layout::change_layout;

const OPTIONS: &str = "Ribbon Display Options";
const CYCLE: &str = "Cycle through All";
const ROWS: [&str; 3] = [
    "Minimize to Tabs",
    "Minimize to Panel Titles",
    "Minimize to Panel Buttons",
];

fn choose_row(world: &mut BddWorld, row: &str) {
    change_layout(world);
    remember(world);
    if control(world, "list item", ROWS[0]).is_err() {
        click(world, "button", OPTIONS);
    }
    click(world, "list item", row);
}

#[when("the user selects Minimize to Panel Titles")]
#[when("the user selects Minimize to Panel Buttons")]
#[when("the user selects \"Minimize to Tabs\"")]
#[when("the user chooses Minimize to Panel Buttons from the ribbon display menu")]
#[when("the user chooses Minimize to Panel Buttons")]
#[when("the user chooses Minimize to Panel Titles")]
#[when("the user chooses Minimize to Tabs")]
fn choose_display(world: &mut BddWorld, step: &Step) {
    let row = ROWS.into_iter().find(|it| step.value.contains(it));
    choose_row(world, row.expect("a row of the display menu in the step"));
}

/// The control then goes through each form of the ribbon.
#[given("the ribbon display control is configured to cycle through all modes")]
#[given("the ribbon display control is set to cycle through all modes")]
pub(super) fn control_cycles(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    choose_row(world, CYCLE);
    drive::set_display(world, Display::Full);
}

/// The control then goes between the full ribbon and one other form.
#[given("Minimize to Tabs is the selected ribbon display mode")]
#[given("Minimize to Tabs is the selected ribbon display policy")]
#[given("the ribbon display policy is \"Minimize to Tabs\"")]
#[given("the ribbon display control is set to toggle between the full ribbon and tabs only")]
#[given("the ribbon display control toggles between full display and tabs only")]
#[given(
    "the display control is configured to toggle between the full ribbon and compact group buttons"
)]
fn control_toggles(world: &mut BddWorld, step: &Step) {
    ops::ensure_app_running(world);
    let before = drive::view(world).display();
    let buttons = step.value.contains("group buttons");
    let small = if buttons {
        Display::Buttons
    } else {
        Display::Tabs
    };
    drive::set_policy(world, small);
    drive::set_display(world, Display::Full);
    // This step comes after the state of the ribbon, and must not change it.
    if step.value.contains('"') && before == small {
        drive::set_display(world, small);
    }
}

#[when("the user dismisses the menu with Escape")]
fn dismiss_menu(world: &mut BddWorld) {
    ops::tap_live_key(world, "Escape");
}

/// The strip of a minimized ribbon has one button for each panel.
#[when("the user selects the Windows group button")]
#[when("the user selects the Windows group title")]
#[when("the user selects the Create group button")]
#[when("the user selects the Modify group button")]
#[when("the user clicks the Options panel button")]
#[when("the user clicks the Options panel button again")]
#[when("the user clicks the Appearance panel button")]
#[when("the user clicks the Windows panel button")]
#[when("the user clicks the Windows panel button again")]
#[when("the user opens the Options panel")]
fn click_group(world: &mut BddWorld, step: &Step) {
    click(world, "button", &format!("{} panel", panel_in(step)));
}

#[when("the user selects the 3D Model tab")]
#[when("the user selects the View tab")]
#[when("the user selects the Annotate tab")]
#[when("the user selects the Tools tab")]
#[when("the user selects the visible Tools tab")]
#[when("the user selects the Tools ribbon tab")]
#[when("the user clicks the Tools ribbon tab")]
#[when("the user clicks the Tools tab")]
#[when("the user clicks the Tools tab again")]
#[when("the user clicks the selected Tools tab")]
#[when("the user clicks the visible Tools tab")]
#[when("the user clicks the Sketch tab")]
fn click_tab(world: &mut BddWorld, step: &Step) {
    click(world, "tab", tab_in(step));
}

#[when(
    regex = r"^the user double-clicks the (?:active|inactive) (?:Tools|View|Place Views) tab(?: again| three more times)?$"
)]
fn double_click_tab(world: &mut BddWorld, step: &Step) {
    let times = if step.value.ends_with("three more times") {
        3
    } else {
        1
    };
    let name = ["Place Views", "Tools", "View"];
    let name = name.into_iter().find(|it| step.value.contains(it));
    for _ in 0..times {
        let node = await_control(world, "tab", name.expect("a tab in the step"));
        world
            .double_click_at(center(&node))
            .expect("double-click the tab");
        // A third click directly after two others is not a new double-click.
        std::thread::sleep(std::time::Duration::from_millis(600));
    }
}

fn scroll_over(world: &mut BddWorld, [x, y]: [i16; 2], down: bool) {
    let notches = if down { -1 } else { 1 };
    world.scroll_at(x, y, notches).expect("turn the wheel");
    world.shell.places_before.insert(WHEEL.into(), [x, y, 0, 0]);
}

const WHEEL: &str = "pointer on the tabs";

pub(super) fn visible_tabs(world: &BddWorld) -> Vec<crate::a11y::A11yNode> {
    let own = |name: &str| super::claims::TABS.contains(&name);
    let mut tabs = nodes(world);
    tabs.retain(|it| it.role == "tab" && own(&it.name));
    tabs.sort_by_key(|it| it.bounds.map(|place| place[0]));
    tabs
}

#[when("the user scrolls down over the Tools tab")]
#[when("the user scrolls up over the 3D Model tab")]
fn scroll_over_tab(world: &mut BddWorld, step: &Step) {
    let node = await_control(world, "tab", tab_in(step));
    scroll_over(world, center(&node), step.value.contains(" down "));
}

#[when("the user scrolls up over the same position on the tab row")]
fn scroll_back(world: &mut BddWorld) {
    let [x, y, ..] = world.shell.places_before[WHEEL];
    scroll_over(world, [x, y], false);
}

#[when("the user selects the last visible command tab")]
fn click_last_tab(world: &mut BddWorld) {
    let tabs = visible_tabs(world);
    let name = tabs.last().expect("a ribbon tab").name.clone();
    click(world, "tab", &name);
}

#[when("the user scrolls down over the last visible command tab")]
fn scroll_over_last_tab(world: &mut BddWorld) {
    let tabs = visible_tabs(world);
    scroll_over(world, center(tabs.last().expect("a ribbon tab")), true);
}

/// Click the tab of the first open document of a type.
pub(super) fn show_document(world: &mut BddWorld, kind: &str) {
    let listed = ops::list_documents(world);
    let row = listed.iter().find(|it| it.type_ == kind);
    let name = &row
        .unwrap_or_else(|| panic!("open {kind}: expected one, got {listed:?}"))
        .name;
    click(world, "tab", name);
    eventually("document in front", || {
        let front = active_document_type(world);
        let there = front.as_deref() == Some(kind);
        there
            .then_some(())
            .ok_or_else(|| format!("expected a {kind} in front, got {front:?}"))
    });
}

#[when("the user activates the part document")]
#[when("the user selects the open part document tab")]
fn show_part(world: &mut BddWorld) {
    show_document(world, "part");
}

#[when("the user returns to the drawing document")]
fn show_drawing(world: &mut BddWorld) {
    show_document(world, "drawing");
}

#[when("the user selects the Home document tab")]
fn show_home(world: &mut BddWorld) {
    click(world, "tab", "Home");
    check(world, &[Claim::Home]);
}

#[when("the user selects Finish")]
fn finish(world: &mut BddWorld) {
    click(world, "button", "Finish Sketch");
}

#[when("the user selects Document Settings")]
fn open_document_settings(world: &mut BddWorld) {
    click(world, "button", "Document Settings");
}

#[when("the user selects Measure")]
fn start_measure(world: &mut BddWorld) {
    click(world, "button", "Measure");
}

/// The free part of the view is away from the model and from each open panel.
#[when("the user clicks in an empty area of the viewport")]
#[when("the user clicks empty viewport space outside the panel")]
#[when("the user clicks in the viewport outside the menu")]
#[when("the user clicks an empty area of the drawing outside the panel")]
fn click_beside(world: &mut BddWorld) {
    drive::click_free_space(world);
}

#[given("the temporary Create group panel is open")]
fn create_is_open(world: &mut BddWorld) {
    click(world, "button", "Create panel");
    check(world, &[Claim::Temporary(true)]);
}

#[given("the temporary View command groups are open")]
#[given("the temporary Tools command groups are open")]
fn tab_is_open(world: &mut BddWorld, step: &Step) {
    let view = RibbonView::read(world).expect("accessible widgets");
    if view.named("Temporary ribbon panel").is_none() {
        click(world, "tab", tab_in(step));
    }
    check(world, &[Claim::Temporary(true)]);
}
