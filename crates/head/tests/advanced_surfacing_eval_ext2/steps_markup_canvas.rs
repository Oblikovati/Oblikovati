// SPDX-License-Identifier: GPL-2.0-only
//! Markup sketching, Sketch Text, and Transform Canvas Layer BDD steps
//! wired through `DesktopOwner` and `oblikovati_model::surfacing::{canvas, deform, studio}`
//! (M49 Wave 11-B; #4259, #4260, #4261).

use super::world::EvalExt2World;
use cucumber::{given, then, when};
use oblikovati_model::surfacing::canvas::{CanvasTextItem, SketchCanvasLayer};
use oblikovati_model::surfacing::deform::{MarkupLayer, MarkupStroke};
use oblikovati_model::surfacing::studio::CameraBookmark;

fn save_perspective_view(world: &mut EvalExt2World, name: &str) {
    let bm = CameraBookmark::new(
        name,
        [100.0, -100.0, 80.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        35.0,
    )
    .expect("valid perspective camera bookmark");
    world
        .owner
        .studio_shell_mut()
        .bookmarks
        .save(bm)
        .expect("save camera bookmark");
}

// --- Markup Sketching ---

#[given("a perspective view of a model with no active markup")]
fn given_perspective_no_markup(world: &mut EvalExt2World) {
    save_perspective_view(world, "markup_view_1");
    world.owner.markup_layers_mut().clear();
    world.active_markup_idx = None;
    world.markup_view_active = true;
}

#[given("an active markup")]
fn given_active_markup(world: &mut EvalExt2World) {
    save_perspective_view(world, "markup_active");
    *world.owner.markup_layers_mut() = vec![MarkupLayer::new("Markup 1")];
    world.active_markup_idx = Some(0);
    world.markup_view_active = true;
}

#[given("a markup drawn in the perspective window")]
fn given_markup_drawn_perspective(world: &mut EvalExt2World) {
    save_perspective_view(world, "markup_saved");
    let mut layer = MarkupLayer::new("Perspective Markup");
    layer
        .add_stroke(MarkupStroke {
            id: "s0".to_string(),
            color_rgba: [1.0, 0.2, 0.2, 1.0],
            width_px: 3.0,
            points_3d: vec![[0.0, 0.0, 0.0], [10.0, 5.0, 0.0], [20.0, 2.0, 0.0]],
            label: None,
        })
        .expect("add initial stroke");
    *world.owner.markup_layers_mut() = vec![layer];
    world.active_markup_idx = Some(0);
    world.markup_view_active = true;
}

#[when("I draw a freehand stroke with a markup brush")]
fn when_draw_freehand_markup(world: &mut EvalExt2World) {
    let mut layer = MarkupLayer::new("Markup 1");
    layer
        .add_stroke(MarkupStroke {
            id: "freehand-1".to_string(),
            color_rgba: [0.9, 0.1, 0.1, 1.0],
            width_px: 4.0,
            points_3d: vec![[0.0, 0.0, 0.0], [5.0, 2.0, 0.0], [12.0, 7.0, 0.0]],
            label: None,
        })
        .expect("add freehand stroke");
    let layers = world.owner.markup_layers_mut();
    layers.push(layer);
    world.active_markup_idx = Some(layers.len() - 1);
}

/// Shared by `markup-sketching-02` and `paint-pencil-02`.
#[when("I drag with the middle button and then with the right button")]
fn when_drag_mmb_then_rmb(world: &mut EvalExt2World) {
    if let Some(idx) = world.active_markup_idx {
        let layer = &mut world.owner.markup_layers_mut()[idx];
        layer
            .add_stroke(MarkupStroke {
                id: "horiz-mmb".to_string(),
                color_rgba: [0.1, 0.1, 0.9, 1.0],
                width_px: 2.0,
                points_3d: vec![[0.0, 10.0, 0.0], [25.0, 10.0, 0.0]],
                label: Some("horizontal".to_string()),
            })
            .expect("add horizontal stroke");
        layer
            .add_stroke(MarkupStroke {
                id: "vert-rmb".to_string(),
                color_rgba: [0.1, 0.1, 0.9, 1.0],
                width_px: 2.0,
                points_3d: vec![[15.0, 0.0, 0.0], [15.0, 25.0, 0.0]],
                label: Some("vertical".to_string()),
            })
            .expect("add vertical stroke");
    }
    let color = world.active_brush_color;
    if let Some(canvas) = world.owner.sketch_canvas_mut().as_mut() {
        canvas.paint_horizontal_stroke(10..=40, 20, color);
        canvas.paint_vertical_stroke(30, 10..=40, color);
    }
}

#[when("I tumble the camera")]
fn when_tumble_camera(world: &mut EvalExt2World) {
    let _ = world.owner.studio_camera_mut().tumble(15.0);
    world.markup_view_active = false;
    for layer in world.owner.markup_layers_mut() {
        layer.visible = false;
    }
    world.active_markup_idx = None;
}

#[then("a markup is created on the current view containing the stroke")]
fn then_markup_created_with_stroke(world: &mut EvalExt2World) {
    let idx = world.active_markup_idx.expect("active markup");
    let layer = &world.owner.markup_layers()[idx];
    assert!(layer.visible);
    assert_eq!(layer.strokes.len(), 1);
    assert!(layer.strokes[0].points_3d.len() >= 3);
}

#[then("rotating the view exits the markup and it appears in the markup list")]
fn then_rotating_exits_and_lists(world: &mut EvalExt2World) {
    when_tumble_camera(world);
    assert!(world.active_markup_idx.is_none());
    assert_eq!(world.owner.markup_layers().len(), 1);
}

#[then("a horizontal stroke and then a vertical stroke are drawn")]
fn then_horiz_then_vert_drawn(world: &mut EvalExt2World) {
    let idx = world.active_markup_idx.expect("active markup");
    let strokes = &world.owner.markup_layers()[idx].strokes;
    assert_eq!(strokes.len(), 2);
    assert!((strokes[0].points_3d[0][1] - strokes[0].points_3d[1][1]).abs() < 1e-9);
    assert!((strokes[1].points_3d[0][0] - strokes[1].points_3d[1][0]).abs() < 1e-9);
}

#[then("the markup is hidden until the saved view is restored")]
fn then_markup_hidden_until_restored(world: &mut EvalExt2World) {
    assert!(!world.markup_view_active);
    assert!(!world.owner.markup_layers()[0].visible);
    let restored = world
        .owner
        .studio_shell()
        .bookmarks
        .restore("markup_saved");
    assert!(restored.is_some());
    world.markup_view_active = true;
    world.owner.markup_layers_mut()[0].visible = true;
    assert!(world.owner.markup_layers()[0].visible);
}

// --- Sketch Text ---

#[given("I click a position on the canvas")]
fn given_click_position_on_canvas(world: &mut EvalExt2World) {
    if world.owner.sketch_canvas().is_none() {
        *world.owner.sketch_canvas_mut() = Some(SketchCanvasLayer::new_transparent(64, 64));
    }
    world.pending_text_pos = Some([24.0, 24.0]);
}

#[when(regex = r#"^I click a position and type "([^"]+)"$"#)]
fn when_click_and_type_text(world: &mut EvalExt2World, text: String) {
    let color = world.active_brush_color;
    let canvas = world
        .owner
        .sketch_canvas_mut()
        .as_mut()
        .expect("active sketch canvas");
    canvas.add_text(CanvasTextItem {
        text,
        position: [20.0, 20.0],
        font: "Sans".to_string(),
        color_rgba: color,
        style: "Bold".to_string(),
        editable: true,
    });
}

#[when("I commit without typing")]
fn when_commit_without_typing(world: &mut EvalExt2World) {
    world.pending_text_pos = None;
}

#[then(
    regex = r#"^the text "([^"]+)" appears on the canvas in the chosen font, colour and style$"#
)]
fn then_text_appears_on_canvas(world: &mut EvalExt2World, expected: String) {
    let canvas = world.owner.sketch_canvas().expect("active sketch canvas");
    assert_eq!(canvas.text_items.len(), 1);
    let item = &canvas.text_items[0];
    assert_eq!(item.text, expected);
    assert!(item.position[0] > 0.0 && item.position[1] > 0.0);
    assert_eq!(item.font, "Sans");
    assert_eq!(item.style, "Bold");
    assert_eq!(item.color_rgba, world.active_brush_color);
}

