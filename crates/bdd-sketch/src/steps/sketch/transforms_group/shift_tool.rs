// SPDX-License-Identifier: GPL-2.0-only
//! The Move and Copy panels in the live window (#4430): the pointer selects the geometry, the base
//! point and the end point, and Precise Input takes the typed positions. The checks compare the
//! curves of the sketch with the noted ones.

use super::done_button;
use super::rotate_state::{self, Place};
use super::rotate_tool::{self, OPTIMIZE};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::{line_tool, round_tool};
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::shared::{click_ui, open_folded_tool};
use crate::steps::sketch::shared_asserts::{active_sketch_entities, distance};
use crate::world::BddWorld;

pub(super) const MOVE: &str = "Move";
pub(super) const COPY: &str = "Copy";
pub(super) const CLIPBOARD: &str = "Clipboard";
/// The button that ends the selection of the geometry.
const BASE_BUTTON: &str = "Base Point";
/// The scenario state has the last displacement and its possible error under this name.
const LAST_SHIFT: &str = "last_shift";
/// A typed displacement is exact.
const EXACT_CM: f64 = 1.0e-6; // tol:test
/// A click gives a whole pixel, and the window rounds the place one time more.
const CLICK_PIXELS: f64 = 2.0;
/// The half of the larger axis of the ellipses in the fixtures of Copy and Move, in centimeters.
/// The contract gives only the center of an ellipse.
const ELLIPSE_RADIUS: f64 = 0.8;
/// Two places nearer than this are one place for a click.
const APART_PIXELS: f64 = 24.0;
/// The view is this many times larger than a small displacement.
const NEAR_VIEW: f64 = 12.0;
/// The view is this many times larger than the geometry, thus the end points are in it.
const VIEW_PART: f64 = 2.4;

/// Start `panel` from the ribbon.
///
/// # Example
/// `shift_tool::open(world, shift_tool::COPY)`
pub(super) fn open(world: &mut BddWorld, panel: &str) {
    rotate_state::note_first(world);
    look_around(world);
    open_folded_tool(world, "Modify", panel);
    expect::panel_open(world, &[panel], true);
}

/// Start `panel` and give each check box in `options` its state.
///
/// # Example
/// `shift_tool::open_with(world, shift_tool::MOVE, &[("Copy", false)])`
pub(super) fn open_with(world: &mut BddWorld, panel: &str, options: &[(&str, bool)]) {
    open(world, panel);
    for (name, on) in options {
        rotate_tool::set_option(world, name, *on);
    }
}

/// Look at all curves with free space around them.
fn look_around(world: &BddWorld) {
    let curves = rotate_state::curves(world);
    let corners = curves.iter().flat_map(|curve| {
        let round = if curve.points.len() == 1 {
            curve.radius.max(ELLIPSE_RADIUS)
        } else {
            0.0
        };
        let around = |at: &Place| [at.map(|part| part - round), at.map(|part| part + round)];
        curve.points.iter().flat_map(around).collect::<Vec<_>>()
    });
    if let Some((middle, size)) = area_of(corners) {
        pick::look_at_area(world, middle, size * VIEW_PART);
    }
}

fn area_of(places: impl Iterator<Item = Place>) -> Option<(Place, f64)> {
    let grow = |area: Option<[Place; 2]>, at: Place| {
        let [low, high] = area.unwrap_or([at; 2]);
        let edge = |axis: usize| (low[axis].min(at[axis]), high[axis].max(at[axis]));
        let [x, y] = [edge(0), edge(1)];
        Some([[x.0, y.0], [x.1, y.1]])
    };
    let [low, high] = places.fold(None, grow)?;
    let middle = [0, 1].map(|axis| (low[axis] + high[axis]) * 0.5);
    Some((middle, (high[0] - low[0]).max(high[1] - low[1])))
}

/// Click the outline of the only circle or ellipse, and keep it for the checks.
///
/// # Example
/// `shift_tool::pick_round(world, "ellipse")`
pub(super) fn pick_round(world: &mut BddWorld, kind: &str) {
    let rows = active_sketch_entities(world);
    let radius = rows
        .iter()
        .find(|row| row.kind == kind)
        .map(|row| row.radius);
    let radius = radius
        .filter(|radius| *radius > 0.0)
        .unwrap_or(ELLIPSE_RADIUS);
    let [x, y] = center_of(world, kind);
    pick::click(world, Target::At([x + radius, y]));
    rotate_tool::keep_kind(world, kind);
}

/// The center of the first curve of the wire kind `kind`, in centimeters.
///
/// # Example
/// `shift_tool::center_of(world, "circle")`
pub(super) fn center_of(world: &BddWorld, kind: &str) -> Place {
    let curves = active_sketch_entities(world);
    let curve = curves.iter().find(|row| row.kind == kind);
    let center = curve.and_then(|row| super::ops::entity_points_cm(row).first().copied());
    center.unwrap_or_else(|| panic!("sketch: expected the center of a {kind:?}"))
}

