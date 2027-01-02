// SPDX-License-Identifier: GPL-2.0-only
//! Steps that move between a sketch edit, a drawing, and Home (#4308).

use super::{ops, tab_driver as tabs};
use crate::{steps::shell::live_shell::capture_and_verify_vulkan_frame, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::wire::{CreateSketchArgs, SketchArgs};

const RESOURCES: &str = "Drawing Resources";
/// The first row of the branch; it is in the tree only while the branch is open.
const FIRST_RESOURCE: &str = "Sheet Formats";

/// Start a sketch in the active part; for a "given" that is not the subject of the test.
pub(super) fn start_xy_sketch(world: &mut BddWorld) {
    let request = CreateSketchArgs {
        plane: "xy".into(),
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let made = client.sketch().create(&request).expect("sketch.create");
    edit_sketch(world, made.sketch_index);
}

pub(crate) fn edit_sketch(world: &mut BddWorld, sketch_index: i64) {
    let client = world.client().expect("wire client");
    let done = client.sketch().edit(&SketchArgs { sketch_index });
    done.expect("sketch.edit");
    let count = own_curves(world, sketch_index);
    let before = [(EDITED, sketch_index as usize), (OWN_CURVES, count)];
    let before = before.map(|(name, value)| (name.to_owned(), value));
    world.sketch.counters.extend(before);
}

const EDITED: &str = "index of the edited sketch";
const OWN_CURVES: &str = "own curves before the edit";

/// The curves and points of the user; each new sketch also has the projected origin of the part.
fn own_curves(world: &BddWorld, sketch_index: i64) -> usize {
    let client = world.client().expect("wire client");
    let listed = client.sketch().entities(&SketchArgs { sketch_index });
    let entities = listed.expect("sketch.entities").entities;
    let entities = entities.unwrap_or_default();
    entities.iter().filter(|it| !it.reference).count()
}

/// The edited sketch has the curves that it had before; without an edit, the first one is empty.
pub(crate) fn assert_sketch_unchanged(world: &BddWorld) {
    let kept = |name| world.sketch.counters.get(name).copied().unwrap_or_default();
    let now = own_curves(world, kept(EDITED) as i64);
    assert_eq!(now, kept(OWN_CURVES), "own curves of the sketch");
}

fn assert_ribbon_tab(world: &BddWorld, name: &str) {
    tabs::eventually("active ribbon tab", || {
        let tab = tabs::control(world, "tab", name)?;
        let front = tab.checked.then_some(());
        front.ok_or_else(|| format!("expected the ribbon tab {name:?} in front"))
    });
}

/// The ribbon offers the sketch commands and the way out of the sketch.
pub(crate) fn assert_sketch_environment(world: &BddWorld) {
    assert_ribbon_tab(world, "Sketch");
    let _ = tabs::await_control(world, "button", "Finish Sketch");
}

pub(super) fn assert_modeling_environment(world: &BddWorld) {
    tabs::await_absent(world, "button", "Finish Sketch");
    assert_ribbon_tab(world, "3D Model");
}

fn assert_sketch_listed(world: &BddWorld) {
    let _ = tabs::await_control(world, "tree item", "Sketch1");
}

#[given("`fixtures/cad/blank-drawing.odd` and `fixtures/cad/planar-sketch-empty-xy.opd` are open")]
fn drawing_and_sketch_part_are_open(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/blank-drawing.odd");
    ops::open_fixture(world, "fixtures/cad/planar-sketch-empty-xy.opd");
}

#[given("`fixtures/cad/planar-sketch-empty-xy.opd` is open with Sketch1 being edited")]
fn empty_sketch_is_edited(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/planar-sketch-empty-xy.opd");
    edit_sketch(world, 0);
    assert_sketch_environment(world);
}

#[given("`fixtures/cad/revolve/revolve-profile.opd` is open with Sketch1 being edited")]
fn profile_sketch_is_edited(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/revolve/revolve-profile.opd");
    edit_sketch(world, 0);
    assert_sketch_environment(world);
}

#[given("the user edits Sketch1 in the second part and activates the first part")]
fn edit_second_and_show_first(world: &mut BddWorld) {
    let (first, second) = (tabs::opened(world, 0), tabs::opened(world, 1));
    tabs::make_active(world, &second);
    edit_sketch(world, 0);
    assert_sketch_environment(world);
    tabs::make_active(world, &first);
}

#[given(
    "the user edits Sketch1 in the part, activates the drawing and collapses its drawing resources branch"
)]
fn edit_part_and_collapse_resources(world: &mut BddWorld) {
    let part = tabs::opened_kind(world, "part");
    tabs::make_active(world, &part);
    edit_sketch(world, 0);
    assert_sketch_environment(world);
    let drawing = tabs::opened_kind(world, "drawing");
    tabs::make_active(world, &drawing);
    if tabs::control(world, "tree item", FIRST_RESOURCE).is_ok() {
        toggle_resources(world);
    }
    tabs::await_absent(world, "tree item", FIRST_RESOURCE);
}

