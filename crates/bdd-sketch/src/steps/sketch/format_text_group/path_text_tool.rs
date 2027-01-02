// SPDX-License-Identifier: GPL-2.0-only
//! The Geometry Text command and its window in the live application (#4430): the pointer selects
//! the curve, and the keys fill the fields.

use super::{format_tool, ops};
use crate::{
    a11y::A11yNode,
    steps::{
        expect,
        sketch::{
            panel_checks,
            pick::{self, Target},
            primitives_group::rect_tool::choose_beside,
            view_colors::{Color, area_shows},
        },
    },
    wait::wait_for,
    world::BddWorld,
};
use std::{f64::consts::FRAC_PI_3, time::Duration};

pub(super) const WINDOW: &str = "Geometry-Text";
pub(super) const NESTED: &str = "Format Text";
/// The controls that a text with Fit Text does not use.
pub(super) const ALIGNMENTS: [&str; 3] = ["Left", "Center", "Right"];
/// The text of the scenarios after the degree symbol.
pub(super) const AB_DEGREE: &str = "ab\u{b0}";
const PICK_PROMPT: &str = "select a line or an arc";
const SAMPLE: &str = "sample of the geometry text";
const TIME: Duration = Duration::from_secs(10);
/// All curves of the fixture with the texts around them, in centimeters.
const VIEW: ([f64; 2], f64) = ([2.0, 3.5], 8.5);

/// The three curves of the fixtures for geometry text. All lengths are in centimeters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Path {
    Level,
    Oblique,
    Arc,
}

impl Path {
    /// The start and the end of a line, and the start and the center of the arc.
    pub(super) fn frame(self) -> [[f64; 2]; 2] {
        match self {
            Self::Level => [[0.0, 3.0], [4.0, 3.0]],
            Self::Oblique => [[0.0, 0.0], [3.0, 1.0]],
            Self::Arc => [[0.0, 5.0], [2.0, 5.0]],
        }
    }

    /// A place on the curve, away from its ends and from its middle.
    pub(super) fn target(self) -> Target {
        let [from, to] = self.frame();
        Target::At(match self {
            Self::Arc => {
                let (sin, cos) = FRAC_PI_3.sin_cos();
                let radius = to[0] - from[0];
                [to[0] + radius * cos, to[1] + radius * sin]
            }
            _ => [0, 1].map(|axis| from[axis] + (to[axis] - from[axis]) * 0.7),
        })
    }
}

/// Look at all curves of the fixture at right angles.
///
/// # Example
/// `path_text_tool::look(world)`
pub(super) fn look(world: &BddWorld) {
    pick::look_at_area(world, VIEW.0, VIEW.1);
}

/// Start the command from the list beside Text. It waits for a curve.
///
/// # Example
/// `path_text_tool::start(world)`
pub(super) fn start(world: &mut BddWorld) {
    look(world);
    choose_beside(world, "Text", "Geometry Text");
    waits_for_path(world);
}

/// The command asks for a curve and has no window.
///
/// # Example
/// `path_text_tool::waits_for_path(world)`
pub(super) fn waits_for_path(world: &BddWorld) {
    expect::status(world, &[PICK_PROMPT]);
    expect::panel_open(world, &[WINDOW, NESTED], false);
}

/// Click `path`; the window opens for it.
///
/// # Example
/// `path_text_tool::pick_path(world, Path::Arc)`
pub(super) fn pick_path(world: &mut BddWorld, path: Path) {
    pick::click(world, path.target());
    expect::panel_open(world, &[WINDOW], true);
}

/// Start the command and select `path`.
///
/// # Example
/// `path_text_tool::open_on(world, Path::Level)`
pub(super) fn open_on(world: &mut BddWorld, path: Path) {
    start(world);
    pick_path(world, path);
    holds(world, "");
}

/// The text area has exactly `text`.
///
/// # Example
/// `path_text_tool::holds(world, "ab")`
pub(super) fn holds(world: &BddWorld, text: &str) {
    expect::panel_open(world, &[WINDOW], true);
    let mut seen = None;
    let same = wait_for(TIME, || {
        let nodes = world.query_widgets().ok()?;
        let is_area = |node: &&A11yNode| node.role == "text" && node.name == "Text";
        seen = nodes.iter().find(is_area).map(|node| node.value.clone());
        (seen.as_deref() == Some(text)).then_some(())
    });
    assert!(same.is_some(), "Text: expected {text:?}, got {seen:?}");
}

/// Give the keyboard to the text area.
///
/// # Example
/// `path_text_tool::focus(world)`
pub(super) fn focus(world: &mut BddWorld) {
    let clicked = world.click_widget_with_role("Text", "text");
    clicked.unwrap_or_else(|cause| panic!("text area: {cause}"));
}

