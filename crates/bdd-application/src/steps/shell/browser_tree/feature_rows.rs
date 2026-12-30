// SPDX-License-Identifier: GPL-2.0-only
//! The rows of a feature, a body, a sketch, and the document: their menus and what they highlight.

use super::{tree, view_colors};
use crate::{
    steps::{
        expect,
        shell::{
            click_free_space,
            live_controls::{
                await_absent, await_control, await_menu_row, click_menu_row, eventually,
            },
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const TOOLBAR: &str = "Selection toolbar";
const BODY: &str = "Solid";
/// How many turns of the wheel make the model small.
const FAR: usize = 8;
/// A direction of the view that is the same, after a camera change that keeps it.
const SAME_DIRECTION: f64 = 1e-6;

#[given("the model browser shows the extrusion and its nested sketch")]
#[given("the extrusion branch is expanded and shows its direct sketch child")]
fn nested_rows(world: &mut BddWorld) {
    tree::expect_rows(world, &["Extrusion", "Sketch"], true);
}

#[given("the extrusion row is visible in the model browser")]
fn feature_is_listed(world: &mut BddWorld) {
    tree::expect_rows(world, &["Extrusion"], true);
}

#[when("I select the extrusion row in the model browser")]
#[when("the user selects the extrusion row in the model browser")]
fn choose_feature(world: &mut BddWorld) {
    tree::choose(world, "Extrusion");
}

#[then("the extrusion row is highlighted")]
#[then("the extrusion row remains selected")]
fn feature_is_chosen(world: &mut BddWorld) {
    tree::expect_chosen(world, "Extrusion", true);
}

#[then("the visible block edges are highlighted in blue")]
#[then("the visible edges of the block are highlighted in blue")]
#[then("the visible block edges remain highlighted")]
#[then("the block faces are highlighted in blue")]
fn edges_are_colored(world: &mut BddWorld) {
    view_colors::expect_edges(world, true);
}

#[then("a contextual toolbar appears over the model")]
fn toolbar_is_shown(world: &mut BddWorld) {
    let _ = await_control(world, "tool bar", TOOLBAR);
}

#[then("the blue edge highlighting and contextual toolbar disappear")]
fn nothing_is_chosen(world: &mut BddWorld) {
    await_absent(world, "tool bar", TOOLBAR);
    view_colors::expect_edges(world, false);
}

#[then("the block remains visible")]
fn block_stays(world: &mut BddWorld) {
    expect::solid_count(world, 1);
    expect::solid_visible(world);
}

#[when("I click the extrusion branch expansion control")]
#[when("I click the extrusion branch expansion control again")]
fn fold_feature(world: &mut BddWorld) {
    tree::click_arrow(world, "Extrusion");
}

#[when("I right-click the extrusion row")]
#[when("I right-click the extrusion row in the model browser")]
#[when("the user right-clicks the extrusion row in the model browser")]
fn menu_of_feature(world: &mut BddWorld) {
    tree::open_menu(world, "Extrusion");
}

#[when("chooses Collapse All Children")]
fn collapse_children(world: &mut BddWorld) {
    click_menu_row(world, "Collapse All Children");
}

fn expect_menu(world: &BddWorld, rows: &[&str]) {
    for row in rows {
        let _ = await_menu_row(world, row);
    }
}

#[then("the context menu offers Edit Sketch and Edit Feature")]
fn menu_edits(world: &mut BddWorld) {
    expect_menu(world, &["Edit Sketch", "Edit Feature"]);
}

#[then("the context menu offers Show Dimensions, Measure and Properties")]
fn menu_shows(world: &mut BddWorld) {
    expect_menu(world, &["Show Dimensions", "Measure", "Properties"]);
}

#[then("the context menu offers Expand All Children and Collapse All Children")]
fn menu_folds(world: &mut BddWorld) {
    expect_menu(world, &["Expand All Children", "Collapse All Children"]);
}

#[when("I dismiss the menu and click empty viewport space")]
#[when("I dismiss the menu and clear the selection")]
#[when("the user dismisses the menu and clears the selection")]
fn close_menu_and_clear(world: &mut BddWorld) {
    tree::close_menus(world);
    click_free_space(world);
}

#[when("I click empty viewport space")]
fn click_empty(world: &mut BddWorld) {
    click_free_space(world);
}

#[given("the block appears small in the viewport")]
fn block_is_small(world: &mut BddWorld) {
    let near = view_height(world);
    let [x, y] = crate::steps::part::part_viewport_center(world);
    for _ in 0..FAR {
        world.scroll_at(x, y, -1).expect("turn the wheel");
    }
    eventually("a farther view", || {
        let height = view_height(world);
        let message = || format!("expected more than {near}, got {height}");
        (height > near * 1.5).then_some(()).ok_or_else(message)
    });
    world.shell.far_view = Some((view_height(world), view_direction(world)));
}

fn camera(world: &BddWorld) -> oblikovati_api::wire::CameraView {
    let client = world.client().expect("wire client");
    client.view().camera().expect("view.getCamera")
}

/// From the target to the eye.
fn toward_eye(world: &BddWorld) -> [f64; 3] {
    let camera = camera(world);
    let (eye, target) = (camera.eye, camera.target);
    [eye.x - target.x, eye.y - target.y, eye.z - target.z]
}

fn length(vector: [f64; 3]) -> f64 {
    vector.iter().map(|part| part * part).sum::<f64>().sqrt()
}

/// The height of the model space that the view shows at the target.
fn view_height(world: &BddWorld) -> f64 {
    2. * length(toward_eye(world)) * (camera(world).fov / 2.).tan()
}

fn view_direction(world: &BddWorld) -> [f64; 3] {
    let toward = toward_eye(world);
    toward.map(|part| part / length(toward))
}

#[when("I choose Find in Window")]
#[when("the user chooses Find in Window")]
fn find_in_window(world: &mut BddWorld) {
    click_menu_row(world, "Find in Window");
}

#[then("the block appears larger and fits within the viewport")]
fn block_is_larger(world: &mut BddWorld) {
    let (far, _) = world.shell.far_view.expect("a view that is far away");
    eventually("a nearer view", || {
        let height = view_height(world);
        let message = || format!("expected less than {far}, got {height}");
        (height < far / 1.5).then_some(()).ok_or_else(message)
    });
}

#[then("the apparent orientation is unchanged")]
fn direction_stays(world: &mut BddWorld) {
    let (_, before) = world.shell.far_view.expect("a view that is far away");
    let now = view_direction(world);
    let along: f64 = before.iter().zip(now).map(|(a, b)| a * b).sum();
    assert!(
        1. - along < SAME_DIRECTION,
        "view direction: expected {before:?}, got {now:?}"
    );
}

#[given("the solid body row is visible in the model browser")]
fn body_starts_listed(world: &mut BddWorld) {
    tree::set_open(world, ["Solid Bodies", BODY], true);
    body_is_listed(world);
}

#[then("the body and its feature remain represented in the browser")]
fn body_is_listed(world: &mut BddWorld) {
    tree::expect_rows(world, &[BODY, "Extrusion"], true);
}

#[when("I right-click the solid body row")]
#[when("the user right-clicks the solid body row")]
#[when("I right-click the hidden body row")]
#[when("the user right-clicks the hidden body row")]
fn menu_of_body(world: &mut BddWorld) {
    tree::open_menu(world, BODY);
}

#[when("I choose Visibility")]
#[when("I choose Visibility again")]
fn choose_visibility(world: &mut BddWorld) {
    click_menu_row(world, "Visibility");
}

fn expect_no_solid(world: &BddWorld) {
    eventually("hidden body", || {
        let client = world.client()?;
        let listed = client
            .body()
            .list(&oblikovati_api::json::EmptyObject::default());
        let bodies = listed.map_err(|cause| cause.to_string())?.bodies;
        let bodies = bodies.unwrap_or_default();
        let hidden = !bodies.is_empty() && bodies.iter().all(|it| !it.visible);
        let message = || format!("expected a body that is not visible, got {bodies:?}");
        hidden.then_some(()).ok_or_else(message)
    });
}

#[then("the block disappears from the viewport")]
fn block_is_hidden(world: &mut BddWorld) {
    expect_no_solid(world);
}

/// The outline of a selected item is drawn also when its body is not.
#[then("the hidden body is indicated by a blue wireframe while selected")]
fn hidden_body_has_edges(world: &mut BddWorld) {
    expect_no_solid(world);
    view_colors::expect_edges(world, true);
}

#[then("the shaded block is hidden and its body remains listed in the browser")]
fn only_row_stays(world: &mut BddWorld) {
    expect_no_solid(world);
    tree::expect_rows(world, &[BODY], true);
}

#[when("I right-click Solid Bodies and choose Expand All Children")]
fn expand_bodies(world: &mut BddWorld) {
    tree::choose_in_menu(world, "Solid Bodies", "Expand All Children");
}

#[given("the Solid Bodies folder is visible in the model browser")]
fn folder_is_listed(world: &mut BddWorld) {
    tree::set_open(world, ["Solid Bodies", BODY], true);
    tree::expect_rows(world, &["Solid Bodies"], true);
}

#[when("I right-click the Solid Bodies folder")]
#[when("I right-click the Solid Bodies folder again")]
fn menu_of_folder(world: &mut BddWorld) {
    tree::open_menu(world, "Solid Bodies");
}

#[given("the document root row is visible in the model browser")]
fn root_is_listed(world: &mut BddWorld) {
    let _ = tree::root(world);
}

#[when("I right-click the document root row")]
#[when("the user right-clicks the document root row")]
fn menu_of_root(world: &mut BddWorld) {
    let root = tree::root(world);
    tree::open_menu(world, &root.name);
}

#[then("the root row is highlighted and the visible block edges are blue")]
fn root_is_chosen(world: &mut BddWorld) {
    let root = tree::root(world);
    tree::expect_chosen(world, &root.name, true);
    view_colors::expect_edges(world, true);
}

#[then("the context menu offers Open File Location and Copy File Path")]
#[then("the context menu offers file-location and file-path actions")]
fn menu_has_file(world: &mut BddWorld) {
    expect_menu(world, &["Open File Location", "Copy File Path"]);
}

#[then("the context menu offers Create Drawing View and Open Drawing")]
#[then("the context menu offers drawing actions")]
fn menu_has_drawing(world: &mut BddWorld) {
    expect_menu(world, &["Create Drawing View", "Open Drawing"]);
}

#[then("the context menu offers Expand All Children, Collapse All Children and Find in Window")]
fn menu_of_root_has_folds(world: &mut BddWorld) {
    menu_folds(world);
    expect_menu(world, &["Find in Window"]);
}

#[then("the context menu closes and the block edges remain highlighted")]
fn only_menu_closes(world: &mut BddWorld) {
    expect::menu_open(world, false);
    view_colors::expect_edges(world, true);
}

#[then("the blue edge highlighting disappears and the block remains visible")]
#[then("the selection highlight disappears and the block remains visible")]
fn only_block_stays(world: &mut BddWorld) {
    view_colors::expect_edges(world, false);
    expect::solid_visible(world);
}

#[when("I right-click the nested sketch row")]
#[when("the user right-clicks the nested sketch row")]
fn menu_of_sketch(world: &mut BddWorld) {
    tree::open_menu(world, "Sketch");
}

#[then("its rectangular geometry and dimensions appear highlighted in the viewport")]
fn sketch_is_colored(world: &mut BddWorld) {
    view_colors::expect_edges(world, true);
}

#[then("the sketch row is highlighted")]
fn sketch_is_chosen(world: &mut BddWorld) {
    tree::expect_chosen(world, "Sketch", true);
}

#[then("the highlighted sketch geometry and dimensions disappear from the viewport")]
fn sketch_is_free(world: &mut BddWorld) {
    tree::expect_chosen(world, "Sketch", false);
    view_colors::expect_edges(world, false);
}

#[then("the sketch context menu offers Edit Sketch, Redefine, Share Sketch and Properties")]
fn sketch_menu_edits(world: &mut BddWorld) {
    expect_menu(
        world,
        &["Edit Sketch", "Redefine", "Share Sketch", "Properties"],
    );
}

#[then("the menu offers Visibility and Export Sketch As")]
fn sketch_menu_shows(world: &mut BddWorld) {
    expect_menu(world, &["Visibility", "Export Sketch As"]);
}
