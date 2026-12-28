// SPDX-License-Identifier: GPL-2.0-only
//! Ribbon Appearance and Show Panel Titles: what the menus change on the ribbon and below it.

use super::{
    appearance_menu::{assert_look, expect_labels, open_looks},
    checks::check,
    claims::{Claim, Display},
    drive, setup,
    view::RibbonView,
};
use crate::{
    steps::{
        expect,
        shell::live_controls::{await_absent, await_control, click, control, eventually},
    },
    world::BddWorld,
};
use cucumber::{gherkin::Step, given, then, when};

const TITLES_ROW: &str = "Show Panel Titles";
const SHOWN_PANELS: [&str; 3] = ["Team Web", "Tutorials", "User Commands"];
const TOOLS_PANELS: [&str; 8] = [
    "Measure",
    "Material and Appearance",
    "Options",
    "Clipboard",
    "Find",
    "Team Web",
    "Tutorials",
    "User Commands",
];

fn tab_of(step: &Step) -> &'static str {
    let tabs = ["3D Model", "Tools", "Sketch"];
    let found = tabs.into_iter().find(|it| step.value.contains(it));
    found.unwrap_or_else(|| panic!("step {:?}: expected one of {tabs:?}", step.value))
}

fn full_ribbon_of(world: &mut BddWorld, tab: &'static str) {
    let full = Claim::Display(Display::Full);
    setup::establish_claims(world, vec![Claim::Part, Claim::Tab(tab, true), full]);
}

/// A wide panel has its title as text; a small panel is a button, and it always has its name.
fn expect_titles(world: &BddWorld, wanted: bool) {
    eventually("titles of the panels", || {
        let view = RibbonView::read(world)?;
        let is_title = |it: &&crate::a11y::A11yNode| {
            it.role == "label" && it.bounds.is_some() && it.name.ends_with(" panel")
        };
        let titles: Vec<_> = view
            .nodes
            .iter()
            .filter(is_title)
            .map(|it| &it.name)
            .collect();
        let message = || format!("expected titles = {wanted}, got {titles:?}");
        (titles.is_empty() != wanted)
            .then_some(())
            .ok_or_else(message)
    });
}

fn expect_titles_row(world: &BddWorld, checked: bool) {
    eventually("row of the context menu", || {
        let row = control(world, "list item", TITLES_ROW)?;
        let message = || format!("expected the mark = {checked}, got {row:?}");
        (row.checked == checked).then_some(()).ok_or_else(message)
    });
}

#[given(
    "`fixtures/cad/workspace-layout-native.opd` is open and active with the full 3D Model ribbon selected in the MCAD Software"
)]
#[given(
    "`fixtures/cad/workspace-layout-native.opd` is open and active with the full Tools ribbon visible in the MCAD Software"
)]
#[given(
    "`fixtures/cad/workspace-layout-native.opd` is open and active with the full Tools ribbon selected in the MCAD Software"
)]
fn part_with_ribbon(world: &mut BddWorld, step: &Step) {
    let part = "fixtures/cad/workspace-layout-native.opd";
    crate::steps::shell::shared::open_fixture_live(world, part);
    full_ribbon_of(world, tab_of(step));
}

#[given("the full Tools ribbon uses the Normal appearance")]
fn set_tools_look_normal(world: &mut BddWorld) {
    full_ribbon_of(world, "Tools");
    super::appearance_menu::choose_appearance(world, "Normal");
    assert_look(world, "Normal");
    drive::close_menus(world);
}

#[then("the Tools ribbon remains in the Normal appearance")]
fn tools_look_is_normal(world: &mut BddWorld) {
    full_ribbon_of(world, "Tools");
    assert_look(world, "Normal");
    drive::close_menus(world);
}

#[given("Team Web, Tutorials, and User Commands are enabled in Show Panels")]
#[given("Team Web is disabled while Tutorials and User Commands are enabled in Show Panels")]
fn set_tools_panels(world: &mut BddWorld, step: &Step) {
    drive::show_tab(world, "Tools");
    let hides_first = step.value.contains("Team Web is disabled");
    for (index, panel) in SHOWN_PANELS.into_iter().enumerate() {
        drive::set_panel(world, panel, index > 0 || !hides_first);
    }
    drive::close_menus(world);
}

#[when(
    "the user cycles the ribbon through panel buttons, panel titles, and tabs only back to the full ribbon"
)]
fn cycle_all_forms(world: &mut BddWorld) {
    for form in [
        Display::Buttons,
        Display::Titles,
        Display::Tabs,
        Display::Full,
    ] {
        click(world, "button", "Ribbon Display");
        check(world, &[Claim::Display(form)]);
    }
}