/// Type `letters` one after the other at the cursor.
///
/// # Example
/// `path_text_tool::write(world, "ab")`
pub(super) fn write(world: &mut BddWorld, letters: &str) {
    focus(world);
    ops::press_ctrl(world, 'a');
    let mut typed = String::new();
    for letter in letters.chars() {
        typed.push(letter);
        ops::type_value(world, &letter.to_string());
        holds(world, &typed);
    }
}

/// Select all letters in the text area.
///
/// # Example
/// `path_text_tool::select_all(world)`
pub(super) fn select_all(world: &mut BddWorld) {
    focus(world);
    ops::press_ctrl(world, 'a');
}

/// Replace the value of `field` and go to the next field, which applies it to the window.
///
/// # Example
/// `path_text_tool::fill(world, "Offset", "2")`
pub(super) fn fill(world: &mut BddWorld, field: &str, value: &str) {
    format_tool::fill(world, field, value);
    ops::tap_key(world, "Tab");
}

/// Click Update. The window stays open.
///
/// # Example
/// `path_text_tool::update(world)`
pub(super) fn update(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Update"], true);
    ops::click_ui(world, "Update");
    world.settle_input();
    expect::panel_open(world, &[WINDOW], true);
}

/// Close the window with `button`: OK or Cancel. The sketch is at Ready.
///
/// # Example
/// `path_text_tool::close(world, "OK")`
pub(super) fn close(world: &mut BddWorld, button: &str) {
    format_tool::click_front(world, button);
    is_closed(world);
}

/// The window is closed, and no command waits.
///
/// # Example
/// `path_text_tool::is_closed(world)`
pub(super) fn is_closed(world: &BddWorld) {
    expect::panel_open(world, &[WINDOW, NESTED], false);
    expect::status(world, &["Ready"]);
}

/// Double-click a letter of the text at `place`; the window opens for the text.
///
/// # Example
/// `path_text_tool::reopen_at(world, place)`
pub(super) fn reopen_at(world: &mut BddWorld, place: [f64; 2]) {
    pick::double_click(world, Target::At(place));
    expect::panel_open(world, &[WINDOW], true);
}

/// Turn on the check box `name`.
///
/// # Example
/// `path_text_tool::turn_on(world, "Fit Text")`
pub(super) fn turn_on(world: &mut BddWorld, name: &str) {
    expect::widget_checked(world, &[name], false);
    ops::click_ui(world, name);
    expect::widget_checked(world, &[name], true);
}

/// Turn on the radio button `name`.
///
/// # Example
/// `path_text_tool::choose(world, "Position 2")`
pub(super) fn choose(world: &mut BddWorld, name: &str) {
    ops::click_ui(world, name);
    expect::radio_chosen(world, name);
}

/// Choose `row` in the list `list`.
///
/// # Example
/// `path_text_tool::choose_row(world, "Font", "Arial")`
pub(super) fn choose_row(world: &mut BddWorld, list: &str, row: &str) {
    let opened = world.click_widget_with_role(list, "list item");
    opened.unwrap_or_else(|cause| panic!("list {list:?}: {cause}"));
    format_tool::choose_row(world, row);
}

/// Give all letters the red of the basic colors.
///
/// # Example
/// `path_text_tool::make_red(world)`
pub(super) fn make_red(world: &mut BddWorld) {
    ops::click_ui(world, "Color");
    expect::panel_open(world, &["Color"], true);
    let is_red = |node: &A11yNode| {
        node.name.starts_with("basic color") && node.name.ends_with("(255, 0, 0)")
    };
    let swatch = wait_for(TIME, || {
        let nodes = world.query_widgets().ok()?;
        nodes.into_iter().find(is_red)?.center()
    });
    let swatch = swatch.expect("a red swatch in the basic colors");
    world.click_at(swatch).expect("click the red swatch");
    format_tool::click_front(world, "OK");
    expect::panel_open(world, &["Color"], false);
}

/// The full format of the scenarios: bold, italic, underlined, red letters of 6.10 mm.
///
/// # Example
/// `path_text_tool::format_red(world)`
pub(super) fn format_red(world: &mut BddWorld) {
    select_all(world);
    for style in ["Bold", "Italic", "Underline"] {
        turn_on(world, style);
    }
    choose_row(world, "Size", "6.10 mm");
    make_red(world);
}

/// Put the degree symbol at the end of the text `before`.
///
/// # Example
/// `path_text_tool::add_degree(world, "ab")`
pub(super) fn add_degree(world: &mut BddWorld, before: &str) {
    focus(world);
    ops::tap_key(world, "End");
    choose_row(world, "Symbol", "Degree");
    holds(world, &format!("{before}\u{b0}"));
}

