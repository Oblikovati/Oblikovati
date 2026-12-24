// SPDX-License-Identifier: GPL-2.0-only
//! The four rectangle commands in the live window (#4430). Each step uses the ribbon, the mouse,
//! and the keys, and then compares the lines of the sketch and the texts of the view.

use super::super::{
    dimensions_group::{annotation, round_tool},
    pick::{self, Target},
    shared::{
        click_ui, open_fixture_on_sketch, open_ribbon_tool, press_ctrl, redo, set_view_orientation,
        tap_key, type_value, undo,
    },
    shared_asserts::active_sketch_entities,
};
use super::rect_shape::{CHANGE_TIME, lines, note_lines, note_shape};
use crate::{steps::expect, wait::wait_for, world::BddWorld};
use cucumber::gherkin::Step;

type Place = [f64; 2];

pub(in crate::steps::sketch) const TWO_POINT: &str = "Two Point Rectangle";
pub(in crate::steps::sketch) const CENTER: &str = "Two Point Center Rectangle";
pub(in crate::steps::sketch) const THREE_POINT: &str = "Three Point Rectangle";
pub(in crate::steps::sketch) const THREE_POINT_CENTER: &str = "Three Point Center Rectangle";

/// The panels of these tools stay open; each other dialog is a warning.
const TOOL_PANELS: [&str; 6] = [
    TWO_POINT,
    CENTER,
    THREE_POINT,
    THREE_POINT_CENTER,
    "Extend",
    "Scale",
];
/// The distance from the end of a ribbon button to the middle of its arrow, in pixels.
const TO_ARROW: i16 = 7;

/// The picks of a rectangle in an empty sketch, in centimeters: the third one is beside the line
/// of the first two.
pub(in crate::steps::sketch) const FIRST: Place = [-0.5, -0.4];
pub(in crate::steps::sketch) const OBLIQUE: Place = [0.6, 0.2];
const BESIDE: Place = [0.3, 0.9];
/// An empty sketch gets a view of this size, in centimeters.
pub(in crate::steps::sketch) const EMPTY_VIEW: f64 = 3.0;
/// Each new sketch has a point at its origin.
const ORIGIN_POINT: usize = 1;
/// The scenario state has the prompt of the tool for the first pick.
const FIRST_PROMPT: &str = "first_prompt";

/// Open the fixture between the backticks of the step, edit Sketch1, and take the named view.
///
/// # Example
/// `rect_tool::open_step_fixture(world, step)`
pub(in crate::steps::sketch) fn open_step_fixture(world: &mut BddWorld, step: &Step) {
    let path = step.value.split('`').nth(1);
    let path =
        path.unwrap_or_else(|| panic!("step {:?}: expected a file in backticks", step.value));
    open_fixture_on_sketch(world, path, "Sketch1");
    if step.value.contains("RIGHT view") {
        set_view_orientation(world, "RIGHT");
    }
    note_lines(world);
    // The first click in the new window can select a line of the fixture.
    leave(world);
}

/// The short name that the ribbon button of the command shows.
fn caption(tool: &str) -> &str {
    match tool {
        TWO_POINT => "Rectangle",
        CENTER => "Center Rect.",
        THREE_POINT => "3-Pt Rect.",
        other => other,
    }
}

/// Open the list at the arrow of the ribbon button `button`, and choose `row`.
fn choose_beside(world: &mut BddWorld, button: &str, row: &str) {
    expect::text_shown(world, &["Sketch"]);
    click_ui(world, "Sketch");
    expect::label_shown(world, button);
    let nodes = world.query_widgets().expect("query widgets");
    let mut bounds = nodes.iter().filter(|node| node.name == button);
    let bounds = bounds.find_map(|node| node.bounds);
    let [x, y, width, height] = bounds.expect("the place of the ribbon button");
    let arrow = [x + width + TO_ARROW, y + height / 2];
    world
        .click_at(arrow)
        .expect("click the arrow of the button");
    expect::text_shown(world, &[row]);
    click_ui(world, row);
}

/// No warning is open.
///
/// # Example
/// `rect_tool::no_warning(world)`
pub(in crate::steps::sketch) fn no_warning(world: &BddWorld) {
    expect::no_dialog_except(world, &TOOL_PANELS);
}

