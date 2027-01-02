// SPDX-License-Identifier: GPL-2.0-only
//! Steps that open documents and move between their tabs (#4308).

use super::{ops, tab_driver as tabs};
use crate::{steps::shell::live_shell::capture_and_verify_vulkan_frame, world::BddWorld};
use cucumber::{gherkin::Step, given, then, when};

/// The paths between backquotes, in the order of the step text.
fn quoted_paths(text: &str) -> Vec<String> {
    let parts = text.split('`').skip(1).step_by(2);
    parts.map(str::to_owned).collect()
}

#[given("`fixtures/cad/quick-access-toolbar/PartOne.opd` is open")]
#[given("`fixtures/cad/quick-access-toolbar/PartOne.opd` is open and active")]
#[given(
    "`fixtures/cad/quick-access-toolbar/PartOne.opd` and `fixtures/cad/quick-access-toolbar/PartTwo.opd` are open"
)]
#[given(
    "`fixtures/cad/quick-access-toolbar/PartOne.opd` and `fixtures/cad/quick-access-toolbar/PartTwo.opd` are open in that order"
)]
#[given(
    "`fixtures/cad/quick-access-toolbar/PartOne.opd` and `fixtures/cad/quick-access-toolbar/PartTwo.opd` are open as adjacent tabs in that order"
)]
#[given(
    "`fixtures/cad/quick-access-toolbar/PartOne.opd` and `fixtures/cad/quick-access-toolbar/PartTwo.opd` are open as neighboring tabs in that order"
)]
#[given(
    "`fixtures/cad/quick-access-toolbar/PartOne.opd` and `fixtures/cad/planar-sketch-empty-xy.opd` are open"
)]
#[given(
    "`fixtures/cad/planar-sketch-empty-xy.opd` and `fixtures/cad/revolve/revolve-profile.opd` are open in that order"
)]
#[given(
    "`fixtures/cad/blank-drawing.odd` and `fixtures/cad/quick-access-toolbar/PartOne.opd` are open"
)]
#[given(
    "`fixtures/cad/quick-access-toolbar/PartOne.opd`, `fixtures/cad/quick-access-toolbar/PartTwo.opd` and `fixtures/cad/blank-drawing.odd` are open"
)]
#[given(
    "`fixtures/cad/quick-access-toolbar/PartOne.opd`, `fixtures/cad/quick-access-toolbar/PartTwo.opd` and `fixtures/cad/revolve/revolve-profile.opd` are open"
)]
#[given(
    "`fixtures/cad/quick-access-toolbar/PartOne.opd`, `fixtures/cad/quick-access-toolbar/PartTwo.opd`, `fixtures/cad/revolve/revolve-profile.opd` and `fixtures/cad/blank-drawing.odd` are open in that order"
)]
fn open_named_documents(world: &mut BddWorld, step: &Step) {
    let paths = quoted_paths(&step.value);
    assert!(
        !paths.is_empty(),
        "expected a quoted path in {:?}",
        step.value
    );
    for path in &paths {
        ops::open_fixture(world, path);
    }
    let last = tabs::opened(world, paths.len() - 1);
    tabs::assert_active(world, &last);
}

#[given("the first part is active")]
#[given("the first document tab is active")]
#[given("the left-hand part is active")]
#[given("PartOne is active")]
fn first_document_is_active(world: &mut BddWorld) {
    let first = tabs::opened(world, 0);
    tabs::make_active(world, &first);
}

#[given("the part on the right is active")]
fn second_document_is_active(world: &mut BddWorld) {
    let second = tabs::opened(world, 1);
    tabs::make_active(world, &second);
}

#[given("the part is active")]
fn the_part_is_active(world: &mut BddWorld) {
    let part = tabs::opened_kind(world, "part");
    tabs::make_active(world, &part);
}

#[given("the drawing is active")]
#[given("the drawing is active and its tab is visible")]
fn the_drawing_is_active(world: &mut BddWorld) {
    let drawing = tabs::opened_kind(world, "drawing");
    tabs::make_active(world, &drawing);
}

