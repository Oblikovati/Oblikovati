// SPDX-License-Identifier: GPL-2.0-only
//! Markup, text on a canvas, and the transform of a canvas layer (#4304).

use super::{
    canvas_picture::{make_canvas, read_canvas},
    paint_brushes::{DIAGONAL, PENCIL, drag_with_button, draw_constrained_pencil},
};
use crate::steps::{
    advanced_surfacing::{
        audit::{
            drawn_panels::{area_at, click_place, look_down_at, pixel_of},
            notes::{recall, remember},
        },
        eval::blackbox::{ensure_part_doc, set_viewport_orientation, tap_named_key, type_ui_text},
        geometry_probe::Point3,
        nav_pick::view_pick::drag_places,
        shared::{click_ui_widget, create_nurbs_primitive, start_named_tool},
        tool_windows::{fill_field, open_tool},
    },
    drawing::frame_probe::pictures_at,
    expect,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::types::FRONT_VIEW_ORIENTATION;

const MARKUP: &str = "Markup";
const MARKUPS: &str = "Markup Lister";
const TRANSFORM: &str = "Transform Canvas Layer";
const TEXT: &str = "Sketch Text";
/// Ends in cm of a stroke in the empty space beside the model.
const STROKE: [Point3; 2] = [[-9.0, 7.0, 0.0], [9.0, 7.0, 0.0]];
const TEXT_PLACE: Point3 = [-2.0, 0.0, 0.0];
/// Smallest difference of a colour channel between a stroke and the background.
const CONTRAST: f64 = 12.0;

/// Colour of the pixel at the middle of the stroke, where the view from the top shows it.
fn colour_of_stroke(world: &mut BddWorld) -> [f64; 3] {
    let at = recall(world, "markup-place");
    let area = [at[0] as i16 - 1, at[1] as i16 - 1, 2, 2];
    pictures_at(world, &[area], 1)[0][0].map(f64::from)
}

/// Start the markup, and keep the colour of the place where the stroke will be.
fn begin_markup(world: &mut BddWorld) {
    start_named_tool(world, MARKUP);
    look_down_at(world, [0.0; 3]);
    let place = pixel_of(world, [0.0, STROKE[0][1], 0.0]).map(f64::from);
    remember(world, "markup-place", &place);
    let empty = colour_of_stroke(world);
    remember(world, "markup-empty", &empty);
}

fn assert_stroke_shown(world: &mut BddWorld, shown: bool) {
    let empty = recall(world, "markup-empty");
    let colour = colour_of_stroke(world);
    let is_drawn = colour
        .iter()
        .zip(&empty)
        .any(|(a, b)| (a - b).abs() >= CONTRAST);
    assert_eq!(
        is_drawn, shown,
        "stroke in the view: the colour is {colour:?}, and it was {empty:?}"
    );
}

/// The number of markups that the lister shows. Its window stays open.
fn listed_markups(world: &mut BddWorld) -> usize {
    open_tool(world, MARKUPS);
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let rows = nodes.iter().filter(|node| node.role == "list item");
    rows.filter(|row| row.name.contains(MARKUP)).count()
}

#[given("a perspective view of a model with no active markup")]
fn given_perspective_no_markup(world: &mut BddWorld) {
    create_nurbs_primitive(world, "cube", "MarkedModel");
}

#[given("an active markup")]
fn given_active_markup(world: &mut BddWorld) {
    create_nurbs_primitive(world, "cube", "MarkedModel");
    begin_markup(world);
}

#[given("a markup drawn in the perspective window")]
fn given_markup_drawn_perspective(world: &mut BddWorld) {
    create_nurbs_primitive(world, "cube", "MarkedModel");
    draw_markup(world);
    assert_stroke_shown(world, true);
}

fn draw_markup(world: &mut BddWorld) {
    begin_markup(world);
    drag_places(world, STROKE[0], STROKE[1]);
}

#[when("I draw a freehand stroke with a markup brush")]
fn when_draw_freehand_markup(world: &mut BddWorld) {
    draw_markup(world);
}

/// The markup is active already in its scenario. The other scenario has a canvas only.
#[when("I drag with the middle button and then with the right button")]
fn when_drag_mmb_then_rmb(world: &mut BddWorld) {
    if !world.part.named_feature_kinds.contains_key("MarkedModel") {
        return draw_constrained_pencil(world);
    }
    let empty = colours_of_cross(world);
    remember(world, "markup-cross", &empty);
    drag_with_button(world, "middle");
    drag_with_button(world, "right");
}

/// Colours where a horizontal and a vertical line from the start of the diagonal drag go.
fn colours_of_cross(world: &mut BddWorld) -> Vec<f64> {
    let [start, end] = DIAGONAL;
    let along = [(start[0] + end[0]) / 2.0, start[1], 0.0];
    let up = [start[0], (start[1] + end[1]) / 2.0, 0.0];
    let places = [along, up].map(|at| area_at(world, at));
    let colours = pictures_at(world, &places, 1);
    let parts = colours.iter().map(|area| area[0].map(f64::from));
    parts.flatten().collect()
}

#[then("a markup is created on the current view containing the stroke")]
fn then_markup_created_with_stroke(world: &mut BddWorld) {
    assert_stroke_shown(world, true);
}

#[then("rotating the view exits the markup and it appears in the markup list")]
fn then_rotating_exits_and_lists(world: &mut BddWorld) {
    set_viewport_orientation(world, FRONT_VIEW_ORIENTATION);
    assert_stroke_shown(world, false);
    assert_eq!(listed_markups(world), 1, "markups in the lister");
}

#[then("a horizontal stroke and then a vertical stroke are drawn")]
fn then_horiz_then_vert_drawn(world: &mut BddWorld) {
    let [empty, drawn] = [recall(world, "markup-cross"), colours_of_cross(world)];
    let lines = [0, 3].map(|first| {
        let parts = first..first + 3;
        parts
            .into_iter()
            .any(|at| (drawn[at] - empty[at]).abs() >= CONTRAST)
    });
    assert_eq!(lines, [true; 2], "horizontal and vertical line in the view");
}

#[then("the markup is hidden until the saved view is restored")]
fn then_markup_hidden_until_restored(world: &mut BddWorld) {
    assert_stroke_shown(world, false);
    assert_eq!(listed_markups(world), 1, "markups in the lister");
    let restored = world.double_click_widget(MARKUP);
    restored.unwrap_or_else(|e| panic!("restore the view of the markup: {e}"));
    assert_stroke_shown(world, true);
}

#[given("I click a position on the canvas")]
fn given_click_position_on_canvas(world: &mut BddWorld) {
    make_canvas(world);
    place_text(world);
}

fn place_text(world: &mut BddWorld) {
    start_named_tool(world, TEXT);
    look_down_at(world, [0.0; 3]);
    click_place(world, TEXT_PLACE);
}

#[when(regex = r#"^I click a position and type "([^"]+)"$"#)]
fn when_click_and_type_text(world: &mut BddWorld, text: String) {
    start_named_tool(world, TEXT);
    fill_field(world, "Colour", "255 0 0");
    look_down_at(world, [0.0; 3]);
    click_place(world, TEXT_PLACE);
    type_ui_text(world, &text);
    tap_named_key(world, "Return");
}

#[when("I commit without typing")]
fn when_commit_without_typing(world: &mut BddWorld) {
    tap_named_key(world, "Return");
}

/// The letters are wider than high, and they have the colour of the tool.
#[then(
    regex = r#"^the text "([^"]+)" appears on the canvas in the chosen font, colour and style$"#
)]
fn then_text_appears_on_canvas(world: &mut BddWorld, expected: String) {
    let picture = read_canvas(world);
    let [left, top, right, bottom] = picture.bounds();
    assert!(
        right - left > bottom - top,
        "expected the line {expected:?}, got the area {left} {top} {right} {bottom}"
    );
    let [red, green, blue] = picture.ink();
    assert!(
        red > 250.0 && green < 5.0 && blue < 5.0,
        "expected red letters, got {red} {green} {blue}"
    );
}