/// The panel waits for the geometry, and no message is open.
///
/// # Example
/// `shift_tool::asks_for_geometry(world, shift_tool::MOVE)`
pub(super) fn asks_for_geometry(world: &BddWorld, panel: &str) {
    // Stretch asks for the ends of the geometry.
    let word = if panel == "Stretch" {
        "stretch"
    } else {
        "geometry"
    };
    waits_for(world, panel, word);
}

/// The panel waits for the base point, and no message is open.
///
/// # Example
/// `shift_tool::asks_for_base(world, shift_tool::COPY)`
pub(super) fn asks_for_base(world: &BddWorld, panel: &str) {
    waits_for(world, panel, "base point");
}

/// The panel waits for the end point, and no message is open.
///
/// # Example
/// `shift_tool::asks_for_end(world, shift_tool::COPY)`
pub(super) fn asks_for_end(world: &BddWorld, panel: &str) {
    // Copy names the end point "the destination".
    let word = if panel == COPY {
        "destination"
    } else {
        "endpoint"
    };
    waits_for(world, panel, word);
}

fn waits_for(world: &BddWorld, panel: &str, word: &str) {
    expect::panel_open(world, &[panel], true);
    expect::no_dialog_except(world, &[panel, "Precise Input", "Command"]);
    expect::status(world, &[word]);
}

/// End the selection of the geometry with its button. With the optimization, the command does this
/// without the user.
///
/// # Example
/// `shift_tool::request_base(world, shift_tool::MOVE)`
pub(super) fn request_base(world: &mut BddWorld, panel: &str) {
    let nodes = world.query_widgets().expect("query widgets");
    let button = nodes.iter().find(|node| node.name == BASE_BUTTON);
    if button.is_some_and(|node| node.enabled) {
        click_ui(world, BASE_BUTTON);
    }
    asks_for_base(world, panel);
}

/// Click the base point at `base`, in centimeters.
///
/// # Example
/// `shift_tool::pick_base(world, shift_tool::COPY, [0.0; 2])`
pub(super) fn pick_base(world: &mut BddWorld, panel: &str, base: Place) {
    request_base(world, panel);
    pick::click(world, Target::At(base));
    rotate_tool::note_center(world, base);
    asks_for_end(world, panel);
}

/// Click the end point `by` centimeters away from the base point.
///
/// # Example
/// `shift_tool::pick_end(world, [1.0, 0.0])`
pub(super) fn pick_end(world: &mut BddWorld, by: Place) {
    let base = rotate_state::picks(world).center;
    let end = [base[0] + by[0], base[1] + by[1]];
    let mut pixels = pixels_between(world, base, end);
    if pixels < APART_PIXELS {
        // The click would select the base point again, thus the user turns the mouse wheel.
        let middle = [0, 1].map(|axis| (base[axis] + end[axis]) * 0.5);
        pick::look_at_area(world, middle, distance(base, end) * NEAR_VIEW);
        pixels = pixels_between(world, base, end);
    }
    pick::click(world, Target::At(end));
    keep_shift(world, by, distance(by, [0.0; 2]) / pixels * CLICK_PIXELS);
}

pub(super) fn pixels_between(world: &BddWorld, from: Place, to: Place) -> f64 {
    let [from, to] = pick::pixels_at(world, &[from, to])[..] else {
        panic!("base point and end point: expected two pixels");
    };
    f64::from(to[0] - from[0]).hypot(f64::from(to[1] - from[1]))
}

/// Keep a displacement that a step gives with typed values.
///
/// # Example
/// `shift_tool::typed(world, [2.0, 0.0])`
pub(super) fn typed(world: &mut BddWorld, by: Place) {
    keep_shift(world, by, EXACT_CM);
}

fn keep_shift(world: &mut BddWorld, by: Place, near: f64) {
    let text = serde_json::to_string(&(by, near)).expect("a displacement as JSON");
    world.sketch.kv.insert(LAST_SHIFT.into(), text);
}

/// The last displacement and its possible error, in centimeters.
///
/// # Example
/// `let (by, near) = shift_tool::last_shift(world);`
pub(super) fn last_shift(world: &BddWorld) -> (Place, f64) {
    let text = world.sketch.kv.get(LAST_SHIFT);
    let text = text.expect("Move or Copy: expected an earlier step that gives the end point");
    serde_json::from_str(text).expect("a displacement as JSON")
}