#[when("the user selects the first part's document tab")]
#[when("I select the first part's document tab")]
fn select_first_tab(world: &mut BddWorld) {
    let first = tabs::opened(world, 0);
    tabs::click_tab(world, &first);
}

#[when("the user selects the second part's document tab")]
#[when("I select the second part's document tab")]
fn select_second_tab(world: &mut BddWorld) {
    let second = tabs::opened(world, 1);
    tabs::click_tab(world, &second);
}

#[then("the first part becomes active")]
#[then("the first part remains active")]
#[then("the first part remains active in the workspace")]
#[then("the first document tab becomes active again")]
#[then("the part on the left becomes active")]
#[then("the original part remains displayed in the workspace")]
fn first_document_is_shown(world: &mut BddWorld) {
    let first = tabs::opened(world, 0);
    tabs::assert_active(world, &first);
}

#[then("the second part becomes active")]
#[then("the next document tab becomes active")]
#[then("the right-hand part becomes active")]
#[then("the part on the right becomes active again")]
fn second_document_is_shown(world: &mut BddWorld) {
    let second = tabs::opened(world, 1);
    tabs::assert_active(world, &second);
}

#[then("the first part remains open")]
#[then("the first document remains open")]
#[then("the left-hand part remains open")]
fn first_document_stays_open(world: &mut BddWorld) {
    let first = tabs::opened(world, 0);
    tabs::assert_open(world, &first);
}

#[then("the second part remains open")]
#[then("the next document remains open")]
#[then("the second part remains available as an open tab")]
fn second_document_stays_open(world: &mut BddWorld) {
    let second = tabs::opened(world, 1);
    tabs::assert_open(world, &second);
}

#[then("the drawing becomes active")]
#[then("the drawing remains active")]
fn the_drawing_is_shown(world: &mut BddWorld) {
    let drawing = tabs::opened_kind(world, "drawing");
    tabs::assert_active(world, &drawing);
}

#[then("the drawing remains open")]
fn the_drawing_stays_open(world: &mut BddWorld) {
    let drawing = tabs::opened_kind(world, "drawing");
    tabs::assert_open(world, &drawing);
}

/// The rectangle of the profile has 4 lines, and the viewport draws it.
#[then("its rectangular profile appears in the viewport")]
fn rectangle_is_shown(world: &mut BddWorld) {
    let client = world.client().expect("wire client");
    let found = client.sketch().entities(&Default::default());
    let lines = found.expect("sketch.entities").entities.unwrap_or_default();
    let lines = lines.iter().filter(|entity| entity.kind == "line").count();
    assert!(
        lines >= 4,
        "expected the 4 sides of a rectangle, got {lines}"
    );
    capture_and_verify_vulkan_frame(world, "rectangular-profile");
}

#[then("the application title identifies the second part")]
fn title_names_second_part(world: &mut BddWorld) {
    let second = tabs::opened(world, 1);
    let title = format!("{} - Oblikovati", second.name);
    tabs::eventually("application title", || {
        let nodes = tabs::nodes(world);
        let named = nodes.iter().any(|node| node.name == title);
        named
            .then_some(())
            .ok_or_else(|| format!("expected the title {title:?}"))
    });
}

#[then("the model browser shows the second part")]
fn browser_shows_second_part(world: &mut BddWorld) {
    let second = tabs::opened(world, 1);
    tabs::assert_browser_shows(world, &second);
}

#[then("its model browser and viewport are displayed")]
#[then("its viewport and model browser are displayed")]
#[then("its model browser and viewport are restored")]
#[then("its sheet and drawing browser are displayed")]
#[then("its sheet and browser remain displayed")]
#[then("the part viewport and model browser are displayed")]
fn browser_and_view_show_the_active_document(world: &mut BddWorld) {
    let id = world.shell.active_document_id.expect("an active document");
    let active = tabs::live_tab(world, id).expect("the active document is open");
    tabs::assert_browser_shows(world, &active);
    capture_and_verify_vulkan_frame(world, "active-document");
}