/// Give the text a different curve. The sketch gets the change with Update.
///
/// # Example
/// `path_text_tool::replace_path(world, Path::Oblique)`
pub(super) fn replace_path(world: &mut BddWorld, path: Path) {
    format_tool::click_front(world, "Geometry");
    expect::status(world, &[PICK_PROMPT]);
    pick::click(world, path.target());
    expect::status(world, &["enter the text"]);
}

/// The area beside the button Color shows `color`.
///
/// # Example
/// `path_text_tool::swatch_is(world, RED)`
pub(super) fn swatch_is(world: &mut BddWorld, color: Color) {
    let button = world.find_widget("Color").expect("the button Color");
    let [left, top, _, side] = button.bounds.expect("the place of the button Color");
    let place = [left - side, top + side / 4, side / 2, side / 2];
    area_shows(world, place, color, true);
}

fn sample(world: &BddWorld, letters: &str) -> Option<A11yNode> {
    let nodes = world.query_widgets().ok()?.into_iter();
    let mut texts = nodes.filter(|node| node.role == "label" && !node.value.is_empty());
    texts.find(|node| node.name == letters)
}

/// The sample of the window shows `letters` in the style `style`.
///
/// # Example
/// `path_text_tool::sample_has(world, "ab", "bold italic")`
pub(super) fn sample_has(world: &mut BddWorld, letters: &str, style: &str) {
    let mut seen = None;
    let settled = wait_for(TIME, || {
        seen = sample(world, letters).map(|node| (node.value, node.bounds));
        let (value, bounds) = seen.as_ref()?;
        (value == style).then_some(bounds.expect("the place of the sample"))
    });
    let bounds =
        settled.unwrap_or_else(|| panic!("sample {letters:?}: expected {style:?}, got {seen:?}"));
    world.shell.places_before.insert(SAMPLE.into(), bounds);
}

/// The sample shows `letters` larger than the last [`sample_has`] saw them.
///
/// # Example
/// `path_text_tool::sample_is_larger(world, "ab")`
pub(super) fn sample_is_larger(world: &BddWorld, letters: &str) {
    let before = world.shell.places_before.get(SAMPLE);
    let before = before.expect("the sample of a step before")[3];
    let mut height = None;
    let settled = wait_for(TIME, || {
        height = sample(world, letters)?.bounds.map(|bounds| bounds[3]);
        (f64::from(height?) > 1.5 * f64::from(before)).then_some(())
    });
    assert!(
        settled.is_some(),
        "sample: expected higher than {before}, got {height:?}"
    );
}

/// Fit Text is on, thus Stretch and the alignment are not available.
///
/// # Example
/// `path_text_tool::fits_text(world)`
pub(super) fn fits_text(world: &BddWorld) {
    expect::widget_checked(world, &["Fit Text"], true);
    expect::field_enabled(world, "Stretch", false);
    expect::widget_enabled(world, &ALIGNMENTS, false);
}

/// OK and Update are available, or they are not.
///
/// # Example
/// `path_text_tool::can_apply(world, false)`
pub(super) fn can_apply(world: &BddWorld, available: bool) {
    expect::widget_enabled(world, &["OK", "Update"], available);
}

/// The offset and the stretch have these values.
///
/// # Example
/// `path_text_tool::has_layout(world, 2.0, 50.0)`
pub(super) fn has_layout(world: &BddWorld, offset: f64, stretch: f64) {
    panel_checks::number_is(world, "Offset", offset);
    panel_checks::number_is(world, "Stretch", stretch);
}

/// The number of texts in the sketch.
///
/// # Example
/// `path_text_tool::has_texts(world, 1)`
pub(super) fn has_texts(world: &BddWorld, count: usize) {
    let mut found = 0;
    let settled = wait_for(TIME, || {
        let rows = ops::active_sketch_entities(world);
        found = rows.iter().filter(|row| row.kind == "text").count();
        (found == count).then_some(())
    });
    assert!(settled.is_some(), "texts: expected {count}, got {found}");
}

#[cfg(test)]
mod tests {
    use super::{Path, Target};

    #[test]
    fn the_place_on_the_arc_has_the_distance_of_the_radius_from_its_center() {
        let Target::At([x, y]) = Path::Arc.target() else {
            panic!("expected a place");
        };
        let distance = (x - 2.0).hypot(y - 5.0);
        assert!((distance - 2.0).abs() < 1e-9 && y > 5.0, "{x} {y}"); // tol:test
    }
}
