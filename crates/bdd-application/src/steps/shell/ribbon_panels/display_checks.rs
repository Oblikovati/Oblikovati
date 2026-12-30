// SPDX-License-Identifier: GPL-2.0-only
//! What the user sees of a minimized ribbon, of its menu, and of the window below it.

use super::{
    actions::tab_in,
    checks::{RIBBON, check},
    claims::{Claim, Display},
    view::RibbonView,
};
use crate::{
    steps::{
        expect,
        shell::{
            live_controls::{await_absent, await_control, click, control, eventually},
            shared as ops,
        },
    },
    world::BddWorld,
};
use cucumber::{gherkin::Step, then, when};

const TABS_ROW: &str = "Minimize to Tabs";
const TITLES_ROW: &str = "Minimize to Panel Titles";
const BUTTONS_ROW: &str = "Minimize to Panel Buttons";

#[then("Minimize to Panel Buttons is selected")]
#[then("Minimize to Panel Titles is selected")]
#[then("Minimize to Tabs is marked as selected")]
fn row_is_marked(world: &mut BddWorld, step: &Step) {
    let rows = [TABS_ROW, TITLES_ROW, BUTTONS_ROW];
    let row = rows.into_iter().find(|it| step.value.contains(it));
    let row = row.expect("a row of the display menu in the step");
    eventually("mark of the display menu", || {
        let node = control(world, "list item", row)?;
        let marked = node.checked.then_some(());
        marked.ok_or_else(|| format!("expected the mark, got {node:?}"))
    });
}

#[then("the menu offers minimization to tabs, panel titles and panel buttons")]
fn menu_has_forms(world: &mut BddWorld) {
    for row in [TABS_ROW, TITLES_ROW, BUTTONS_ROW] {
        let _ = await_control(world, "list item", row);
    }
}

#[then("it offers a cycle-through-all choice")]
fn menu_has_cycle(world: &mut BddWorld) {
    let _ = await_control(world, "list item", "Cycle through All");
}

/// The mark is only in the menu, thus the user opens it again to see that it stayed.
#[then("the menu closes without changing the display policy")]
fn policy_is_the_same(world: &mut BddWorld) {
    await_absent(world, "list item", TABS_ROW);
    check(world, &[Claim::Display(Display::Full)]);
    click(world, "button", "Ribbon Display Options");
    assert!(
        await_control(world, "list item", TABS_ROW).checked,
        "mark of {TABS_ROW}"
    );
    ops::tap_live_key(world, "Escape");
    await_absent(world, "list item", TABS_ROW);
}

/// The view starts below the ribbon, thus a lower edge that goes up gives it more space.
#[then("the viewport has more vertical space")]
#[then("the drawing workspace has more vertical space")]
fn view_is_higher(world: &mut BddWorld) {
    let [_, y, _, height] = world.shell.places_before[RIBBON];
    eventually("space below the ribbon", || {
        let view = RibbonView::read(world)?;
        let now = view.named("Ribbon").and_then(|it| it.bounds);
        let now = now.ok_or("expected the ribbon in the window")?;
        let grown = now[1] + now[3] < y + height;
        grown
            .then_some(())
            .ok_or_else(|| format!("expected an edge above {}, got {now:?}", y + height))
    });
}

#[then("a temporary panel displays that group's commands")]
#[then("a temporary Create panel displays drawing-view commands")]
#[then("a temporary Modify panel displays modification commands")]
#[then("a temporary Options panel opens below the ribbon")]
fn temporary_has_commands(world: &mut BddWorld) {
    eventually("temporary commands", || {
        let view = RibbonView::read(world)?;
        let commands = view.temporary_commands();
        let some = !commands.is_empty();
        some.then_some(())
            .ok_or_else(|| "expected commands in the temporary panel".to_owned())
    });
}

#[then("the ribbon shows compact Create, Modify, Sketch and Sheets group buttons")]
#[then("its ribbon displays compact Create, Modify, Sketch and Sheets group buttons")]
#[then("those buttons include Sketch, Create and Modify")]
fn compact_buttons(world: &mut BddWorld, step: &Step) {
    let names = ["Create", "Modify", "Sketch", "Sheets"];
    for name in names.into_iter().filter(|it| step.value.contains(it)) {
        let _ = await_control(world, "button", &format!("{name} panel"));
    }
    check(world, &[Claim::Display(Display::Buttons)]);
}