#[when("the user right-clicks the Options panel title and opens \"Ribbon Appearance\"")]
fn open_looks_of_options(world: &mut BddWorld) {
    drive::open_title_menu(world, "Options");
    open_looks(world);
}

#[when("the user opens the inactive Sketch tab context menu")]
#[when("the user opens the Tools tab context menu")]
#[when("the user opens the 3D Model tab context menu")]
fn open_menu_of_tab(world: &mut BddWorld, step: &Step) {
    drive::open_tab_menu(world, tab_of(step));
}

#[when("the user clears Show Panel Titles")]
#[when("the user selects Show Panel Titles")]
#[when("the user selects Show Panel Titles from that menu")]
fn change_titles(world: &mut BddWorld) {
    click(world, "list item", TITLES_ROW);
}

#[when("the user clears Show Panel Titles from the 3D Model tab context menu")]
fn hide_titles(world: &mut BddWorld) {
    drive::open_tab_menu(world, "3D Model");
    change_titles(world);
}

#[when("the user selects Tools")]
#[when("the user returns to 3D Model")]
#[when("the user clicks the Tools tab while the submenu is open")]
fn choose_tab(world: &mut BddWorld, step: &Step) {
    let tab = tab_of(step);
    click(world, "tab", tab);
    check(world, &[Claim::Tab(tab, true)]);
}

#[when("the user clicks the Modify panel expansion arrow")]
fn click_arrow(world: &mut BddWorld) {
    click(world, "button", "More Modify commands");
}

#[when("the user opens Show Panels from the same context menu")]
fn open_panel_list(world: &mut BddWorld) {
    drive::open_show_panels(world);
}

#[when("the user selects Reset Ribbon")]
fn open_reset(world: &mut BddWorld) {
    open_looks(world);
    click(world, "list item", "Reset Ribbon");
}

#[when("the user selects No")]
#[when("the user selects Yes")]
fn answer_reset(world: &mut BddWorld, step: &Step) {
    let is_yes = step.value.ends_with("Yes");
    click(world, "button", if is_yes { "Yes" } else { "No" });
}

#[then("a confirmation says ribbon customizations will be removed")]
fn reset_asks(world: &mut BddWorld) {
    expect::text_shown(world, &["customizations will be removed"]);
}

#[then("the confirmation closes without resetting the ribbon")]
fn reset_is_cancelled(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    // A reset goes back to the first tab.
    check(
        world,
        &[Claim::Tab("Tools", true), Claim::Display(Display::Full)],
    );
}

#[then("the 3D Model tab becomes active with its full command groups")]
#[then("the Sketch ribbon is displayed")]
#[then("the Tools ribbon is displayed")]
fn full_tab_is_in_front(world: &mut BddWorld, step: &Step) {
    let full = Claim::Display(Display::Full);
    check(world, &[Claim::Tab(tab_of(step), true), full]);
}

#[then("the full Tools ribbon and active part remain visible")]
#[then("the Tools ribbon and active part remain visible")]
fn tools_and_part(world: &mut BddWorld) {
    let full = Claim::Display(Display::Full);
    check(world, &[Claim::Part, Claim::Tab("Tools", true), full]);
    expect::solid_visible(world);
}

#[then(
    "the Tools ribbon displays its standard groups with Team Web visible and Tutorials and User Commands hidden"
)]
fn tools_are_standard(world: &mut BddWorld) {
    let shown = ["Measure", "Options", "Clipboard", "Find", "Team Web"];
    let shown = shown.map(|it| Claim::Panel(it, true));
    let hidden = ["Tutorials", "User Commands"].map(|it| Claim::Panel(it, false));
    check(world, &[Claim::Tab("Tools", true)]);
    check(world, &shown);
    check(world, &hidden);
}

#[given("the full 3D Model ribbon shows panel titles")]
#[given("panel titles are visible")]
fn model_has_titles(world: &mut BddWorld) {
    full_ribbon_of(world, "3D Model");
    expect_titles(world, true);
}

#[then("3D Model remains selected and Show Panel Titles is checked")]
#[then("Show Panel Titles is unchecked and Tools remains selected")]
#[then("Show Panel Titles is unchecked")]
fn titles_row_is(world: &mut BddWorld, step: &Step) {
    expect_titles_row(world, !step.value.contains("unchecked"));
    if step.value.contains("remains") {
        check(world, &[Claim::Tab(tab_of(step), true)]);
    }
}