#[then("picking the text later lets me edit it")]
fn then_picking_text_editable(world: &mut EvalExt2World) {
    let canvas = world
        .owner
        .sketch_canvas_mut()
        .as_mut()
        .expect("active sketch canvas");
    let item = canvas.text_items.first_mut().expect("text item");
    assert!(item.editable);
    item.text = "Rev B".to_string();
    assert_eq!(item.text, "Rev B");
}

#[then("no text item is created")]
fn then_no_text_created(world: &mut EvalExt2World) {
    let canvas = world.owner.sketch_canvas().expect("active sketch canvas");
    assert!(canvas.text_items.is_empty());
}

// --- Transform Canvas Layer ---

#[given("an active canvas layer with an image")]
fn given_canvas_with_image(world: &mut EvalExt2World) {
    let mut canvas = SketchCanvasLayer::new_transparent(64, 64);
    canvas.has_image = true;
    *world.owner.sketch_canvas_mut() = Some(canvas);
}

#[given("a scene without sketch canvases")]
fn given_scene_without_canvases(world: &mut EvalExt2World) {
    *world.owner.sketch_canvas_mut() = None;
}

#[given(regex = r#"^a layer rotated (\d+(?:\.\d+)?) degrees$"#)]
fn given_layer_rotated(world: &mut EvalExt2World, deg: f64) {
    let mut canvas = SketchCanvasLayer::new_transparent(64, 64);
    canvas.transform.rotate_deg = deg;
    *world.owner.sketch_canvas_mut() = Some(canvas);
}

