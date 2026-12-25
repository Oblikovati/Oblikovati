// SPDX-License-Identifier: GPL-2.0-only
//! The first states in the feature "ribbon display" that a list of claims cannot read.

use super::{
    checks::check,
    claims::{Claim, Display},
    display_actions::{show_document, visible_tabs},
    expansion_keys::extrusion_row,
    setup::establish_claims,
};
use crate::{
    steps::{
        expect,
        shell::{
            live_controls::{await_control, center, control, eventually},
            shared as ops,
        },
    },
    world::BddWorld,
};
use cucumber::{gherkin::Step, given, then, when};

fn tab_in(step: &Step) -> Option<&'static str> {
    let tabs = ["Place Views", "3D Model", "Manage", "Tools", "View"];
    tabs.into_iter().find(|it| step.value.contains(it))
}

fn show(world: &mut BddWorld, step: &Step, display: Display) {
    let mut claims = vec![Claim::Display(display)];
    claims.extend(tab_in(step).map(|it| Claim::Tab(it, true)));
    establish_claims(world, claims);
}

#[given(
    regex = r"^a part is active in the MCAD Software with the full (?:(?:Manage|Tools|View|3D Model) )?ribbon displayed$"
)]
#[given("the Place Views tab shows its full command groups")]
#[given("the View ribbon tab displays its full groups of commands")]
fn full_ribbon(world: &mut BddWorld, step: &Step) {
    show(world, step, Display::Full);
}

#[given("a part is active in the MCAD Software with Tools active in tabs-only ribbon display")]
#[given("Tools is the active tab in tabs-only ribbon display")]
#[given("the ribbon is in tabs-only display with View active")]
#[given("the ribbon is minimized to tabs with Tools selected")]
fn ribbon_of_tabs(world: &mut BddWorld, step: &Step) {
    show(world, step, Display::Tabs);
}

#[given("the Tools ribbon is minimized to panel buttons")]
#[given("the View ribbon displays compact group buttons")]
fn ribbon_of_buttons(world: &mut BddWorld, step: &Step) {
    show(world, step, Display::Buttons);
}

#[given("no temporary ribbon commands are open")]
fn nothing_is_temporary(world: &mut BddWorld) {
    check(world, &[Claim::Temporary(false)]);
}

#[then("the full Place Views command groups are visible")]
fn place_views_are_full(world: &mut BddWorld) {
    let full = Claim::Display(Display::Full);
    check(world, &[Claim::Tab("Place Views", true), full]);
}

#[given("a drawing is active in the MCAD Software")]
fn drawing_is_active(world: &mut BddWorld) {
    expect::active_document(world, "drawing");
}

#[given(
    "`fixtures/cad/workspace-layout-native.opd` and `fixtures/cad/blank-drawing.odd` are open in the MCAD Software"
)]
fn open_part_and_drawing(world: &mut BddWorld) {
    ops::open_fixture_live(world, "fixtures/cad/workspace-layout-native.opd");
    let _ = ops::open_fixture_doc(world, "fixtures/cad/blank-drawing.odd");
}

#[given("a drawing and a part are open in the MCAD Software")]
fn both_are_open(world: &mut BddWorld) {
    let listed = ops::list_documents(world);
    for kind in ["drawing", "part"] {
        let there = listed.iter().any(|it| it.type_ == kind);
        assert!(there, "expected an open {kind}, got {listed:?}");
    }
}

#[given("the drawing is active with its ribbon in compact group-button mode")]
fn drawing_with_buttons(world: &mut BddWorld) {
    show_document(world, "drawing");
    establish_claims(world, vec![Claim::Display(Display::Buttons)]);
}

#[given("the 3D Model tab is the first visible command tab and is active")]
fn first_tab_is_in_front(world: &mut BddWorld) {
    establish_claims(world, vec![Claim::Tab("3D Model", true)]);
    let tabs = visible_tabs(world);
    assert_eq!(tabs.first().map(|it| &*it.name), Some("3D Model"));
}

#[then("the last visible command tab remains active")]
fn last_tab_is_in_front(world: &mut BddWorld) {
    eventually("last tab", || {
        let tabs = visible_tabs(world);
        let last = tabs.last().ok_or("expected a ribbon tab")?;
        let message = || format!("expected it in front, got {last:?}");
        last.checked.then_some(()).ok_or_else(message)
    });
}

#[given("a part containing an existing extrusion and sketch is active in the MCAD Software")]
fn part_has_extrusion(world: &mut BddWorld) {
    check(world, &[Claim::Part]);
    let _ = eventually("model browser", || extrusion_row(world));
}

/// The arrow is at the left end of the row, and a second click closes the branch.
#[when("the user expands the extrusion in the model browser")]
fn expand_extrusion(world: &mut BddWorld) {
    if control(world, "tree item", SKETCH).is_ok() {
        return;
    }
    let row = eventually("model browser", || extrusion_row(world));
    let [x, y, _, height] = row.bounds.expect("place of the row");
    let arrow = [x + ARROW, y + height / 2];
    world.click_at(arrow).expect("click the arrow of the row");
}

const ARROW: i16 = 8;
const SKETCH: &str = "Sketch1";

#[when("the user double-clicks its sketch")]
fn edit_sketch_of_extrusion(world: &mut BddWorld) {
    let row = await_control(world, "tree item", SKETCH);
    let done = world.double_click_at(center(&row));
    done.expect("double-click the sketch");
}

#[then("the temporary ribbon includes the Finish action")]
fn finish_is_temporary(world: &mut BddWorld) {
    check(world, &[Claim::Temporary(true), Claim::Panel("Exit", true)]);
    let finish = await_control(world, "button", "Finish Sketch");
    assert!(finish.enabled, "Finish Sketch");
}