#[then("3D Model remains selected")]
#[then("Tools remains selected")]
fn tab_stays(world: &mut BddWorld, step: &Step) {
    check(world, &[Claim::Tab(tab_of(step), true)]);
}

#[then("the menu closes and the 3D Model panel titles are hidden")]
#[then("the ribbon panel titles are hidden")]
#[then("the Tools panel titles are hidden")]
#[then("the Tools panel titles are also hidden")]
#[then("the menu closes and the Tools panel titles are visible")]
#[then("the Tools panel titles appear")]
#[then("the 3D Model panel titles are visible")]
#[then("the panel titles return")]
fn titles_are(world: &mut BddWorld, step: &Step) {
    if step.value.contains("menu closes") {
        check(world, &[Claim::Menu(false)]);
    }
    if !step.value.contains("the ribbon panel") && !step.value.contains("return") {
        check(world, &[Claim::Tab(tab_of(step), true)]);
    }
    expect_titles(world, !step.value.contains("hidden"));
}

#[then("the main panel commands remain visible")]
fn commands_stay(world: &mut BddWorld) {
    for command in ["Extrude", "Hole", "Fillet"] {
        let _ = await_control(world, "button", command);
    }
}

#[then("the Modify panel expansion arrow remains visible")]
fn arrow_stays(world: &mut BddWorld) {
    let _ = await_control(world, "button", "More Modify commands");
}

#[then("the appearance submenu closes and the panel context menu remains open")]
#[then("the appearance submenu closes")]
#[then("the panel context menu remains open")]
fn only_first_menu_is_open(world: &mut BddWorld) {
    await_absent(world, "list item", "Text Off");
    check(world, &[Claim::Menu(true)]);
}

#[then(
    "the Show Panels submenu lists Measure, Material and Appearance, Options, Clipboard, Find, Team Web, Tutorials, and User Commands with visibility checks"
)]
fn tools_panels_are_listed(world: &mut BddWorld) {
    check(world, &TOOLS_PANELS.map(|it| Claim::Listed(it, true)));
}

#[then("Team Web, Tutorials, and User Commands are checked in the captured panel state")]
fn shown_panels_have_marks(world: &mut BddWorld) {
    check(world, &SHOWN_PANELS.map(|it| Claim::Checked(it, true)));
}

#[then("the ribbon shows its mixed-size icons and command labels again")]
#[then("the normal mixed-size command layout is restored")]
fn normal_look_is_back(world: &mut BddWorld) {
    expect_labels(world, true);
    eventually("sizes of the commands", || {
        let places = super::appearance_menu::commands(world)?;
        let mut heights: Vec<_> = places.iter().map(|it| it[3]).collect();
        heights.sort_unstable();
        heights.dedup();
        let message = || format!("expected large and small commands, got heights {heights:?}");
        (heights.len() > 1).then_some(()).ok_or_else(message)
    });
}

pub(super) const AREA: &str = "additional commands before the change";

pub(super) fn area_place(view: &RibbonView) -> Result<[i16; 4], String> {
    let area = view.below(Some("Modify"), "additional commands");
    let place = area.and_then(|it| it.bounds);
    place.ok_or_else(|| "expected the additional commands of Modify".into())
}

/// Text stands at the right of the icon, thus only a command with text is much wider than high.
fn expect_area_labels(world: &BddWorld, wanted: bool) {
    let node = super::expansion_actions::in_area(world, "Move Bodies");
    let [_, _, width, height] = node.bounds.expect("a command with an area");
    let has_text = width * 2 > height * 5;
    assert_eq!(has_text, wanted, "text of Move Bodies, {width} x {height}");
}

#[then("its command icons remain visible without their text labels")]
#[then("its command labels are visible again")]
fn area_labels_are(world: &mut BddWorld, step: &Step) {
    expect_area_labels(world, step.value.contains("again"));
}

#[then("the expanded area becomes narrower")]
#[then("the expanded area returns to its wider layout")]
fn area_width_is(world: &mut BddWorld, step: &Step) {
    let before = world.shell.places_before[AREA][2];
    let returns = step.value.contains("returns");
    eventually("width of the area", || {
        let now = area_place(&RibbonView::read(world)?)?[2];
        let good = if returns {
            (now - before).abs() <= 2
        } else {
            now < before
        };
        let message = || format!("expected returned = {returns} from {before}, got {now}");
        good.then_some(()).ok_or_else(message)
    });
}

#[then("the Modify panel title remains visible")]
fn modify_has_title(world: &mut BddWorld) {
    let _ = await_control(world, "label", "Modify panel");
}
