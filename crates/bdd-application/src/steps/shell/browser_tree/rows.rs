// SPDX-License-Identifier: GPL-2.0-only
//! Fold the branches of the tree and choose its rows.

use super::{tree, view_colors};
use crate::{
    input_actions::{KEYSYM_DOWN, KEYSYM_SHIFT_L},
    steps::{expect, shell::click_free_space},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the Origin branch is expanded")]
#[given("the Origin branch is expanded in the model browser")]
#[given("the Origin folder is expanded with its planes, axes and center point visible as rows")]
#[then("the branch shows three origin planes, three origin axes and a center point")]
#[then("the origin planes, axes and center point are visible again")]
#[then("the reference rows are visible again")]
#[then("the Origin folder remains expanded with its direct reference rows visible")]
#[then("Origin displays its plane, axis and center-point child rows")]
#[then("the direct plane, axis and center-point rows remain visible under Origin")]
#[then("the Origin children are visible")]
fn origin_is_open(world: &mut BddWorld) {
    tree::expect_rows(world, &["Origin"], true);
    tree::expect_rows(world, &tree::origin_rows(), true);
}

#[when("the user clicks the Origin branch expansion control")]
#[when("the user clicks the Origin branch expansion control again")]
#[when("the user clicks the Origin expansion control")]
#[when("the user clicks the Origin expansion control again")]
fn fold_origin(world: &mut BddWorld) {
    tree::click_arrow(world, "Origin");
}

#[then("the origin children are hidden")]
#[then("the reference rows are hidden and the Origin folder remains visible")]
#[then("the Origin branch returns to the model browser collapsed")]
#[then("the Origin branch returns to the browser in a collapsed state")]
fn origin_is_folded(world: &mut BddWorld) {
    tree::expect_rows(world, &["Origin"], true);
    tree::expect_rows(world, &tree::origin_rows(), false);
}

#[given("the Origin branch is collapsed in the model browser")]
fn origin_starts_folded(world: &mut BddWorld) {
    tree::click_arrow(world, "Origin");
    origin_is_folded(world);
}

#[when("the user clicks the extrusion branch expansion control")]
#[when("the user clicks the extrusion branch expansion control again")]
fn fold_extrusion(world: &mut BddWorld) {
    tree::click_arrow(world, "Extrusion");
}

#[then("the sketch row is hidden and the extrusion row remains visible")]
fn sketch_is_hidden(world: &mut BddWorld) {
    tree::expect_rows(world, &["Extrusion"], true);
    tree::expect_rows(world, &["Sketch"], false);
}

#[then("the sketch row appears beneath the extrusion")]
#[then("the direct sketch row remains visible under the extrusion")]
fn sketch_is_below(world: &mut BddWorld) {
    let top = |name| tree::row(world, name).bounds.expect("a row on the screen")[1];
    let [feature, sketch] = [top("Extrusion"), top("Sketch")];
    assert!(
        sketch > feature,
        "expected the sketch below {feature}, got {sketch}"
    );
}

#[then("the top-level branches remain visible with their children hidden")]
fn all_is_folded(world: &mut BddWorld) {
    tree::expect_rows(world, &["Origin", "Solid Bodies", "Features"], true);
    tree::expect_rows(world, &["YZ Plane", "Sketch", "Extrusion"], false);
}

#[then("the origin planes and the nested extrusion sketch are visible")]
fn all_is_open(world: &mut BddWorld) {
    tree::expect_rows(world, &["YZ Plane", "XZ Plane", "XY Plane", "Sketch"], true);
}

#[when("the user selects the YZ Plane row")]
#[when("the user selects the YZ Plane row in the model browser")]
fn choose_yz(world: &mut BddWorld) {
    tree::choose(world, "YZ Plane");
}

#[given("the YZ Plane row is selected and its plane is highlighted")]
fn yz_starts_chosen(world: &mut BddWorld) {
    tree::choose(world, "YZ Plane");
    tree::expect_chosen(world, "YZ Plane", true);
    view_colors::expect_blue(world, true);
}

#[then("the row is highlighted")]
#[then("the plane row is highlighted")]
fn yz_is_chosen(world: &mut BddWorld) {
    tree::expect_chosen(world, "YZ Plane", true);
}

#[then("the plane appears as a translucent blue rectangle in the viewport")]
#[then("the YZ plane is highlighted in the viewport")]
#[then("the corresponding plane is highlighted as a blue translucent surface in the viewport")]
#[then("the corresponding axis is highlighted in the viewport")]
#[then("its corresponding axis is highlighted in the viewport")]
fn item_is_blue(world: &mut BddWorld) {
    view_colors::expect_blue(world, true);
}

#[then("the plane row and translucent plane remain highlighted")]
fn plane_stays_chosen(world: &mut BddWorld) {
    tree::expect_chosen(world, "YZ Plane", true);
    view_colors::expect_blue(world, true);
}

#[then("the axis row is highlighted")]
fn axis_is_chosen(world: &mut BddWorld) {
    tree::expect_chosen(world, "Y Axis", true);
}

#[then("the axis row and axis remain highlighted")]
fn axis_stays_chosen(world: &mut BddWorld) {
    tree::expect_chosen(world, "Y Axis", true);
    view_colors::expect_blue(world, true);
}

#[then("the axis row no longer has the filled selection highlight")]
fn axis_is_free(world: &mut BddWorld) {
    tree::expect_chosen(world, "Y Axis", false);
}

#[then("the Center Point row is highlighted")]
#[then("the Center Point row remains highlighted")]
fn point_is_chosen(world: &mut BddWorld) {
    tree::expect_chosen(world, tree::POINT, true);
}

#[then("the Center Point row no longer has the filled selection highlight")]
fn point_is_free(world: &mut BddWorld) {
    tree::expect_chosen(world, tree::POINT, false);
}

#[then("the plane selection is cleared")]
fn plane_is_free(world: &mut BddWorld) {
    tree::expect_chosen(world, "YZ Plane", false);
}

#[then("the temporary plane highlight disappears")]
#[then("the highlighted plane is no longer displayed")]
#[then("the axis is no longer highlighted in the viewport")]
#[then("the axis highlight disappears from the viewport")]
fn nothing_is_blue(world: &mut BddWorld) {
    view_colors::expect_blue(world, false);
}

#[then("the plane highlight disappears and the block remains visible")]
fn only_block_stays(world: &mut BddWorld) {
    view_colors::expect_blue(world, false);
    expect::solid_visible(world);
}

#[when("I press Shift and Down Arrow together")]
#[when("I press Shift and Down Arrow together again")]
#[when("the user presses Shift and Down Arrow together")]
#[when("the user presses Shift and Down Arrow together again")]
fn next_with_shift(world: &mut BddWorld) {
    let pressed = world.key_combo(&[KEYSYM_SHIFT_L], KEYSYM_DOWN);
    pressed.expect("press Shift and Down");
}

#[then("the XZ Plane row is selected and its plane is highlighted")]
fn xz_is_chosen(world: &mut BddWorld) {
    tree::expect_chosen(world, "XZ Plane", true);
    view_colors::expect_blue(world, true);
}

#[then("the YZ plane is no longer highlighted")]
fn yz_is_free(world: &mut BddWorld) {
    tree::expect_chosen(world, "YZ Plane", false);
}

#[then("the XY Plane row is selected and its plane is highlighted")]
fn xy_is_chosen(world: &mut BddWorld) {
    tree::expect_chosen(world, "XY Plane", true);
    view_colors::expect_blue(world, true);
}

#[then("the XZ plane is no longer highlighted")]
fn xz_is_free(world: &mut BddWorld) {
    tree::expect_chosen(world, "XZ Plane", false);
}

#[when("the user clicks an empty area of the viewport outside the menu")]
#[when("the user clicks the empty viewport area again")]
fn click_view(world: &mut BddWorld) {
    click_free_space(world);
}