/// Start the rectangle command `tool` from the ribbon.
///
/// # Example
/// `rect_tool::start(world, rect_tool::TWO_POINT)`
pub(in crate::steps::sketch) fn start(world: &mut BddWorld, tool: &str) {
    if active_sketch_entities(world).len() <= ORIGIN_POINT {
        pick::look_at_area(world, [0.0; 2], EMPTY_VIEW);
    }
    note_lines(world);
    match tool {
        THREE_POINT_CENTER => choose_beside(world, caption(THREE_POINT), tool),
        _ => open_ribbon_tool(world, "Sketch", caption(tool)),
    }
    let prompt = match tool {
        TWO_POINT | THREE_POINT => "Select first corner",
        _ => "Select center",
    };
    world.sketch.kv.insert(FIRST_PROMPT.into(), prompt.into());
    expect::status(world, &[prompt]);
}

/// Start `tool` and click its first corner or its center.
///
/// # Example
/// `rect_tool::start_at_first(world, rect_tool::CENTER)`
pub(in crate::steps::sketch) fn start_at_first(world: &mut BddWorld, tool: &str) {
    start(world, tool);
    let first = if lines(world).is_empty() {
        Target::At(FIRST)
    } else {
        Target::Empty
    };
    pick::click(world, first);
    asks_for_second(world, tool);
}

/// The command waits for its second pick.
///
/// # Example
/// `rect_tool::asks_for_second(world, rect_tool::THREE_POINT)`
pub(in crate::steps::sketch) fn asks_for_second(world: &BddWorld, tool: &str) {
    let prompt = match tool {
        TWO_POINT => "Select opposite corner",
        CENTER => "Select corner",
        THREE_POINT => "Select second corner",
        _ => "Select second point",
    };
    expect::status(world, &[prompt]);
}

/// The command is active and waits for the first pick of the next rectangle.
///
/// # Example
/// `rect_tool::asks_for_first(world)`
pub(in crate::steps::sketch) fn asks_for_first(world: &BddWorld) {
    let prompt = world.sketch.kv.get(FIRST_PROMPT);
    let prompt = prompt.expect("a rectangle command: expected an earlier step that starts it");
    expect::status(world, &[prompt]);
}

/// Draw one rectangle with the mouse only.
///
/// # Example
/// `rect_tool::draw(world, rect_tool::THREE_POINT)`
pub(in crate::steps::sketch) fn draw(world: &mut BddWorld, tool: &str) {
    start_at_first(world, tool);
    click_second(world);
    if [THREE_POINT, THREE_POINT_CENTER].contains(&tool) {
        click_third(world);
    }
    asks_for_first(world);
}

/// Press each key: a name such as "Tab", or the characters of a number.
///
/// # Example
/// `rect_tool::keys(world, &["6", "Tab", "4", "Return"])`
pub(in crate::steps::sketch) fn keys(world: &mut BddWorld, keys: &[&str]) {
    for key in keys {
        match key.starts_with(|first: char| first.is_ascii_digit()) {
            true => type_value(world, key),
            false => tap_key(world, key),
        }
    }
}

/// Draw the rectangle of `tool` with the typed sizes `sizes`: width and height, or length,
/// angle, and width.
///
/// # Example
/// `rect_tool::draw_typed(world, rect_tool::THREE_POINT, &["6", "30", "4"])`
pub(in crate::steps::sketch) fn draw_typed(world: &mut BddWorld, tool: &str, sizes: &[&str]) {
    start_at_first(world, tool);
    match sizes {
        [length, angle, width] => {
            keys(world, &[length, "Tab", angle, "Return"]);
            asks_for_width(world, tool);
            keys(world, &[width, "Return"]);
        }
        [width, height] => keys(world, &[width, "Tab", height, "Return"]),
        other => panic!("rectangle sizes {other:?}: expected two or three"),
    }
    asks_for_first(world);
}

/// The command waits for the pick that gives the width, and its panel has one size field.
///
/// # Example
/// `rect_tool::asks_for_width(world, rect_tool::THREE_POINT)`
pub(in crate::steps::sketch) fn asks_for_width(world: &BddWorld, tool: &str) {
    let prompt = if tool == THREE_POINT {
        "Select third corner"
    } else {
        "Select third point"
    };
    expect::status(world, &[prompt]);
    expect::text_shown(world, &["Width"]);
    expect::text_absent(world, &["Angle"]);
}

