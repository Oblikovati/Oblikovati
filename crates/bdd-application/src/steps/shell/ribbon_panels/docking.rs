// SPDX-License-Identifier: GPL-2.0-only
//! A user moves the ribbon to a side of the window, to its own window, and back.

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
        shell::{
            live_controls::{center, click, eventually},
            tabs_docking_frame_group::{assert_sketch_environment, edit_sketch},
        },
    },
    world::BddWorld,
};
use cucumber::{gherkin::Step, given, then, when};
use oblikovati_bdd_core::steps::shell::browser_tree::layout::change_layout;

pub(super) const PLACES: &str = "Docking Positions";
const MODEL: Claim = Claim::Tab("3D Model", true);

pub(super) fn place_in(text: &str) -> Dock {
    let named = [
        ("Left", Dock::Left),
        ("Right", Dock::Right),
        ("Top", Dock::Top),
    ];
    let lower = text.to_lowercase();
    let found = named.iter().find(|it| lower.contains(&it.0.to_lowercase()));
    found.map_or(Dock::Floating, |it| it.1)
}

fn row_of(dock: Dock) -> &'static str {
    match dock {
        Dock::Left => "Left",
        Dock::Right => "Right",
        _ => "Top",
    }
}

#[given("the ribbon is docked at the top")]
#[given("the ribbon is docked at the top with the 3D Model tab selected")]
#[given("a part is active with the full 3D Model ribbon docked at the top")]
#[given("a part is active with the 3D Model ribbon docked at the top")]
#[given("a part is active and the 3D Model ribbon is docked at the top")]
#[given("a part is active in the MCAD Software with the full 3D Model ribbon docked at the top")]
#[given("a part is active in the MCAD Software with the full 3D Model ribbon at the top")]
#[given("a part is active in the MCAD Software with the full 3D Model ribbon selected")]
#[given("a part is active with the 3D Model ribbon docked on the left")]
#[given("a part is active with the 3D Model ribbon docked on the right")]
#[given("the 3D Model ribbon is docked on the left with Modify as a compact group")]
#[given("the ribbon is floating with the 3D Model tab selected")]
#[given("a part is active and the ribbon is floating with 3D Model selected")]
#[given("a part is active and the ribbon is floating")]
fn ribbon_is_at(world: &mut BddWorld, step: &Step) {
    let dock = place_in(&step.value);
    let full = (dock == Dock::Top).then_some(Claim::Display(Display::Full));
    let claims = [Claim::Part, MODEL, Claim::Dock(dock)];
    establish_claims(world, claims.into_iter().chain(full).collect());
}

#[given("the full Manage ribbon is docked at the top")]
fn manage_is_at_top(world: &mut BddWorld) {
    let tab = Claim::Tab("Manage", true);
    establish_claims(world, vec![Claim::Part, tab, Claim::Dock(Dock::Top)]);
}

#[given("panel titles are shown")]
fn titles_are_shown(world: &mut BddWorld) {
    drive::open_menu(world);
    expect::widget_checked(world, &["Show Panel Titles"], true);
    drive::close_menus(world);
}

#[given("the model browser is docked on the left")]
#[then("the model browser is visible on the left of the viewport")]
#[then("the model browser remains visible to the left of the viewport")]
#[then("the model browser remains on the left of the viewport")]
fn browser_is_left(world: &mut BddWorld) {
    let middle = crate::steps::part::part_viewport_center(world)[0];
    eventually("model browser", || {
        let view = RibbonView::read(world)?;
        let row = view.named("Origin").and_then(|it| it.bounds);
        let [x, _, width, _] = row.ok_or("expected the row Origin")?;
        let is_left = x + width.min(120) < middle;
        is_left
            .then_some(())
            .ok_or_else(|| format!("expected it left of {middle}, got {x} + {width}"))
    });
}

#[then("the model browser appears to the right of the ribbon")]
fn browser_is_beside_ribbon(world: &mut BddWorld) {
    eventually("browser beside the ribbon", || {
        let view = RibbonView::read(world)?;
        let place = |name| view.named(name).and_then(|it| it.bounds).ok_or(name);
        let ([x, _, width, _], browser) = (place("Ribbon")?, place("Origin")?);
        let is_right = browser[0] >= x + width;
        is_right
            .then_some(())
            .ok_or_else(|| format!("ribbon {x} + {width}, browser row at {browser:?}"))
    });
}