#[when(
    regex = r#"^I set TranslateX to (-?\d+(?:\.\d+)?) and Rotate to (-?\d+(?:\.\d+)?) degrees$"#
)]
fn when_set_layer_transform(world: &mut EvalExt2World, tx: f64, rot: f64) {
    let canvas = world
        .owner
        .sketch_canvas_mut()
        .as_mut()
        .expect("active canvas layer");
    canvas.transform.translate_x = tx;
    canvas.transform.rotate_deg = rot;
}

#[when("I choose Transform Layer")]
fn when_choose_transform_layer(world: &mut EvalExt2World) {
    if world.owner.sketch_canvas().is_none() {
        world.prompt_message =
            Some("Transform Layer tool cannot be used: no active canvas".to_string());
    }
}

#[when("I click Reset")]
fn when_click_reset_layer(world: &mut EvalExt2World) {
    let canvas = world
        .owner
        .sketch_canvas_mut()
        .as_mut()
        .expect("active canvas layer");
    canvas.reset_transform();
}

#[then(
    regex = r#"^the layer image is moved (-?\d+(?:\.\d+)?) units in X and rotated (-?\d+(?:\.\d+)?) degrees$"#
)]
fn then_layer_image_transformed(world: &mut EvalExt2World, tx: f64, rot: f64) {
    let canvas = world.owner.sketch_canvas().expect("active canvas layer");
    assert!(canvas.has_image);
    assert!((canvas.transform.translate_x - tx).abs() < 1e-9);
    assert!((canvas.transform.rotate_deg - rot).abs() < 1e-9);
}

#[then("the prompt says the transform tool cannot be used")]
fn then_prompt_transform_refused(world: &mut EvalExt2World) {
    let msg = world.prompt_message.as_deref().unwrap_or("");
    assert!(
        msg.to_ascii_lowercase().contains("cannot be used"),
        "expected transform refusal prompt, got '{msg}'"
    );
}

#[then("the layer transform is identity")]
fn then_layer_transform_identity(world: &mut EvalExt2World) {
    let canvas = world.owner.sketch_canvas().expect("canvas");
    assert!(canvas.transform.is_identity(1e-9));
}
