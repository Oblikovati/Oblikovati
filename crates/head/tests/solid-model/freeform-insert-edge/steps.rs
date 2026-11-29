// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Freeform Insert Edge scenarios (#3918).
mod setup;

use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAuthoringContext, GuiFreeformInsertEdgeMode, GuiFreeformInsertEdgeSide};
use setup::{
    GREEN_PREVIEW, INSERT_EDGE_WINDOW, SUBDIV_LINE, assert_insert_edge_preview_ready,
    baseline_grid_tris, count_color_triangles, create_default_box_and_enter_freeform,
    first_green_preview_position, last_preview_centroid, open_insert_edge_command,
    replace_location_value, select_other_side_and_exact_mode, select_vertical_freeform_edge,
    set_last_preview_centroid,
};

#[given("the user creates a default freeform Box and enters Freeform editing")]
fn given_default_box_and_enter_freeform(world: &mut ApplicationWorld) {
    create_default_box_and_enter_freeform(world);
}

#[when("the user chooses Insert Edge")]
fn when_user_chooses_insert_edge(world: &mut ApplicationWorld) {
    open_insert_edge_command(world);
}

#[then("the dialog requests edges")]
fn then_dialog_requests_edges(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(INSERT_EDGE_WINDOW));
    assert!(
        text.contains("Edges") && text.contains("Selectedges"),
        "expected Insert Edge dialog to request edges, saw {text}"
    );
}

#[then("Location is 0.5 and Simple mode is selected")]
fn then_location_05_and_simple_selected(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(INSERT_EDGE_WINDOW));
    assert!(
        text.contains("Location") && text.contains("0.5"),
        "expected Location 0.5 in Insert Edge dialog, saw {text}"
    );
    assert!(
        text.contains("Side:Single"),
        "expected first Side option (Single) selected initially, saw {text}"
    );
    assert!(
        text.contains("Mode:Simple"),
        "expected Simple mode selected initially, saw {text}"
    );
}

#[given("Insert Edge is open without a selection")]
#[given("Insert Edge is open without an edge selected")]
fn given_insert_edge_open_without_selection(world: &mut ApplicationWorld) {
    open_insert_edge_command(world);
    assert!(
        !world.run_is_enabled("OK"),
        "expected OK disabled before selecting an edge"
    );
}

#[when("the user selects a vertical freeform edge")]
fn when_user_selects_vertical_edge(world: &mut ApplicationWorld) {
    select_vertical_freeform_edge(world);
}

#[then("OK becomes enabled and green preview lines appear")]
fn then_ok_enabled_and_green_preview(world: &mut ApplicationWorld) {
    let centroid = assert_insert_edge_preview_ready(world);
    set_last_preview_centroid(centroid);
    assert!(
        world.run_is_enabled("OK"),
        "expected OK enabled after selecting a vertical edge"
    );
    let green_tris = count_color_triangles(world, GREEN_PREVIEW);
    assert!(
        green_tris >= 8,
        "expected green preview line triangles in viewport, saw {green_tris}"
    );
}

#[when("the user selects the other Side option and Exact mode")]
fn when_selects_other_side_and_exact(world: &mut ApplicationWorld) {
    select_other_side_and_exact_mode(world);
    let centroid = assert_insert_edge_preview_ready(world);
    set_last_preview_centroid(centroid);
}

#[then("those options are selected")]
fn then_those_options_selected(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(INSERT_EDGE_WINDOW));
    assert!(
        text.contains("Side:Both"),
        "expected Both side option selected, saw {text}"
    );
    assert!(
        text.contains("Mode:Exact"),
        "expected Exact mode selected, saw {text}"
    );
    let preview = world
        .state()
        .freeform_insert_edge_preview
        .expect("expected preview state");
    assert_eq!(preview.request.side, GuiFreeformInsertEdgeSide::Both);
    assert_eq!(preview.request.mode, GuiFreeformInsertEdgeMode::Exact);
}

#[when("the user changes Location to 0.3")]
fn when_changes_location_to_03(world: &mut ApplicationWorld) {
    let _ = assert_insert_edge_preview_ready(world);
    let before = first_green_preview_position(world);
    set_last_preview_centroid(before);
    replace_location_value(world, "0.3");
}

#[then("the displayed preview position changes")]
fn then_preview_position_changes(world: &mut ApplicationWorld) {
    let _ = assert_insert_edge_preview_ready(world);
    let after = first_green_preview_position(world);
    let before = last_preview_centroid().expect("expected prior preview position");
    let shift = ((after[0] - before[0]).powi(2)
        + (after[1] - before[1]).powi(2)
        + (after[2] - before[2]).powi(2))
    .sqrt();
    assert!(
        shift > 0.05,
        "expected displayed green preview position to shift when Location changed to 0.3: before={before:?}, after={after:?}, shift={shift}"
    );
    let preview = world
        .state()
        .freeform_insert_edge_preview
        .expect("expected preview after changing Location");
    assert!(
        (preview.request.location - 0.3).abs() < 1.0e-6,
        "expected Location 0.3, got {}",
        preview.request.location
    );
    let green_tris = count_color_triangles(world, GREEN_PREVIEW);
    assert!(
        green_tris >= 8,
        "expected green preview line triangles after changing Location, saw {green_tris}"
    );
}

#[given(
    "a vertical freeform edge is selected with the other Side option, Exact mode, and Location 0.3"
)]
fn given_vertical_edge_selected_with_options(world: &mut ApplicationWorld) {
    open_insert_edge_command(world);
    select_vertical_freeform_edge(world);
    select_other_side_and_exact_mode(world);
    replace_location_value(world, "0.3");
    let _ = assert_insert_edge_preview_ready(world);
}

#[then("additional grid lines are visible on the form")]
fn then_additional_grid_lines_visible(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(INSERT_EDGE_WINDOW).is_none(),
        "expected Insert Edge dialog closed after OK"
    );
    let after_grid = count_color_triangles(world, SUBDIV_LINE);
    let before_grid = baseline_grid_tris();
    assert!(
        after_grid > before_grid,
        "expected additional grid line triangles after Insert Edge commit: before={before_grid}, after={after_grid}"
    );
    assert_eq!(
        count_color_triangles(world, GREEN_PREVIEW),
        0,
        "expected green preview lines cleared after Insert Edge commit"
    );
}

#[then("the dialog closes and the form remains in Freeform")]
fn then_dialog_closes_form_remains_in_freeform(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(INSERT_EDGE_WINDOW).is_none(),
        "expected Insert Edge dialog closed after Cancel"
    );
    assert_eq!(
        world.state().authoring,
        GuiAuthoringContext::Freeform,
        "expected Freeform environment to remain active after Cancel"
    );
    assert!(
        world.state().active_freeform_feature.is_some(),
        "expected active freeform feature to remain open after Cancel"
    );
}
