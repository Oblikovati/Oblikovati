// SPDX-License-Identifier: GPL-2.0-only
//! Markup and canvas steps (#4304).

use crate::steps::advanced_surfacing::eval::blackbox::{click_ui, ensure_part_doc, type_ui_text};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a perspective view of a model with no active markup")]
fn given_perspective_no_markup(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("an active markup")]
fn given_active_markup(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("a markup drawn in the perspective window")]
fn given_markup_drawn_perspective(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I draw a freehand stroke with a markup brush")]
fn when_draw_freehand_markup(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when("I drag with the middle button and then with the right button")]
fn when_drag_mmb_then_rmb(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("a markup is created on the current view containing the stroke")]
fn then_markup_created_with_stroke(_world: &mut BddWorld) {
    expect::not_implemented("a markup is created on the current view containing the stroke");
}

#[then("rotating the view exits the markup and it appears in the markup list")]
fn then_rotating_exits_and_lists(_world: &mut BddWorld) {
    expect::not_implemented("rotating the view exits the markup and it appears in the markup list");
}

#[then("a horizontal stroke and then a vertical stroke are drawn")]
fn then_horiz_then_vert_drawn(_world: &mut BddWorld) {
    expect::not_implemented("a horizontal stroke and then a vertical stroke are drawn");
}

#[then("the markup is hidden until the saved view is restored")]
fn then_markup_hidden_until_restored(_world: &mut BddWorld) {
    expect::not_implemented("the markup is hidden until the saved view is restored");
}

#[given("I click a position on the canvas")]
fn given_click_position_on_canvas(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when(regex = r#"^I click a position and type "([^"]+)"$"#)]
fn when_click_and_type_text(world: &mut BddWorld, text: String) {
    type_ui_text(world, &text);
}

#[when("I commit without typing")]
fn when_commit_without_typing(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then(
    regex = r#"^the text "([^"]+)" appears on the canvas in the chosen font, colour and style$"#
)]
fn then_text_appears_on_canvas(
    _world: &mut BddWorld,
    _expected: String,
    step: &cucumber::gherkin::Step,
) {
    expect::not_implemented(&step.value);
}

#[then("picking the text later lets me edit it")]
fn then_picking_text_editable(_world: &mut BddWorld) {
    expect::not_implemented("picking the text later lets me edit it");
}

#[then("no text item is created")]
fn then_no_text_created(_world: &mut BddWorld) {
    expect::not_implemented("no text item is created");
}

#[given("an active canvas layer with an image")]
fn given_canvas_with_image(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("a scene without sketch canvases")]
fn given_scene_without_canvases(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given(regex = r#"^a layer rotated (\d+(?:\.\d+)?) degrees$"#)]
fn given_layer_rotated(world: &mut BddWorld, deg: f64) {
    ensure_part_doc(world);
    assert!(deg.is_finite(), "expected finite numeric parameter");
}

#[when(
    regex = r#"^I set TranslateX to (-?\d+(?:\.\d+)?) and Rotate to (-?\d+(?:\.\d+)?) degrees$"#
)]
fn when_set_layer_transform(world: &mut BddWorld, tx: f64, rot: f64) {
    click_ui(world, "OK");
    assert!(tx.is_finite(), "expected finite numeric parameter");
    assert!(rot.is_finite(), "expected finite numeric parameter");
}

#[when("I choose Transform Layer")]
fn when_choose_transform_layer(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when("I click Reset")]
fn when_click_reset_layer(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then(
    regex = r#"^the layer image is moved (-?\d+(?:\.\d+)?) units in X and rotated (-?\d+(?:\.\d+)?) degrees$"#
)]
fn then_layer_image_transformed(
    _world: &mut BddWorld,
    _tx: f64,
    _rot: f64,
    step: &cucumber::gherkin::Step,
) {
    expect::not_implemented(&step.value);
}

#[then("the prompt says the transform tool cannot be used")]
fn then_prompt_transform_refused(_world: &mut BddWorld) {
    expect::not_implemented("the prompt says the transform tool cannot be used");
}

#[then("the layer transform is identity")]
fn then_layer_transform_identity(_world: &mut BddWorld) {
    expect::not_implemented("the layer transform is identity");
}