/// Press Escape until no command is active.
///
/// # Example
/// `rect_tool::leave(world)`
pub(in crate::steps::sketch) fn leave(world: &mut BddWorld) {
    round_tool::leave(world);
}

/// Undo and redo the last action with the keys.
///
/// # Example
/// `rect_tool::undo_and_redo(world)`
pub(in crate::steps::sketch) fn undo_and_redo(world: &mut BddWorld) {
    undo(world);
    redo(world);
}

/// Click the place of the first pick.
///
/// # Example
/// `rect_tool::click_first(world)`
pub(in crate::steps::sketch) fn click_first(world: &mut BddWorld) {
    pick::click(world, Target::At(FIRST));
}

/// Click a second place that is oblique to the first one.
///
/// # Example
/// `rect_tool::click_second(world)`
pub(in crate::steps::sketch) fn click_second(world: &mut BddWorld) {
    pick::click(world, Target::At(OBLIQUE));
}

/// Move the pointer to the second place without a click.
///
/// # Example
/// `rect_tool::point_at_second(world)`
pub(in crate::steps::sketch) fn point_at_second(world: &mut BddWorld) {
    pick::hover(world, Target::At(OBLIQUE));
}

/// Click a place beside the line of the first two picks.
///
/// # Example
/// `rect_tool::click_third(world)`
pub(in crate::steps::sketch) fn click_third(world: &mut BddWorld) {
    pick::click(world, Target::At(BESIDE));
}

/// Give the active command its first pick for one more rectangle, away from the last one.
///
/// # Example
/// `rect_tool::continue_at_free_place(world)`
pub(in crate::steps::sketch) fn continue_at_free_place(world: &mut BddWorld) {
    note_lines(world);
    pick::click(world, Target::Empty);
    asks_for_second(world, CENTER);
}

/// Start Two Point Rectangle at a place to the right of and above the origin in the view, in
/// millimeters, and move the pointer up and to the right.
///
/// # Example
/// `rect_tool::start_at_view_place(world, [-4.0, -6.0])`
pub(in crate::steps::sketch) fn start_at_view_place(world: &mut BddWorld, place: Place) {
    start(world, TWO_POINT);
    let first = pick::from_view(world, place);
    pick::look_at_area(world, [0.0; 2], EMPTY_VIEW);
    pick::click(world, Target::At(first));
    asks_for_second(world, TWO_POINT);
    let up_right = pick::from_view(world, [place[0] + 1.0, place[1] + 1.0]);
    pick::hover(world, Target::At(up_right));
}

/// Look at the open sketch from the right. An empty sketch gets a usual size.
///
/// # Example
/// `rect_tool::take_right_view(world)`
pub(in crate::steps::sketch) fn take_right_view(world: &mut BddWorld) {
    set_view_orientation(world, "RIGHT");
}

/// The field `from` keeps its typed value, and the status bar tells that the keys go to `to`.
///
/// # Example
/// `rect_tool::locked_then(world, ("Length", "6"), "Angle")`
pub(in crate::steps::sketch) fn locked_then(
    world: &BddWorld,
    (from, value): (&str, &str),
    to: &str,
) {
    expect::field_value(world, from, value);
    expect::status(world, &[&format!("{to}:")]);
}

/// The field shows its zero in red, and the command still asks for `prompt`.
///
/// # Example
/// `rect_tool::zero_is_red(world, "Width", "Select third point")`
pub(in crate::steps::sketch) fn zero_is_red(world: &mut BddWorld, field: &str, prompt: &str) {
    expect::text_shown(world, &[prompt]);
    typed_zero_is_red(world, field);
}

/// The field shows its zero in red while the user still types. The status bar has the value then,
/// and not the prompt.
///
/// # Example
/// `rect_tool::typed_zero_is_red(world, "Width")`
pub(in crate::steps::sketch) fn typed_zero_is_red(world: &mut BddWorld, field: &str) {
    expect::field_value(world, field, "0");
    expect::red_text(world, field);
}

/// The field does not hold the zero that the user typed; it shows the size at the pointer.
///
/// # Example
/// `rect_tool::typed_size_is_gone(world, "Length")`
pub(in crate::steps::sketch) fn typed_size_is_gone(world: &BddWorld, field: &str) {
    expect::field_value(world, field, "0.000 mm");
}