#[when("the user right-clicks the Modify group title")]
#[when("the user right-clicks the Modify panel title")]
fn open_title_menu(world: &mut BddWorld) {
    drive::open_title_menu(world, "Modify");
}

#[when("the user right-clicks the Manage panel title")]
fn open_manage_menu(world: &mut BddWorld) {
    drive::open_menu(world);
}

#[when("opens Docking Positions")]
#[when("the user opens Docking Positions")]
#[when("the user opens \"Docking Positions\"")]
fn open_places(world: &mut BddWorld) {
    click(world, "list item", PLACES);
}

fn places_of_front_tab(world: &mut BddWorld) {
    let view = RibbonView::read(world).expect("accessible widgets");
    let tab = view.tab().expect("a ribbon tab in front").to_owned();
    drive::open_tab_menu(world, &tab);
    open_places(world);
}

#[when("the user right-clicks the active 3D Model tab and opens Docking Positions")]
#[when("the user opens \"Docking Positions\" from the left-docked ribbon context menu")]
#[when("the user opens Docking Positions from the left-docked ribbon")]
#[when("the user opens Docking Positions from the active ribbon tab")]
fn open_places_of_tab(world: &mut BddWorld) {
    places_of_front_tab(world);
}

#[when("the user right-clicks the active 3D Model tab and chooses Left from Docking Positions")]
#[when("the user chooses Top from the docked ribbon tab menu")]
#[when("the user docks the Sketch ribbon on the left")]
fn choose_place_of_tab(world: &mut BddWorld, step: &Step) {
    places_of_front_tab(world);
    choose_open_place(world, step);
}

/// The menu is open from the step before this one.
#[when("the user chooses Right from the ribbon Docking Positions menu")]
#[when("the user chooses Top from the ribbon Docking Positions menu")]
#[when("the user chooses Top")]
#[when("the user selects Left")]
#[when("the user selects the checked \"Top\" position")]
fn choose_open_place(world: &mut BddWorld, step: &Step) {
    click(world, "list item", row_of(place_in(&step.value)));
}

fn open_area_places(world: &mut BddWorld) {
    change_layout(world);
    let title = in_area(world, "Modify");
    let place = center(&title);
    world.right_click_at(place).expect("open the menu");
    check(world, &[Claim::Menu(true)]);
}

#[when("the user right-clicks the lower Modify title and opens \"Docking Positions\"")]
#[when("the user opens Docking Positions from the expanded title")]
fn open_places_of_area(world: &mut BddWorld) {
    open_area_places(world);
    open_places(world);
}

#[when("the user chooses Left from Docking Positions on its title")]
#[when("the user chooses the checked Top position from Docking Positions on its title")]
fn choose_place_of_area(world: &mut BddWorld, step: &Step) {
    open_places_of_area(world);
    choose_open_place(world, step);
}

#[when("the user chooses Undock Ribbon from its title context menu")]
fn undock_from_area(world: &mut BddWorld) {
    open_area_places(world);
    click(world, "list item", "Undock Ribbon");
}

#[given("the Modify command area is open")]
fn area_is_open(world: &mut BddWorld) {
    drive::open_area(world, "Modify");
    check(world, &[Claim::Area(Some("Modify"), true)]);
}

#[when("the user opens Modify and clicks empty viewport space")]
fn open_area_and_leave(world: &mut BddWorld) {
    area_is_open(world);
    drive::click_free_space(world);
}

#[then("the menu offers Top, Left and Right")]
#[then("the submenu offers Top, Left and Right")]
fn places_are_offered(world: &mut BddWorld) {
    expect::text_shown(world, &["Top", "Left", "Right"]);
}

#[then("Top is checked")]
#[then("Left is checked")]
#[then("\"Left\" is checked")]
#[then("Right is checked")]
fn place_is_marked(world: &mut BddWorld, step: &Step) {
    expect::widget_checked(world, &[row_of(place_in(&step.value))], true);
}

#[then("\"Top\" is checked and the Modify additional commands remain visible")]
fn top_is_marked_with_area(world: &mut BddWorld) {
    expect::widget_checked(world, &["Top"], true);
    check(world, &[Claim::Area(Some("Modify"), true)]);
}

