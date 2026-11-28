// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for all 5 canonical Part Author Export Objects scenarios (#3918).
use super::super::*;
use cucumber::{given, then, when};

const EXPORT_OBJECTS_WINDOW: &str = "Export Objects";

fn open_export_objects_ribbon(world: &mut ApplicationWorld) {
    world.click_text("Manage");
    world.pump(Vec::new());
    world.pump(Vec::new());
    if !world
        .frame
        .runs
        .iter()
        .any(|run| run.text == "ExportObjects")
        && let Some(author) = world.frame.runs.iter().find(|run| run.text == "Author")
    {
        let center = author.center();
        world.click(super::super::diagnostics::pointer_pixels(center));
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
    let run = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| run.text == "ExportObjects")
        .unwrap_or_else(|| {
            panic!(
                "expected Export Objects ribbon button, saw {}",
                world.text()
            )
        })
        .center();
    world.click(super::super::diagnostics::pointer_pixels(run));
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::diagnostics::window_geometry(EXPORT_OBJECTS_WINDOW).is_some(),
        "expected Export Objects dialog to open, saw {}",
        world.text()
    );
}

fn click_export_control(world: &mut ApplicationWorld, label: &str) {
    let squeezed = super::super::world::squeezed(label);
    let center = world
        .run_in_window(EXPORT_OBJECTS_WINDOW, &squeezed)
        .center();
    world.click(super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn click_export_contains(world: &mut ApplicationWorld, needle: &str) {
    let squeezed = super::super::world::squeezed(needle);
    let (pos, size) = super::super::diagnostics::window_geometry(EXPORT_OBJECTS_WINDOW)
        .unwrap_or_else(|| panic!("expected {EXPORT_OBJECTS_WINDOW} window"));
    let run = world
        .frame
        .runs
        .iter()
        .find(|run| {
            let [x, y] = run.center();
            x >= pos[0]
                && x <= pos[0] + size[0]
                && y >= pos[1]
                && y <= pos[1] + size[1]
                && run.text.contains(&squeezed)
        })
        .unwrap_or_else(|| {
            panic!(
                "expected control containing {needle:?} in {EXPORT_OBJECTS_WINDOW}, saw {}",
                world.window_text(EXPORT_OBJECTS_WINDOW)
            )
        })
        .center();
    world.click(super::super::diagnostics::pointer_pixels(run));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn ensure_category_expanded(world: &mut ApplicationWorld, category: &str, child: &str) {
    let text = super::super::world::squeezed(&world.window_text(EXPORT_OBJECTS_WINDOW));
    let child_squeezed = super::super::world::squeezed(child);
    if !text.contains(&child_squeezed) {
        click_export_contains(world, category);
    }
}

fn item_exported(world: &mut ApplicationWorld, name: &str) -> bool {
    let state = world
        .state()
        .export_objects
        .expect("expected active Export Objects state");
    state
        .items
        .iter()
        .find(|item| item.name == name)
        .unwrap_or_else(|| panic!("expected {name} in Export Objects items: {:?}", state.items))
        .exported
}

#[given("Export Objects is open for the part")]
#[given("Export Objects is open")]
fn export_objects_is_open(world: &mut ApplicationWorld) {
    open_export_objects_ribbon(world);
}

#[when("Solid Bodies is expanded and Solid1 is selected")]
fn expand_solid_bodies_and_select_solid1(world: &mut ApplicationWorld) {
    ensure_category_expanded(world, "Solid Bodies", "Solid1");
    click_export_control(world, "Solid1");
}

#[then("Solid1 is listed and its model body is highlighted.")]
fn solid1_listed_and_highlighted(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(EXPORT_OBJECTS_WINDOW));
    assert!(
        text.contains("Solid1"),
        "expected Solid1 listed in Export Objects, saw {text}"
    );
    let state = world
        .state()
        .export_objects
        .expect("expected active Export Objects state");
    assert!(
        state.highlighted_body.is_some(),
        "expected Solid1 model body to be highlighted"
    );
    assert!(
        !world.state().selected_body_keys.is_empty(),
        "expected Solid1 body selection active in viewport"
    );
}

#[given("Solid1 is selected in Export Objects and has the green export overlay")]
fn solid1_selected_with_green_overlay(world: &mut ApplicationWorld) {
    open_export_objects_ribbon(world);
    ensure_category_expanded(world, "Solid Bodies", "Solid1");
    click_export_control(world, "Solid1");
    assert!(
        item_exported(world, "Solid1"),
        "expected Solid1 to start with green export overlay"
    );
}

#[when("UnExport is clicked")]
fn unexport_is_clicked(world: &mut ApplicationWorld) {
    click_export_control(world, "UnExport");
}

#[then("the green overlay disappears from its tree icon")]
fn green_overlay_disappears_from_tree_icon(world: &mut ApplicationWorld) {
    assert!(
        !item_exported(world, "Solid1"),
        "expected Solid1 green export overlay to disappear after UnExport"
    );
}

#[when("Export is clicked")]
fn export_is_clicked(world: &mut ApplicationWorld) {
    click_export_control(world, "Export");
}

#[then("that overlay returns.")]
fn that_overlay_returns(world: &mut ApplicationWorld) {
    assert!(
        item_exported(world, "Solid1"),
        "expected Solid1 green export overlay to return after Export"
    );
}

#[when("Sort is opened")]
fn sort_is_opened(world: &mut ApplicationWorld) {
    click_export_control(world, "Default");
}

#[then("Default, Alphabetical Ascending and Alphabetical Descending are offered")]
fn sort_options_offered(world: &mut ApplicationWorld) {
    let all_text = super::super::world::squeezed(&world.text());
    for option in ["Default", "AlphabeticalAscending", "AlphabeticalDescending"] {
        assert!(
            all_text.contains(option),
            "expected Sort option {option} offered, saw {all_text}"
        );
    }
}

#[when("Alphabetical Ascending is selected")]
fn alphabetical_ascending_selected(world: &mut ApplicationWorld) {
    let run = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| run.text == "AlphabeticalAscending")
        .unwrap_or_else(|| {
            panic!(
                "expected Alphabetical Ascending combo item, saw {}",
                world.text()
            )
        })
        .center();
    world.click(super::super::diagnostics::pointer_pixels(run));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("it is displayed in the Sort field.")]
fn displayed_in_sort_field(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(EXPORT_OBJECTS_WINDOW));
    assert!(
        text.contains("AlphabeticalAscending"),
        "expected Alphabetical Ascending in Sort field, saw {text}"
    );
}

