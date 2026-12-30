// SPDX-License-Identifier: GPL-2.0-only
//! The state of the Customize dialog before the first action of a scenario.

use super::{
    checks::expect_empty,
    drive::{self, CATEGORY, choose_category, choose_target, open_from, set_option},
    view::{CustomizeView, check, same},
    wording::{SEPARATOR, category_in, commands_in, targets_in},
};
use crate::{
    a11y::A11yNode,
    steps::shell::{
        live_controls::{click, eventually},
        shared as ops,
    },
    world::BddWorld,
};
use cucumber::{gherkin::Step, given};

const RIBBON_TABS: [&str; 5] = ["3D Model", "Sketch", "Tools", "Manage", "View"];

/// A step before told which custom panel is in front, thus a check of other panels keeps it there.
/// Without such a step, the panel and its ribbon tab are those of the check (#4429).
const NAMED_TARGET: &str = "custom panel that a step put in front";

/// The ribbon tab in front; the dialog starts with the custom panel of this tab.
fn front_tab(world: &BddWorld) -> String {
    eventually("ribbon tab in front", || {
        let nodes = world.query_widgets()?;
        let front =
            |it: &&A11yNode| it.role == "tab" && it.checked && RIBBON_TABS.contains(&&*it.name);
        let found = nodes.iter().find(front).map(|it| it.name.clone());
        found.ok_or_else(|| format!("expected one of {RIBBON_TABS:?} in front"))
    })
}

pub(super) fn ensure_open(world: &mut BddWorld) {
    ops::ensure_live_part(world);
    if CustomizeView::read(world).is_err() {
        let tab = front_tab(world);
        open_from(world, &tab);
    }
}

/// The dialog starts with the custom panel of the ribbon tab in front, thus the tab of the step
/// must be there before the dialog opens.
fn open_from_tab_of(world: &mut BddWorld, text: &str) {
    let target = targets_in(text).first().copied();
    let tab = target.and_then(|name| name.strip_prefix("Part | "));
    let is_closed = CustomizeView::read(world).is_err();
    if let Some(tab) = tab.filter(|_| is_closed) {
        ops::ensure_live_part(world);
        drive::show_ribbon_tab(world, tab);
    }
    ensure_open(world);
}

#[given(
    regex = r"^(?:the )?(?:[Rr]ibbon )?[Cc]ustomization (?:dialog )?(?:is open|shows|displays|has (?:an?|empty|no|staged|only))\b(?: [^K]*)?$"
)]
fn dialog_is_open(world: &mut BddWorld, step: &Step) {
    open_as(world, &step.value);
}

#[given(
    regex = r"^`fixtures/cad/blank-metric-part\.opd` is open and ribbon customization is open with .*$"
)]
fn dialog_is_open_on_blank_part(world: &mut BddWorld, step: &Step) {
    ops::open_fixture_live(world, "fixtures/cad/blank-metric-part.opd");
    drive::show_ribbon_tab(world, "Tools");
    open_as(world, &step.value);
}

/// Put the dialog in the state that the text tells: page, custom panel, category, and rows.
fn open_as(world: &mut BddWorld, text: &str) {
    open_from_tab_of(world, text);
    if text.contains("Marking Menu") {
        return click(world, "tab", "Marking Menu");
    }
    for target in targets_in(text).into_iter().rev() {
        choose_target(world, target);
        let named = &mut world.shell.places_before;
        named.insert(NAMED_TARGET.to_owned(), [0; 4]);
        if text.contains("empty") {
            expect_empty(world);
        }
    }
    if let Some(category) = category_in(text) {
        choose_category(world, category);
    }
    let rows = commands_in(text);
    drive::add(world, &rows);
    if text.contains("applied") {
        drive::press(world, "Apply");
    }
    let pending = !rows.is_empty() && !text.contains("applied");
    check(world, "pending mark", |view| same(view.pending, pending));
}