#[then("it offers Customize User Commands and undocks Ribbon")]
#[then("the menu offers Customize User Commands, Undock Ribbon and Docking Positions")]
fn menu_has_commands(world: &mut BddWorld) {
    expect::text_shown(world, &["Customize User Commands", "Undock Ribbon"]);
}

#[then("Show Panel Titles is checked")]
fn titles_are_marked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Show Panel Titles"], true);
}

#[then("the Docking Positions submenu closes and the context menu remains open")]
fn only_places_close(world: &mut BddWorld) {
    expect::text_absent(world, &["Left"]);
    check(world, &[Claim::Menu(true)]);
}

#[then("the context menu closes and the 3D Model ribbon remains docked at the top")]
#[then("the context menu closes and the Manage ribbon remains docked at the top")]
fn menu_closes_at_top(world: &mut BddWorld, step: &Step) {
    let is_manage = step.value.contains("Manage");
    let tab = Claim::Tab(if is_manage { "Manage" } else { "3D Model" }, true);
    check(world, &[Claim::Menu(false), tab, Claim::Dock(Dock::Top)]);
}

#[then("the Manage ribbon remains visible")]
fn manage_stays(world: &mut BddWorld) {
    check(world, &[Claim::Tab("Manage", true)]);
}

#[then("the menus and additional command area close")]
#[then("the menus and Modify command area close")]
fn area_and_menu_close(world: &mut BddWorld) {
    check(world, &[Claim::Menu(false), Claim::Area(None, false)]);
}

#[then("the ribbon tabs are arranged vertically along the left edge")]
#[then("the ribbon tabs and command groups are arranged vertically on the left")]
#[then("the ribbon tabs and command groups are arranged vertically on the right")]
#[then("the 3D Model ribbon is docked vertically on the left")]
fn tabs_are_in_column(world: &mut BddWorld, step: &Step) {
    check(world, &[Claim::Dock(place_in(&step.value))]);
    expect_tabs(world, true);
}

/// The names of three tabs that a part always has.
fn expect_tabs(world: &BddWorld, below: bool) {
    eventually("direction of the tabs", || {
        let view = RibbonView::read(world)?;
        let place = |name| view.named(name).and_then(|it| it.bounds).ok_or(name);
        let tabs = [place("3D Model")?, place("Tools")?, place("View")?];
        let same = |axis: usize| tabs.iter().all(|it| (it[axis] - tabs[0][axis]).abs() < 8);
        let is_right = if below {
            same(0) && !same(1)
        } else {
            same(1) && !same(0)
        };
        let message = || format!("expected them below each other = {below}, got {tabs:?}");
        is_right.then_some(()).ok_or_else(message)
    });
}

#[then("the ribbon tabs and command groups are arranged horizontally above the viewport")]
#[then("the ribbon returns to a horizontal position above the viewport")]
#[then("the ribbon returns to the top dock")]
#[then("the ribbon remains docked at the top")]
#[then("the full 3D Model ribbon remains docked at the top")]
#[then("the full 3D Model ribbon returns to the top")]
#[then("the full ribbon returns to the top")]
fn ribbon_is_on_top(world: &mut BddWorld) {
    check(
        world,
        &[Claim::Dock(Dock::Top), Claim::Display(Display::Full)],
    );
    expect_tabs(world, false);
}

#[then("the ribbon returns to the top with the additional command area closed")]
fn top_without_area(world: &mut BddWorld) {
    check(world, &[Claim::Dock(Dock::Top), Claim::Area(None, false)]);
}

#[then("the ribbon remains docked on the left")]
fn ribbon_stays_left(world: &mut BddWorld) {
    check(world, &[Claim::Dock(Dock::Left)]);
}

#[given(
    "`fixtures/cad/planar-sketch-empty-xy.opd` is open with `Sketch1` being edited and the ribbon docked at the top"
)]
#[given(
    "`fixtures/cad/planar-sketch-empty-xy.opd` is open with Sketch1 being edited in the MCAD Software"
)]
fn sketch_is_edited(world: &mut BddWorld) {
    let file = "fixtures/cad/planar-sketch-empty-xy.opd";
    crate::steps::shell::shared::open_fixture_live(world, file);
    establish_claims(
        world,
        vec![Claim::Dock(Dock::Top), Claim::Display(Display::Full)],
    );
    edit_sketch(world, 0);
    assert_sketch_environment(world);
}
