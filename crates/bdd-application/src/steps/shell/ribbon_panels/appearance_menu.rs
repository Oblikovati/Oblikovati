// SPDX-License-Identifier: GPL-2.0-only
//! Ribbon Appearance: the size of the commands, and whether they have text.

use super::{
    appearance_titles::{AREA, area_place},
    checks::{RIBBON, check, remember},
    claims::{Claim, Display},
    drive, setup,
    view::RibbonView,
};
use crate::{
    a11y::A11yNode,
    steps::{
        expect,
        shell::live_controls::{await_absent, await_control, click, control, eventually},
    },
    world::BddWorld,
};
use cucumber::{gherkin::Step, given, then, when};

const SUBMENU: &str = "Ribbon Appearance";
const LOOKS: [&str; 5] = ["Text Off", "Small", "Compact", "Large", "Normal"];

fn look_in(step: &Step) -> &'static str {
    let mut looks = LOOKS.into_iter();
    let found = looks.find(|it| step.value.contains(it));
    found.unwrap_or_else(|| panic!("{:?}: expected one of {LOOKS:?}", step.value))
}

pub(super) fn open_looks(world: &mut BddWorld) {
    if control(world, "list item", LOOKS[0]).is_ok() {
        return;
    }
    if !drive::view(world).has_context_menu() {
        drive::open_menu(world);
    }
    click(world, "list item", SUBMENU);
    let _ = await_control(world, "list item", LOOKS[0]);
}

#[when("the user opens Ribbon Appearance")]
#[when("the user opens the Ribbon Appearance submenu")]
#[when("the user opens Ribbon Appearance again")]
#[when("the user reopens the Ribbon Appearance submenu")]
#[when("the user right-clicks a ribbon panel title and opens \"Ribbon Appearance\"")]
#[given("the Ribbon Appearance submenu is open from a panel context menu")]
fn open_submenu(world: &mut BddWorld) {
    open_looks(world);
}

#[given("the Modify panel context menu is open with Ribbon Appearance expanded")]
#[when("the user opens Ribbon Appearance from the Create panel title context menu")]
fn open_submenu_of_panel(world: &mut BddWorld, step: &Step) {
    let modify = step.value.contains("Modify");
    drive::open_title_menu(world, if modify { "Modify" } else { "Create" });
    open_looks(world);
}

#[when(
    regex = r#"^the user selects "?(?:Text Off|Small|Compact|Large|Normal)"? from (?:the )?Ribbon Appearance(?: submenu)?$"#
)]
#[when("the user selects Text Off")]
#[when("the user selects Normal")]
fn choose_look(world: &mut BddWorld, step: &Step) {
    choose_appearance(world, look_in(step));
}

pub(crate) fn choose_appearance(world: &mut BddWorld, look: &str) {
    if let Ok(place) = area_place(&drive::view(world)) {
        let before = &mut world.shell.places_before;
        before.entry(AREA.into()).or_insert(place);
    }
    open_looks(world);
    click(world, "list item", look);
    // The next step must not read the menu that this choice closes.
    await_absent(world, "list item", LOOKS[0]);
}

pub(super) fn assert_look(world: &mut BddWorld, look: &str) {
    open_looks(world);
    eventually("mark of the appearance", || {
        let row = control(world, "list item", look)?;
        let message = || format!("{look}: expected the mark, got {row:?}");
        row.checked.then_some(()).ok_or_else(message)
    });
}

#[then("\"Small\" is marked as selected")]
#[then("\"Compact\" is marked as selected")]
#[then("\"Large\" is marked as selected")]
#[then("\"Text Off\" is marked as selected")]
#[then("\"Normal\" is marked as selected")]
#[then("Text Off is marked as selected")]
#[then("Normal is marked as selected")]
#[then("Normal is still marked as selected")]
#[then("Normal is checked")]
#[then("the Ribbon Appearance submenu marks \"Compact\" as selected")]
#[given("Normal is the checked ribbon appearance")]
fn look_is_marked(world: &mut BddWorld, step: &Step) {
    assert_look(world, look_in(step));
}

/// The mark is in the menu, thus the menu opens and closes again.
#[given("ribbon appearance is set to Normal")]
#[given("Ribbon Appearance is set to Normal")]
#[given("the ribbon appearance is Normal")]
#[given("the Sketch ribbon uses Normal appearance")]
#[then("the ribbon remains in Normal appearance")]
#[then("the full ribbon remains displayed in Normal appearance")]
fn look_is_normal(world: &mut BddWorld) {
    check(world, &[Claim::Display(Display::Full)]);
    assert_look(world, "Normal");
    drive::close_menus(world);
}

#[given("the full 3D Model ribbon uses the Normal appearance")]
#[given("the full 3D Model ribbon uses the Text Off appearance")]
#[given("the full 3D Model ribbon uses the Small appearance")]
#[given("the full 3D Model ribbon uses the Compact appearance")]
fn model_ribbon_has_look(world: &mut BddWorld, step: &Step) {
    let full = Claim::Display(Display::Full);
    setup::establish_claims(world, vec![Claim::Tab("3D Model", true), full]);
    choose_look(world, step);
    assert_look(world, look_in(step));
    drive::close_menus(world);
}

#[then("the submenu offers \"Normal\", \"Text Off\", \"Small\", \"Compact\", and \"Large\"")]
#[then("Text Off, Small, Compact, Large and Reset Ribbon are listed")]
#[then("the submenu offers \"Reset Ribbon\"")]
fn looks_are_listed(world: &mut BddWorld, step: &Step) {
    let rows = LOOKS.into_iter().chain(["Reset Ribbon"]);
    for row in rows.filter(|it| step.value.contains(it)) {
        let _ = await_control(world, "list item", row);
    }
}