/// Replace all text of the field that takes the keys.
///
/// # Example
/// `rect_tool::replace_all(world, "4")`
pub(in crate::steps::sketch) fn replace_all(world: &mut BddWorld, value: &str) {
    press_ctrl(world, 'a');
    keys(world, &[value, "Return"]);
}

/// The field without a typed size shows a size, and another size after a movement.
///
/// # Example
/// `rect_tool::live_size_follows_pointer(world, "Height")`
pub(in crate::steps::sketch) fn live_size_follows_pointer(world: &mut BddWorld, field: &str) {
    let here = expect::number_in_field(world, field);
    assert!(
        here > 0.0,
        "field {field:?}: expected a size above zero, got {here}"
    );
    pick::hover(world, Target::At(BESIDE));
    let there = expect::number_in_field(world, field);
    assert!(
        (here - there).abs() > 0.1,
        "field {field:?}: expected a change from {here}"
    );
}

/// End the command with the keys, and undo the rectangle.
///
/// # Example
/// `rect_tool::leave_and_undo(world)`
pub(in crate::steps::sketch) fn leave_and_undo(world: &mut BddWorld) {
    leave(world);
    undo(world);
}

/// Open the editor of the dimension `text`, and keep the shape and the text from before.
///
/// # Example
/// `rect_tool::open_editor(world, "6")`
pub(in crate::steps::sketch) fn open_editor(world: &mut BddWorld, text: &str) {
    annotation::note_text(world, text);
    note_shape(world);
    round_tool::reopen(world, text);
}

/// Type `value` into the open editor, and press Escape.
///
/// # Example
/// `rect_tool::type_and_escape(world, "8")`
pub(in crate::steps::sketch) fn type_and_escape(world: &mut BddWorld, value: &str) {
    round_tool::type_keys(world, value);
    annotation::escape(world, 1);
}

/// Open the dimension `text`, type `value`, and press Escape.
///
/// # Example
/// `rect_tool::propose(world, "4", "5")`
pub(in crate::steps::sketch) fn propose(world: &mut BddWorld, text: &str, value: &str) {
    open_editor(world, text);
    type_and_escape(world, value);
}

/// Open the dimension again that [`open_editor`] used.
///
/// # Example
/// `rect_tool::reopen(world)`
pub(in crate::steps::sketch) fn reopen(world: &mut BddWorld) {
    let text = annotation::noted_text(world);
    round_tool::reopen(world, &text);
}

/// Type `value` into the open editor, press Return, and end General Dimension.
///
/// # Example
/// `rect_tool::accept(world, "8")`
pub(in crate::steps::sketch) fn accept(world: &mut BddWorld, value: &str) {
    annotation::type_value(world, value);
    leave(world);
}

/// Give the dimension `text` the size `value`.
///
/// # Example
/// `rect_tool::change(world, "4", "5")`
pub(in crate::steps::sketch) fn change(world: &mut BddWorld, text: &str, value: &str) {
    open_editor(world, text);
    accept(world, value);
}

/// Draw one line with the typed length `length`, and end the command.
///
/// # Example
/// `rect_tool::draw_typed_line(world, "4")`
pub(in crate::steps::sketch) fn draw_typed_line(world: &mut BddWorld, length: &str) {
    open_ribbon_tool(world, "Sketch", "Line");
    pick::click(world, Target::At(FIRST));
    pick::hover(world, Target::At(OBLIQUE));
    keys(world, &[length, "Return"]);
    leave(world);
    annotation::shown(world, &[length]);
}

/// The view shows the two sizes and the direction of an oblique rectangle, as driving or as driven
/// dimensions.
///
/// # Example
/// `rect_tool::annotated(world, ["6", "4"])`
pub(in crate::steps::sketch) fn annotated(world: &BddWorld, [length, width]: [&str; 2]) {
    let both_ways = |text: &str| {
        let driven = format!("({text})");
        annotation::is_shown(world, text) || annotation::is_shown(world, &driven)
    };
    let texts = [length, width, "30.00"];
    let all = wait_for(CHANGE_TIME, || {
        texts.iter().all(|text| both_ways(text)).then_some(())
    });
    assert!(all.is_some(), "view: expected the sizes {texts:?}");
}