#[given("the user creates iMate:1 on a planar side face")]
fn user_creates_imate1_on_side_face(world: &mut ApplicationWorld) {
    super::solid_imate::setup::create_imate_on_side_face(world);
}

#[given("the user opens Export Objects and ensures iMate:1 has no green export overlay")]
fn open_export_objects_and_ensure_imate1_unexported(world: &mut ApplicationWorld) {
    open_export_objects_ribbon(world);
    ensure_category_expanded(world, "iMates", "iMate:1");
    assert!(
        !item_exported(world, "iMate:1"),
        "expected iMate:1 to start without green export overlay"
    );
}

#[when("it is selected, Export is clicked, and the dialog is canceled")]
fn select_imate1_export_and_cancel(world: &mut ApplicationWorld) {
    click_export_control(world, "iMate:1");
    let state = world
        .state()
        .export_objects
        .expect("expected active Export Objects state");
    assert!(
        state.highlighted_imate.is_some(),
        "expected iMate:1 marker highlighted when selected"
    );
    click_export_control(world, "Export");
    assert!(
        item_exported(world, "iMate:1"),
        "expected green overlay on iMate:1 after Export"
    );
    click_export_control(world, "Cancel");
    assert!(
        super::super::diagnostics::window_geometry(EXPORT_OBJECTS_WINDOW).is_none(),
        "expected Export Objects dialog to close after Cancel"
    );
}

#[then("reopening Export Objects shows iMate:1 without the green overlay.")]
fn reopening_shows_imate1_without_overlay(world: &mut ApplicationWorld) {
    open_export_objects_ribbon(world);
    ensure_category_expanded(world, "iMates", "iMate:1");
    assert!(
        !item_exported(world, "iMate:1"),
        "expected iMate:1 without green overlay after Cancel"
    );
}

#[when("it is selected, Export is clicked, and OK is clicked")]
fn select_imate1_export_and_ok(world: &mut ApplicationWorld) {
    click_export_control(world, "iMate:1");
    click_export_control(world, "Export");
    assert!(
        item_exported(world, "iMate:1"),
        "expected green overlay on iMate:1 after Export"
    );
    click_export_control(world, "OK");
    assert!(
        super::super::diagnostics::window_geometry(EXPORT_OBJECTS_WINDOW).is_none(),
        "expected Export Objects dialog to close after OK"
    );
}

#[then("reopening Export Objects shows the green overlay on iMate:1")]
fn reopening_shows_green_overlay_on_imate1(world: &mut ApplicationWorld) {
    open_export_objects_ribbon(world);
    ensure_category_expanded(world, "iMates", "iMate:1");
    assert!(
        item_exported(world, "iMate:1"),
        "expected iMate:1 to retain green overlay after OK"
    );
}

#[when("iMate:1 is selected and UnExport is clicked")]
fn imate1_selected_and_unexport_clicked(world: &mut ApplicationWorld) {
    click_export_control(world, "iMate:1");
    click_export_control(world, "UnExport");
}

#[then("the green overlay disappears.")]
fn green_overlay_disappears_for_imate1(world: &mut ApplicationWorld) {
    assert!(
        !item_exported(world, "iMate:1"),
        "expected green overlay to disappear from iMate:1 after UnExport"
    );
}