#[then("the Ribbon Appearance submenu remains open")]
fn submenu_stays(world: &mut BddWorld) {
    let _ = await_control(world, "list item", LOOKS[0]);
}

#[then("the appearance submenu and panel context menu close")]
#[then("the Ribbon Appearance submenu and panel context menu close")]
fn menus_are_closed(world: &mut BddWorld) {
    expect::menu_open(world, false);
}

/// Buttons that belong to the ribbon itself, not to a command.
fn is_command(node: &A11yNode) -> bool {
    let own = node.name.ends_with(" panel") || node.name.starts_with("More ");
    !own && !node.name.starts_with("Ribbon ")
}

pub(super) fn commands(world: &BddWorld) -> Result<Vec<[i16; 4]>, String> {
    // The ribbon also holds the quick commands and the buttons of the window, above the tabs.
    let [_, top, _, height] = control(world, "tab", "View")?.bounds.unwrap_or_default();
    let view = RibbonView::read(world)?;
    let mut buttons = view.ribbon_buttons();
    buttons.retain(|it| is_command(it));
    let places = buttons.iter().filter_map(|it| it.bounds);
    let places: Vec<_> = places.filter(|it| it[1] >= top + height).collect();
    let some = !places.is_empty();
    some.then_some(places)
        .ok_or_else(|| "expected commands on the ribbon".into())
}

/// Text stands at the right of a small icon, thus only a button with text is much wider than high.
pub(super) fn expect_labels(world: &BddWorld, wanted: bool) {
    eventually("text of the commands", || {
        let places = commands(world)?;
        let with_text = places.iter().find(|[_, _, w, h]| w * 2 > h * 5);
        let message = || format!("expected text = {wanted}, got the wide button {with_text:?}");
        (with_text.is_some() == wanted)
            .then_some(())
            .ok_or_else(message)
    });
}

#[then("command labels are hidden")]
#[then("command icons remain visible without command labels")]
#[then("the Tools command icons are visible without their command labels")]
#[then("the 3D Model command icons are visible without their command labels")]
fn no_labels(world: &mut BddWorld) {
    expect_labels(world, false);
}

#[then("command labels return to the ribbon")]
#[then("command labels are visible on the 3D Model ribbon")]
#[then("the full Tools ribbon and its command labels are visible")]
fn labels_are_back(world: &mut BddWorld) {
    check(world, &[Claim::Display(Display::Full)]);
    expect_labels(world, true);
}

#[then("command labels are hidden while command icons and panel titles remain visible")]
fn only_titles_have_text(world: &mut BddWorld) {
    expect_labels(world, false);
    titles_stay(world);
}

#[then("panel titles remain visible")]
#[then("the Tools panel titles remain visible")]
#[then("the 3D Model panel titles remain visible")]
fn titles_stay(world: &mut BddWorld) {
    check(world, &[Claim::Display(Display::Full)]);
}

fn rows_of(places: &[[i16; 4]]) -> usize {
    let mut tops: Vec<_> = places.iter().map(|it| it[1]).collect();
    tops.sort_unstable();
    tops.dedup();
    tops.len()
}

#[then("multiple command icons are arranged in a single horizontal row")]
#[then("command icons form a dense horizontal layout within the panel groups")]
#[then("its ribbon commands use the compact layout")]
#[then("the Tools ribbon commands still use the compact layout")]
fn commands_have_one_row(world: &mut BddWorld) {
    eventually("rows of the commands", || {
        let places = commands(world)?;
        let good = places.len() > 1 && rows_of(&places) == 1;
        let message = || format!("expected one row, got {places:?}");
        good.then_some(()).ok_or_else(message)
    });
}

#[then("larger command icons appear in two rows without visible command labels")]
#[then("command icons become larger and occupy multiple rows")]
fn commands_have_two_rows(world: &mut BddWorld) {
    eventually("rows of the commands", || {
        let places = commands(world)?;
        let message = || format!("expected two rows, got {places:?}");
        (rows_of(&places) == 2).then_some(()).ok_or_else(message)
    });
    expect_labels(world, false);
}

/// The place of the ribbon is from the last time that its menu opened.
#[then("the command icons are smaller and the command area is shorter")]
#[then("command icons become smaller and the command area becomes shorter")]
fn ribbon_is_lower(world: &mut BddWorld) {
    let [_, _, _, before] = world.shell.places_before[RIBBON];
    eventually("height of the ribbon", || {
        let view = RibbonView::read(world)?;
        let now = view.named("Ribbon").and_then(|it| it.bounds);
        let [_, _, _, now] = now.ok_or("expected the ribbon in the window")?;
        let message = || format!("expected less than {before} points, got {now}");
        (now < before).then_some(()).ok_or_else(message)
    });
}

#[then("the ribbon panels reflow")]
fn panels_moved(world: &mut BddWorld) {
    check(world, &[Claim::Reflow]);
}

#[then("at least one group is displayed as a compact panel button")]
fn one_panel_is_button(world: &mut BddWorld) {
    eventually("button of a panel", || {
        let view = RibbonView::read(world)?;
        let buttons = view.ribbon_buttons();
        let small = buttons.iter().any(|it| it.name.ends_with(" panel"));
        small
            .then_some(())
            .ok_or_else(|| "expected a panel as a button".into())
    });
}

#[when("the user right-clicks the Tools Options panel title")]
fn open_options_menu(world: &mut BddWorld) {
    drive::show_tab(world, "Tools");
    remember(world);
    drive::open_title_menu(world, "Options");
}