#[then("Tools becomes the active tab")]
#[then("View becomes the active tab")]
#[then("Manage becomes the active tab")]
#[then("Manage remains active in tabs-only display")]
#[then("View remains the active tab in tabs-only display")]
#[then("Tools remains the active tab in tabs-only display")]
#[then("the ribbon remains minimized to tabs with Tools selected")]
fn tab_is_in_front(world: &mut BddWorld, step: &Step) {
    let mut claims = vec![Claim::Tab(tab_in(step), true)];
    if step.value.contains("tabs") {
        claims.push(Claim::Display(Display::Tabs));
    }
    check(world, &claims);
}

#[then("its command groups remain visible")]
fn groups_remain(world: &mut BddWorld) {
    check(world, &[Claim::Display(Display::Full)]);
}

#[then("the ribbon remains in tabs-only display without opening temporary commands")]
fn nothing_opened(world: &mut BddWorld) {
    check(
        world,
        &[Claim::Display(Display::Tabs), Claim::Temporary(false)],
    );
}

#[then("the temporary Tools command groups replace the View command groups")]
#[then("temporary Manage command groups replace the Tools command groups")]
fn other_groups_are_temporary(world: &mut BddWorld, step: &Step) {
    let manage = step.value.contains("Manage");
    let tab = if manage { "Manage" } else { "Tools" };
    check(world, &[Claim::Tab(tab, true), Claim::Temporary(true)]);
}

#[then("the temporary part-context commands are closed")]
fn temporary_is_closed(world: &mut BddWorld) {
    check(world, &[Claim::Temporary(false)]);
}

#[then("the Document Settings dialog opens for the active part")]
#[then("the active part's Document Settings dialog opens")]
fn settings_are_open(world: &mut BddWorld) {
    check(world, &[Claim::Part]);
    expect::panel_open(world, &["Document Settings"], true);
}

#[then("Standard is the selected tab")]
fn standard_is_in_front(world: &mut BddWorld) {
    assert!(
        await_control(world, "tab", "Standard").checked,
        "tab Standard"
    );
}

#[then("the dialog and temporary Options panel are closed")]
fn settings_are_closed(world: &mut BddWorld) {
    expect::panel_open(world, &["Document Settings"], false);
    check(world, &[Claim::Temporary(false)]);
}

#[then("Finish is available in an Exit group")]
fn finish_is_there(world: &mut BddWorld) {
    let _ = eventually("Exit panel", || {
        let view = RibbonView::read(world)?;
        let panel = view.panel("Exit");
        panel.ok_or_else(|| "expected the panel Exit".to_owned())
    });
    assert!(
        await_control(world, "button", "Finish Sketch").enabled,
        "Finish"
    );
}

#[then("sketch editing ends and the part model is displayed")]
fn sketch_is_closed(world: &mut BddWorld) {
    check(world, &[Claim::Sketch(false)]);
    check(world, &[Claim::Part]);
}

#[then("the Measure panel opens over the workspace")]
fn measure_is_open(world: &mut BddWorld) {
    expect::panel_open(world, &["Measure"], true);
}

/// Measure needs a model, thus it tells the two contexts of the Tools tab apart.
#[then("the full Tools ribbon remains displayed with Home-context commands")]
#[then("the full Tools ribbon is displayed with part-context commands")]
fn tools_have_context(world: &mut BddWorld, step: &Step) {
    let of_home = step.value.contains("Home");
    let place = if of_home { Claim::Home } else { Claim::Part };
    let full = Claim::Display(Display::Full);
    check(world, &[place, full, Claim::Tab("Tools", true)]);
    eventually("context of Measure", || {
        let ready = control(world, "button", "Measure").is_ok_and(|it| it.enabled);
        let right = (ready != of_home).then_some(());
        right.ok_or_else(|| format!("Measure: expected enabled = {}, got {ready}", !of_home))
    });
}

#[then("the part workspace and its model browser are displayed")]
fn part_is_shown(world: &mut BddWorld) {
    check(world, &[Claim::Part]);
    expect::browser_rows(world, &["Origin"], true);
}

#[when("the user starts Shell")]
#[when("the user selects the 3D Model tab and opens Shell from the Modify group")]
fn start_shell(world: &mut BddWorld, step: &Step) {
    if step.value.contains("3D Model tab") {
        click(world, "tab", "3D Model");
    }
    click(world, "button", "Shell");
}