/// The arrow of a branch is at the left end of its row.
fn toggle_resources(world: &mut BddWorld) {
    const ARROW: i16 = 10;
    let row = tabs::await_control(world, "tree item", RESOURCES);
    let [left, top, _, height] = row.bounds.expect("row bounds");
    world
        .click_at([left + ARROW, top + height / 2])
        .expect("click the arrow of the branch");
}

#[then("the drawing resources branch is collapsed")]
fn resources_are_collapsed(world: &mut BddWorld) {
    let _ = tabs::await_control(world, "tree item", RESOURCES);
    tabs::await_absent(world, "tree item", FIRST_RESOURCE);
}

#[when("the user selects the part document tab")]
#[when("I select the part document tab")]
#[when("the user selects the part document tab again")]
#[when("I select the part document tab again")]
#[when("the user selects the part's document tab")]
#[when("I select the part's document tab")]
fn select_part_tab(world: &mut BddWorld) {
    let part = tabs::opened_kind(world, "part");
    tabs::click_tab(world, &part);
}

#[when("the user selects the drawing document tab")]
#[when("I select the drawing document tab")]
fn select_drawing_tab(world: &mut BddWorld) {
    let drawing = tabs::opened_kind(world, "drawing");
    tabs::click_tab(world, &drawing);
}

#[then("the part sketch viewport and model browser are displayed")]
#[then("the part's sketch viewport and model browser are displayed")]
fn part_sketch_is_shown(world: &mut BddWorld) {
    let part = tabs::opened_kind(world, "part");
    tabs::assert_active(world, &part);
    tabs::assert_browser_shows(world, &part);
    assert_sketch_listed(world);
    capture_and_verify_vulkan_frame(world, "part-sketch");
}

#[then("its sketch viewport and model browser are displayed")]
fn active_sketch_is_shown(world: &mut BddWorld) {
    let id = world.shell.active_document_id.expect("an active document");
    let part = tabs::live_tab(world, id).expect("the active document is open");
    tabs::assert_browser_shows(world, &part);
    assert_sketch_listed(world);
    capture_and_verify_vulkan_frame(world, "active-sketch");
}

#[then("the sketch ribbon is active")]
fn sketch_ribbon_is_in_front(world: &mut BddWorld) {
    assert_sketch_environment(world);
}

/// Another ribbon tab can be in front; the way out of the sketch shows that the edit goes on.
#[then("the sketch editing environment remains active")]
#[then("its sketch editing environment remains active")]
fn sketch_edit_goes_on(world: &mut BddWorld) {
    tabs::click(world, "tab", "Sketch");
    assert_sketch_environment(world);
}

#[then("the part modeling environment is active")]
fn modeling_environment_is_active(world: &mut BddWorld) {
    assert_modeling_environment(world);
}

#[then("its sketch remains listed in the model browser")]
#[then("its sketch is listed in the model browser")]
fn sketch_is_listed(world: &mut BddWorld) {
    assert_sketch_listed(world);
}

#[then("the drawing sheet and drawing browser are displayed")]
fn drawing_is_shown(world: &mut BddWorld) {
    let drawing = tabs::opened_kind(world, "drawing");
    tabs::assert_active(world, &drawing);
    let _ = tabs::await_control(world, "tree item", RESOURCES);
    capture_and_verify_vulkan_frame(world, "drawing-sheet");
}

#[then("the drawing ribbon is active")]
fn drawing_ribbon_is_active(world: &mut BddWorld) {
    assert_ribbon_tab(world, "Place Views");
}

#[then("the part remains available as an open tab")]
#[then("the part remains available in the document tab strip")]
fn part_tab_is_there(world: &mut BddWorld) {
    let part = tabs::opened_kind(world, "part");
    tabs::assert_open(world, &part);
}

#[when("the user selects the second part from the menu")]
#[when("I select the second part from the menu")]
fn choose_second_from_menu(world: &mut BddWorld) {
    let second = tabs::opened(world, 1);
    tabs::click(world, "list item", &second.name);
}