#[given(
    regex = r"^(?:the )?(?:Part|Assembly) .*(?:targets?|lists?|panel) (?:is|are) (?:initially )?empty.*$"
)]
fn custom_panels_are_empty(world: &mut BddWorld, step: &Step) {
    let shown = CustomizeView::read(world).ok();
    if world.shell.places_before.contains_key(NAMED_TARGET) {
        expect_empty_panels(world, &step.value);
        return choose_target(world, &shown.expect("Customize dialog").target);
    }
    if shown.is_some() {
        drive::close(world);
    }
    open_from_tab_of(world, &step.value);
    expect_empty_panels(world, &step.value);
    match shown {
        Some(view) => choose_category(world, &view.category),
        None => drive::close(world),
    }
}

/// The first custom panel of the step stays in front.
fn expect_empty_panels(world: &mut BddWorld, text: &str) {
    for target in targets_in(text).into_iter().rev() {
        choose_target(world, target);
        expect_empty(world);
    }
}

#[given(regex = r"^(?:the )?(?:command|source|available command) (?:category|source) is .*$")]
#[given(regex = r"^All Commands is (?:selected|shown in the available-command list)$")]
fn category_is(world: &mut BddWorld, step: &Step) {
    let category = category_in(&step.value).expect("a command category in the step");
    choose_category(world, category);
    if step.value.contains("ascending") {
        super::order::expect_name_order(world, false);
    }
}

#[given("\"2-D Drawing\", \"2D Sketches\" and \"3D Annotations\" are staged in that order")]
#[given("\"2D Sketches\" and \"3D Annotations\" are staged in that order")]
#[given("\"2D Sketches\" has been staged in the target list")]
#[given("\"2D Sketches\" is staged in the target list")]
#[given("\"2D Sketches\" is staged with Large and Text unchecked")]
#[given("2D Sketches and 3D Annotations are staged on Part Tools in that order")]
#[given("2D Sketches has been staged in the target list")]
#[given("2D Sketches has been staged with Large and Text unchecked")]
#[given("2D Sketches is staged on Part Manage")]
#[given("2D Sketches, 3D Annotations and 3D PDF have been staged in that order")]
#[given("3D Annotations is staged after 2D Sketches on Part Tools but has not been applied")]
#[given("3D Annotations is staged on Part Tools")]
#[given(regex = r"^the user has staged .*$")]
fn rows_are_staged(world: &mut BddWorld, step: &Step) {
    if let Some(target) = targets_in(&step.value).first() {
        let shown = CustomizeView::read(world).expect("Customize dialog").target;
        if shown != *target {
            choose_target(world, target);
        }
    }
    let wanted = rows_of(step);
    let view = CustomizeView::read(world).expect("Customize dialog");
    let staged = view.staged_names();
    // A step also names the row that is there already, for example "3D PDF is staged after ...".
    let is_new = |row: &&&str| **row == SEPARATOR || !staged.contains(*row);
    let new: Vec<&str> = wanted.iter().filter(is_new).copied().collect();
    drive::add(world, &new);
    check(world, "options of the staged rows", |view| {
        let set = view
            .staged
            .iter()
            .any(|row| row.large.checked || row.text.checked);
        same(set, false)
    });
}

/// The rows of the data table, or the rows that the text of the step names.
pub(super) fn rows_of(step: &Step) -> Vec<&'static str> {
    let Some(table) = &step.table else {
        return commands_in(&step.value);
    };
    commands_in(&table.rows.concat().join("\n"))
}

#[given(
    regex = r"^(?:its|both commands have|both staged rows have|all three staged rows have|the) Large (?:and Text|option is).*$"
)]
fn options_are(world: &mut BddWorld, step: &Step) {
    let on = step.value.ends_with(" checked");
    let rows = CustomizeView::read(world).expect("Customize dialog");
    for row in rows.staged_names() {
        set_option(world, row, "Large", on);
        set_option(world, row, "Text", on);
    }
}

#[given(regex = r"^Part Manage is the selected target$")]
fn manage_is_selected(world: &mut BddWorld) {
    choose_target(world, "Part | Manage");
}