#[then("picking the text later lets me edit it")]
fn then_picking_text_editable(world: &mut BddWorld) {
    place_text(world);
    expect::field_value(world, "Text", "Rev A");
}

#[then("no text item is created")]
fn then_no_text_created(world: &mut BddWorld) {
    let alpha = read_canvas(world).strongest(0..usize::MAX);
    assert_eq!(alpha, 0, "highest alpha of the canvas");
}

/// The image is one long stroke, thus its picture shows its place and its angle.
#[given("an active canvas layer with an image")]
fn given_canvas_with_image(world: &mut BddWorld) {
    make_canvas(world);
    start_named_tool(world, PENCIL);
    look_down_at(world, [0.0; 3]);
    drag_places(world, [-2.0, 0.0, 0.0], [2.0, 0.0, 0.0]);
    let pose = read_canvas(world).pose();
    remember(world, "layer-pose", &pose);
}

#[given("a scene without sketch canvases")]
fn given_scene_without_canvases(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given(regex = r#"^a layer rotated (\d+(?:\.\d+)?) degrees$"#)]
fn given_layer_rotated(world: &mut BddWorld, degrees: f64) {
    given_canvas_with_image(world);
    start_named_tool(world, TRANSFORM);
    fill_field(world, "Rotate", &degrees.to_string());
    assert_layer_pose(world, 0.0, degrees);
}

#[when(
    regex = r#"^I set TranslateX to (-?\d+(?:\.\d+)?) and Rotate to (-?\d+(?:\.\d+)?) degrees$"#
)]
fn when_set_layer_transform(world: &mut BddWorld, along_x: f64, degrees: f64) {
    start_named_tool(world, TRANSFORM);
    fill_field(world, "TranslateX", &along_x.to_string());
    fill_field(world, "Rotate", &degrees.to_string());
    click_ui_widget(world, "OK");
}

#[when("I choose Transform Layer")]
fn when_choose_transform_layer(world: &mut BddWorld) {
    start_named_tool(world, TRANSFORM);
}

#[when("I click Reset")]
fn when_click_reset_layer(world: &mut BddWorld) {
    click_ui_widget(world, "Reset");
}

/// The image is `along_x` pixels to the right of its first place, and turned by `degrees`.
fn assert_layer_pose(world: &mut BddWorld, along_x: f64, degrees: f64) {
    let before = recall(world, "layer-pose");
    let after = read_canvas(world).pose();
    let moved = after[0] - before[0];
    let turned = after[2] - before[2];
    assert!(
        (moved - along_x).abs() <= 1.0 && (turned - degrees).abs() <= 1.0,
        "expected a move of {along_x} and a turn of {degrees} degrees, got {moved} and {turned}"
    );
}

#[then(
    regex = r#"^the layer image is moved (-?\d+(?:\.\d+)?) units in X and rotated (-?\d+(?:\.\d+)?) degrees$"#
)]
fn then_layer_image_transformed(world: &mut BddWorld, along_x: f64, degrees: f64) {
    assert_layer_pose(world, along_x, degrees);
}

#[then("the layer transform is identity")]
fn then_layer_transform_identity(world: &mut BddWorld) {
    assert_layer_pose(world, 0.0, 0.0);
}
