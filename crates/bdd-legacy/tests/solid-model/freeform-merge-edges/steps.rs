// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Part Freeform Merge Edges scenarios (#3918).
use super::super::*;
use cucumber::{given, then, when};

const MERGE_EDGE_WINDOW: &str = "Merge Edge";

fn ensure_merge_edges_button_visible(world: &mut ApplicationWorld) {
    if world.frame.runs.iter().any(|r| r.text == "MergeEdges") {
        return;
    }
    if world.frame.runs.iter().any(|r| r.text == "Modify") {
        let panel = world.run("Modify").center();
        world.click(super::super::diagnostics::pointer_pixels(panel));
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
}

fn open_merge_edges_dialog(world: &mut ApplicationWorld) {
    ensure_merge_edges_button_visible(world);
    let center = world.run("MergeEdges").center();
    world.click(super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::diagnostics::window_geometry(MERGE_EDGE_WINDOW).is_some(),
        "expected Merge Edge dialog to open, saw {}",
        world.text()
    );
}

fn click_in_merge_edge(world: &mut ApplicationWorld, label: &str) {
    let center = world.run_in_window(MERGE_EDGE_WINDOW, label).center();
    let position = super::super::diagnostics::pointer_pixels(center);
    world.pump(vec![oblikovati_viewport::ViewportEvent::Input(
        oblikovati_viewport::ViewportInput::Motion {
            position,
            modifiers: Default::default(),
        },
    )]);
    world.click(position);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[when("the user chooses Merge Edges")]
fn when_chooses_merge_edges(world: &mut ApplicationWorld) {
    open_merge_edges_dialog(world);
}

#[given("the Merge Edge dialog is open with no edge sets selected")]
#[given("the Merge Edge dialog is open without an acceptable pair of edge sets")]
fn given_merge_edge_dialog_open_without_sets(world: &mut ApplicationWorld) {
    open_merge_edges_dialog(world);
    assert!(
        !world.run_is_enabled("OK"),
        "expected OK disabled when no edge sets are selected"
    );
}

#[then("the Merge Edge dialog shows Set 1 and Set 2 selectors")]
fn then_merge_edge_shows_set_1_and_set_2(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(MERGE_EDGE_WINDOW).is_some(),
        "expected Merge Edge dialog open"
    );
    let text = super::super::world::squeezed(&world.window_text(MERGE_EDGE_WINDOW));
    assert!(
        text.contains("Set1") && text.contains("Set2"),
        "expected Set 1 and Set 2 selectors in Merge Edge dialog, saw {text}"
    );
}

#[then("To Middle is the selected mode")]
#[then("the mode label changes to To Middle")]
fn then_mode_is_to_middle(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(MERGE_EDGE_WINDOW));
    assert!(
        text.contains("Mode:ToMiddle"),
        "expected Mode: To Middle in Merge Edge dialog, saw {text}"
    );
}

#[when("the user chooses To Edge and activates Set 2")]
fn when_chooses_to_edge_and_activates_set_2(world: &mut ApplicationWorld) {
    click_in_merge_edge(world, "ToEdge");
    click_in_merge_edge(world, "Set2");
}

#[then("the mode reads To Edge")]
fn then_mode_reads_to_edge(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(MERGE_EDGE_WINDOW));
    assert!(
        text.contains("Mode:ToEdge"),
        "expected Mode: To Edge in Merge Edge dialog, saw {text}"
    );
}

#[then("the status requests edges for Set 2")]
fn then_status_requests_edges_for_set_2(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.text());
    assert!(
        text.contains("SelectedgesforSet2"),
        "expected status bar to request edges for Set 2, saw {text}"
    );
}

#[when("the user chooses To Middle")]
fn when_chooses_to_middle(world: &mut ApplicationWorld) {
    click_in_merge_edge(world, "ToMiddle");
}