#[given("the Macros category has no macro commands available in this session")]
fn no_macros(world: &mut BddWorld) {
    let before = CustomizeView::read(world)
        .expect("Customize dialog")
        .category;
    choose_category(world, "Macros");
    check(world, "macro commands", |view| {
        same(view.source_names(), vec![SEPARATOR])
    });
    choose_category(world, &before);
}

#[given("2D Sketches is selected in the available commands list")]
#[given("\"2D Sketches\" is selected in the available commands list")]
fn source_is_selected(world: &mut BddWorld) {
    ensure_open(world);
    drive::point_at_source(world, "2D Sketches", drive::Press::Click);
}

#[given("\"2D Sketches\" is available in the source list")]
fn source_is_available(world: &mut BddWorld) {
    ensure_open(world);
    check(world, "available commands", |view| {
        view.source_row("2D Sketches").map(drop)
    });
}

#[given("the 2D Sketches target row is selected")]
fn staged_is_selected(world: &mut BddWorld) {
    drive::point_at_staged(world, "2D Sketches", drive::Press::Click);
}

#[given("the target contains \"Cancel Sketch\", a separator, and \"Finish Sketch\" in that order")]
fn exit_rows_are_staged(world: &mut BddWorld) {
    drive::add(world, &["Cancel Sketch", SEPARATOR, "Finish Sketch"]);
}

#[given("the target shows a pending-change marker")]
fn staged_change_is_pending(world: &mut BddWorld) {
    check(world, "pending mark", |view| same(view.pending, true));
}

#[given("there are no pending customization changes")]
#[given("no customization change is pending")]
#[given("the current customization has no staged changes")]
fn nothing_is_pending(world: &mut BddWorld) {
    ensure_open(world);
    super::checks::expect_no_change(world);
}

#[given("the Tools ribbon tab is selected")]
#[given("a part is active in the MCAD Software with the Tools ribbon visible")]
fn tools_tab(world: &mut BddWorld) {
    ops::ensure_live_part(world);
    drive::show_ribbon_tab(world, "Tools");
}

/// The application keeps the display of the scenario before, which can be only the tabs (#4429).
#[given("a part is active in the MCAD Software with the full Tools ribbon visible")]
#[given("the full Tools ribbon is visible")]
fn full_tools_ribbon(world: &mut BddWorld) {
    ops::ensure_live_part(world);
    crate::steps::shell::ribbon_panels::ensure_full_ribbon(world, "Tools");
}

#[given("the View ribbon tab is selected")]
fn view_tab(world: &mut BddWorld) {
    drive::show_ribbon_tab(world, "View");
}

#[given("a part is active in the MCAD Software with the full 3D Model ribbon visible")]
#[given("the full 3D Model ribbon is visible")]
fn model_tab(world: &mut BddWorld) {
    crate::steps::shell::ribbon_panels::ensure_full_ribbon(world, "3D Model");
}

#[given("ribbon customization has not been opened earlier in the captured session")]
fn first_opening(world: &mut BddWorld) {
    // Each scenario starts its own process, thus an open dialog is the only possible trace.
    assert!(
        CustomizeView::read(world).is_err(),
        "expected no open Customize dialog"
    );
    let list = world.query_widgets().expect("accessible widgets");
    assert!(
        !list.iter().any(|it| it.name == CATEGORY),
        "expected no command list"
    );
}

#[given(
    "the MCAD Software starts with a writable copy of `fixtures/preferences/ribbon-normal` as its configuration directory"
)]
fn start_with_normal_profile(world: &mut BddWorld) {
    const PROFILE: &str = "fixtures/preferences/ribbon-normal";
    let profile = world
        .copy_pinned_fixture(PROFILE)
        .expect("copy the profile");
    // The snapshot has only the README of the profile; the harness makes the settings file.
    world
        .copy_pinned_fixture(&format!("{PROFILE}/ribbon-customization.xml"))
        .expect("copy the ribbon settings");
    world
        .launch_app_with_profile(&profile)
        .expect("start the application with the profile");
}