/// The sketch got a copy of the selected curves at the last displacement, and nothing else changed.
///
/// # Example
/// `shift_tool::is_copied(world)`
pub(super) fn is_copied(world: &mut BddWorld) {
    let (by, near) = last_shift(world);
    let sources = rotate_state::sources(world).into_iter();
    let copies = sources.map(|curve| curve.shifted(by)).collect();
    rotate_state::are_added(world, copies, near);
}

/// The selected curves moved by the last displacement, and nothing else changed.
///
/// # Example
/// `shift_tool::is_moved(world)`
pub(super) fn is_moved(world: &mut BddWorld) {
    let (by, near) = last_shift(world);
    let sources = rotate_state::sources(world);
    let moved: Vec<_> = sources.iter().map(|curve| curve.shifted(by)).collect();
    rotate_state::are_replaced(world, &moved, near);
}

/// The selected curves moved by the last displacement, together with the curves that a relation
/// connects to them.
///
/// # Example
/// `shift_tool::is_moved_with_others(world)`
pub(super) fn is_moved_with_others(world: &mut BddWorld) {
    let (by, near) = last_shift(world);
    let sources = rotate_state::sources(world);
    let moved: Vec<_> = sources.iter().map(|curve| curve.shifted(by)).collect();
    rotate_state::have_moved(world, &moved, near);
}

/// Where the last displacement goes on the screen: millimeters to the right, and up.
///
/// # Example
/// `let [right, up] = shift_tool::shift_on_screen(world);`
pub(super) fn shift_on_screen(world: &BddWorld) -> Place {
    pick::to_view(world, last_shift(world).0)
}

/// Copy or move the selected ellipse or circle with two clicks, and see the result.
///
/// # Example
/// `shift_tool::place_round(world, shift_tool::COPY, "circle", [1.5, 0.0])`
pub(super) fn place_round(world: &mut BddWorld, panel: &str, kind: &str, by: Place) {
    pick_round(world, kind);
    pick_base(world, panel, center_of(world, kind));
    pick_end(world, by);
}

/// Move only the line `number` with its start as the base point, and leave the command.
///
/// # Example
/// `shift_tool::move_line(world, 0, [0.0, 1.0])`
pub(in crate::steps::sketch) fn move_line(world: &mut BddWorld, number: usize, by: Place) {
    open_with(world, MOVE, &[("Copy", false)]);
    pick::click(world, line_tool::curve(world, number));
    rotate_tool::keep_nth(world, "line", number);
    let start = line_tool::ends(world, number)[0];
    pick_base(world, MOVE, start);
    pick_end(world, by);
    round_tool::leave(world);
}

/// Click the button that ends the command, and see that the panel closes.
///
/// # Example
/// `shift_tool::finish(world)`
pub(super) fn finish(world: &mut BddWorld) {
    done_button::click(world);
    expect::panel_open(world, &[MOVE, COPY], false);
}

/// The panel is closed, no command is active, and the curves are as in the newest noted state.
///
/// # Example
/// `shift_tool::ended_unchanged(world, shift_tool::COPY)`
pub(super) fn ended_unchanged(world: &BddWorld, panel: &str) {
    expect::panel_open(world, &[panel, "Precise Input"], false);
    expect::status(world, &["Ready"]);
    rotate_state::is_at(world, 0);
}

/// Give the check boxes of Move their states.
///
/// # Example
/// `shift_tool::set_move(world, MoveOptions { copy: false, precise: true, single: true })`
pub(super) fn set_move(world: &mut BddWorld, options: MoveOptions) {
    rotate_tool::set_option(world, OPTIMIZE, options.single);
    rotate_tool::set_option(world, "Copy", options.copy);
    rotate_tool::set_option(world, rotate_tool::PRECISE, options.precise);
}

/// The check boxes of the open Move panel have these states.
///
/// # Example
/// `shift_tool::move_has(world, MoveOptions { copy: false, precise: true, single: true })`
pub(super) fn move_has(world: &BddWorld, options: MoveOptions) {
    let MoveOptions {
        copy,
        precise,
        single,
    } = options;
    rotate_tool::options_are(world, &[OPTIMIZE], single);
    expect::widget_checked(world, &["Copy"], copy);
    rotate_tool::options_are(world, &[rotate_tool::PRECISE], precise);
}

/// The states of the check boxes of Move.
#[derive(Clone, Copy)]
pub(super) struct MoveOptions {
    pub(super) copy: bool,
    pub(super) precise: bool,
    pub(super) single: bool,
}

#[cfg(test)]
mod tests {
    use super::area_of;

    #[test]
    fn the_area_holds_all_places() {
        let places = [[-1.0, 3.0], [1.0, 3.0], [0.0, -1.0]];
        assert_eq!(area_of(places.into_iter()), Some(([0.0, 1.0], 4.0)));
        assert_eq!(area_of(std::iter::empty()), None);
    }
}
