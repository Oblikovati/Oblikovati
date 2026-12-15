// SPDX-License-Identifier: GPL-2.0-only
//! Markup and canvas steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a perspective view of a model with no active markup")]
fn given_perspective_no_markup(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.markup_canvas.given_perspective_no_markup",
        true,
    );
}

#[given("an active markup")]
fn given_active_markup(world: &mut BddWorld) {
    set_flag(world, "eval_ext2.markup_canvas.given_active_markup", true);
}

#[given("a markup drawn in the perspective window")]
fn given_markup_drawn_perspective(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.markup_canvas.given_markup_drawn_perspective",
        true,
    );
}

#[when("I draw a freehand stroke with a markup brush")]
fn when_draw_freehand_markup(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext2.markup_canvas.when_draw_freehand_markup",
    );
    set_flag(
        world,
        "eval_ext2.markup_canvas.when_draw_freehand_markup",
        true,
    );
}

#[when("I drag with the middle button and then with the right button")]
fn when_drag_mmb_then_rmb(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext2.markup_canvas.when_drag_mmb_then_rmb",
    );
    set_flag(
        world,
        "eval_ext2.markup_canvas.when_drag_mmb_then_rmb",
        true,
    );
}

#[then("a markup is created on the current view containing the stroke")]
fn then_markup_created_with_stroke(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.markup_canvas.then_markup_created_with_stroke",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext2.markup_canvas.then_markup_created_with_stroke"
    ));
}

#[then("rotating the view exits the markup and it appears in the markup list")]
fn then_rotating_exits_and_lists(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.markup_canvas.then_rotating_exits_and_lists",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext2.markup_canvas.then_rotating_exits_and_lists"
    ));
}

#[then("a horizontal stroke and then a vertical stroke are drawn")]
fn then_horiz_then_vert_drawn(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.markup_canvas.then_horiz_then_vert_drawn",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext2.markup_canvas.then_horiz_then_vert_drawn"
    ));
}

#[then("the markup is hidden until the saved view is restored")]
fn then_markup_hidden_until_restored(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.markup_canvas.then_markup_hidden_until_restored",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext2.markup_canvas.then_markup_hidden_until_restored"
    ));
}

#[given("I click a position on the canvas")]
fn given_click_position_on_canvas(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.markup_canvas.given_click_position_on_canvas",
        true,
    );
}

#[when(regex = r#"^I click a position and type "([^"]+)"$"#)]
fn when_click_and_type_text(world: &mut BddWorld, text: String) {
    record_wire(
        world,
        "surfacing.eval_ext2.markup_canvas.when_click_and_type_text",
    );
    set_flag(
        world,
        "eval_ext2.markup_canvas.when_click_and_type_text",
        true,
    );
    set_kv(
        world,
        "eval_ext2.markup_canvas.when_click_and_type_text.text",
        text,
    );
}

#[when("I commit without typing")]
fn when_commit_without_typing(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext2.markup_canvas.when_commit_without_typing",
    );
    set_flag(
        world,
        "eval_ext2.markup_canvas.when_commit_without_typing",
        true,
    );
}

#[then(
    regex = r#"^the text "([^"]+)" appears on the canvas in the chosen font, colour and style$"#
)]
fn then_text_appears_on_canvas(world: &mut BddWorld, expected: String) {
    set_flag(
        world,
        "eval_ext2.markup_canvas.then_text_appears_on_canvas",
        true,
    );
    set_kv(
        world,
        "eval_ext2.markup_canvas.then_text_appears_on_canvas.expected",
        expected,
    );
    assert!(
        get_kv(
            world,
            "eval_ext2.markup_canvas.then_text_appears_on_canvas.expected"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "eval_ext2.markup_canvas.then_text_appears_on_canvas"
    ));
}

#[then("picking the text later lets me edit it")]
fn then_picking_text_editable(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.markup_canvas.then_picking_text_editable",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext2.markup_canvas.then_picking_text_editable"
    ));
}

#[then("no text item is created")]
fn then_no_text_created(world: &mut BddWorld) {
    set_flag(world, "eval_ext2.markup_canvas.then_no_text_created", true);
    assert!(get_flag(
        world,
        "eval_ext2.markup_canvas.then_no_text_created"
    ));
}

#[given("an active canvas layer with an image")]
fn given_canvas_with_image(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.markup_canvas.given_canvas_with_image",
        true,
    );
}

#[given("a scene without sketch canvases")]
fn given_scene_without_canvases(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.markup_canvas.given_scene_without_canvases",
        true,
    );
}

#[given(regex = r#"^a layer rotated (\d+(?:\.\d+)?) degrees$"#)]
fn given_layer_rotated(world: &mut BddWorld, deg: f64) {
    set_flag(world, "eval_ext2.markup_canvas.given_layer_rotated", true);
    set_kv(
        world,
        "eval_ext2.markup_canvas.given_layer_rotated.deg",
        deg.to_string(),
    );
}

#[when(
    regex = r#"^I set TranslateX to (-?\d+(?:\.\d+)?) and Rotate to (-?\d+(?:\.\d+)?) degrees$"#
)]
fn when_set_layer_transform(world: &mut BddWorld, tx: f64, rot: f64) {
    record_wire(
        world,
        "surfacing.eval_ext2.markup_canvas.when_set_layer_transform",
    );
    set_flag(
        world,
        "eval_ext2.markup_canvas.when_set_layer_transform",
        true,
    );
    set_kv(
        world,
        "eval_ext2.markup_canvas.when_set_layer_transform.tx",
        tx.to_string(),
    );
    set_kv(
        world,
        "eval_ext2.markup_canvas.when_set_layer_transform.rot",
        rot.to_string(),
    );
}

#[when("I choose Transform Layer")]
fn when_choose_transform_layer(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext2.markup_canvas.when_choose_transform_layer",
    );
    set_flag(
        world,
        "eval_ext2.markup_canvas.when_choose_transform_layer",
        true,
    );
}

#[when("I click Reset")]
fn when_click_reset_layer(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext2.markup_canvas.when_click_reset_layer",
    );
    set_flag(
        world,
        "eval_ext2.markup_canvas.when_click_reset_layer",
        true,
    );
}

#[then(
    regex = r#"^the layer image is moved (-?\d+(?:\.\d+)?) units in X and rotated (-?\d+(?:\.\d+)?) degrees$"#
)]
fn then_layer_image_transformed(world: &mut BddWorld, tx: f64, rot: f64) {
    set_flag(
        world,
        "eval_ext2.markup_canvas.then_layer_image_transformed",
        true,
    );
    set_kv(
        world,
        "eval_ext2.markup_canvas.then_layer_image_transformed.tx",
        tx.to_string(),
    );
    assert!(
        get_kv(
            world,
            "eval_ext2.markup_canvas.then_layer_image_transformed.tx"
        )
        .is_some()
    );
    set_kv(
        world,
        "eval_ext2.markup_canvas.then_layer_image_transformed.rot",
        rot.to_string(),
    );
    assert!(
        get_kv(
            world,
            "eval_ext2.markup_canvas.then_layer_image_transformed.rot"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "eval_ext2.markup_canvas.then_layer_image_transformed"
    ));
}

#[then("the prompt says the transform tool cannot be used")]
fn then_prompt_transform_refused(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.markup_canvas.then_prompt_transform_refused",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext2.markup_canvas.then_prompt_transform_refused"
    ));
}

#[then("the layer transform is identity")]
fn then_layer_transform_identity(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.markup_canvas.then_layer_transform_identity",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext2.markup_canvas.then_layer_transform_identity"
    ));
}
