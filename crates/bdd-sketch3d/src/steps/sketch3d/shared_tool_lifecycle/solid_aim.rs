// SPDX-License-Identifier: GPL-2.0-only
//! Clicks on the box of the saved solids and on the sketch items around it, and the colors of its
//! faces and edges (#4430).
//!
//! Each fixture has the same box of 40 x 30 x 20 mm with a corner at the origin. Each function
//! turns the view first, because a click at a fixed pixel can find a different item.

use crate::steps::camera_view::Space;
use crate::steps::drawing::frame_probe::colors_at;
use crate::steps::expect;
use crate::steps::sketch::{pick, pixel_has_selection_color, pixel_is_green};
use crate::steps::sketch3d::constraint_ops::set_camera_view;
use crate::steps::sketch3d::equation_curve::body::{self, pixel_of};
use crate::wait::wait_for;
use crate::world::BddWorld;
use std::time::Duration;

/// From the clicked place to the eye: the top, the front, and the right side are visible.
pub(super) const OBLIQUE: Space = [6.0, -9.0, 9.0];
/// Only the front of the box is visible, also at its upper edge. The view is not along the Y axis,
/// because the line over the edge has that direction.
pub(super) const FRONT: Space = [1.8, -12.0, -1.7];
/// The right corner of the upper edge of the front.
pub(super) const CORNER: Space = [4.0, 0.0, 2.0];
/// The distance of a click from an edge that the click must not select, in pixels.
const BESIDE_EDGE: f64 = 16.0;
const LOOK_TIME: Duration = Duration::from_secs(3);
/// The place in the scenario state for the last clicked pixel.
const CLICKED: &str = "clicked_solid_pixel";
/// The mark in the scenario state for the saved box.
const HAS_BOX: &str = "has_solid_box";

/// The name of the button that closes the list of the candidates.
const CLOSE_LIST: &str = "Close candidates";

/// The three visible sides of the box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Side {
    Top,
    Front,
    Right,
}

impl Side {
    /// An edge of the side that is far from the clicked places and that has no sketch curve.
    fn far_edge(self) -> [Space; 2] {
        match self {
            Self::Top => [[0.0, 3.0, 2.0], [4.0, 3.0, 2.0]],
            // The labels of the profile cover the lower edge.
            Self::Front => [[0.0; 3], [0.0, 0.0, 2.0]],
            Self::Right => [[4.0, 0.0, 0.0], [4.0, 3.0, 0.0]],
        }
    }
}

/// Look at `place` from the direction `way`, and click it.
///
/// # Example
/// `solid_aim::click(world, solid_aim::CORNER, solid_aim::OBLIQUE)`
pub(super) fn click(world: &mut BddWorld, place: Space, way: Space) {
    look(world, place, way);
    click_shown(world, place);
}

/// Look at `target` from the direction `way`.
///
/// # Example
/// `solid_aim::look(world, [0.0; 3], solid_aim::OBLIQUE)`
pub(super) fn look(world: &mut BddWorld, target: Space, way: Space) {
    let eye = [0, 1, 2].map(|axis| target[axis] + way[axis]);
    set_camera_view(world, eye, target, "solid-aim");
}

/// The saved box is the solid of this scenario.
///
/// # Example
/// `solid_aim::note_box(world)` after the fixture is open.
pub(super) fn note_box(world: &mut BddWorld) {
    world.sketch.kv.insert(HAS_BOX.into(), String::new());
}

/// Click a free place on the front of the saved box; false when the scenario has a different solid.
///
/// # Example
/// `if !solid_aim::click_front_of_box(world) { click_other_solid(world) }`
pub(in crate::steps::sketch3d) fn click_front_of_box(world: &mut BddWorld) -> bool {
    let has_box = world.sketch.kv.contains_key(HAS_BOX);
    if has_box {
        click(world, [1.0, 0.0, 0.7], FRONT);
    }
    has_box
}

/// Click `place` in the present view.
///
/// # Example
/// `solid_aim::click_shown(world, [2.0, 0.0, 2.0])`
pub(super) fn click_shown(world: &mut BddWorld, place: Space) {
    let at = pixel_of(world, place);
    let state = &mut world.sketch.kv;
    state.insert(CLICKED.into(), format!("{},{}", at[0], at[1]));
    let clicked = world.click_at(at);
    clicked.unwrap_or_else(|cause| panic!("click {place:?} at {at:?}: {cause}"));
}

/// The pixel of the last click of this module.
///
/// # Example
/// `let at = solid_aim::clicked_pixel(world).unwrap_or(middle);`
pub(super) fn clicked_pixel(world: &BddWorld) -> Option<[i16; 2]> {
    let (x, y) = world.sketch.kv.get(CLICKED)?.split_once(',')?;
    Some([x.parse().ok()?, y.parse().ok()?])
}

/// Click the top of the box beside `edge_place`, which is on its border. `inward` goes from there
/// into the top.
///
/// # Example
/// `solid_aim::click_top_beside(world, solid_aim::CORNER, [-1.0, 1.0, 0.0])`
pub(super) fn click_top_beside(world: &mut BddWorld, edge_place: Space, inward: Space) {
    look(world, edge_place, OBLIQUE);
    let at = |part: f64| [0, 1, 2].map(|axis| edge_place[axis] + inward[axis] * part);
    let away = |world: &BddWorld, part: f64| {
        let [from, to] = [edge_place, at(part)].map(|place| pixel_of(world, place));
        f64::from(to[0] - from[0]).hypot(f64::from(to[1] - from[1]))
    };
    let one = away(world, 1.0);
    click_shown(world, at(BESIDE_EDGE / one));
}

/// The view outlines the side in green.
///
/// # Example
/// `solid_aim::side_is_green(world, Side::Top)`
pub(super) fn side_is_green(world: &mut BddWorld, side: Side) {
    body::line_is_green(world, side.far_edge());
}

/// The view outlines the side in the color of the selection, or not.
///
/// # Example
/// `solid_aim::side_has_selection_color(world, Side::Front, true)`
pub(super) fn side_has_selection_color(world: &mut BddWorld, side: Side, chosen: bool) {
    body::line_has_selection_color(world, side.far_edge(), chosen);
}

/// The view outlines one side at the corner in green.
///
/// # Example
/// `solid_aim::a_side_is_green(world)`
pub(super) fn a_side_is_green(world: &mut BddWorld) {
    let sides = [Side::Top, Side::Front, Side::Right];
    let middles = sides.map(|side| pixel_of(world, middle(side.far_edge())));
    let green = wait_for(LOOK_TIME, || {
        let mut middles = middles.iter();
        let is_seen = middles.any(|at| {
            let seen = colors_at(world, pick::ink::around(*at));
            seen.into_iter().any(pick::ink::is_green)
        });
        is_seen.then_some(())
    });
    assert!(
        green.is_some(),
        "sides {sides:?}: expected a green outline, got none"
    );
}

/// The selection is one of the three edges at the corner, and the view shows it in blue.
///
/// # Example
/// `solid_aim::corner_edge_is_selected(world)`
pub(super) fn corner_edge_is_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
    let ends = [[0.0, 0.0, 2.0], [4.0, 3.0, 2.0], [4.0, 0.0, 0.0]];
    let middles = ends.map(|end| pixel_of(world, middle([CORNER, end])));
    let blue = middles.iter().any(|at| pick::pixel_is_selected(world, *at));
    assert!(
        blue,
        "edges at {CORNER:?}: expected one in blue at {middles:?}"
    );
}

/// The place `at` is green, the color of the item below the pointer.
///
/// # Example
/// `solid_aim::place_is_green(world, [-8.0, -2.0, 0.0])`
pub(super) fn place_is_green(world: &mut BddWorld, at: Space) {
    let at = pixel_of(world, at);
    pixel_is_green(world, at);
}

/// The place `at` has the color of the selection.
///
/// # Example
/// `solid_aim::place_is_blue(world, [2.0, 1.5, 2.0])`
pub(super) fn place_is_blue(world: &mut BddWorld, at: Space) {
    let at = pixel_of(world, at);
    pixel_has_selection_color(world, at, true);
}

/// The open list has each entry of `wanted`, such as "2. Edge", at the place of its number.
///
/// # Example
/// `solid_aim::list_has(world, &["1. Face".into(), "2. Face".into()])`
pub(super) fn list_has(world: &BddWorld, wanted: &[String]) {
    expect::text_shown(world, &[pick::chooser::CHOOSER]);
    let rows = list_rows(world);
    for entry in wanted {
        let number = entry
            .split_once('.')
            .and_then(|(number, _)| number.parse().ok());
        let number: usize = number.unwrap_or_else(|| panic!("{entry:?}: expected \"1. Face\""));
        let row = number.checked_sub(1).and_then(|index| rows.get(index));
        assert_eq!(row, Some(entry), "row {number} of the list {rows:?}");
    }
}

/// The list of the candidates opens. The row of the menu has the name of the list, thus only the
/// button that closes the list shows that it is open.
///
/// # Example
/// `solid_aim::list_opens(world)` after a click on Select Other.
pub(super) fn list_opens(world: &BddWorld) {
    let shown = wait_for(LOOK_TIME, || {
        let nodes = world.query_widgets().ok()?;
        nodes
            .iter()
            .any(|node| node.name == CLOSE_LIST)
            .then_some(())
    });
    assert!(
        shown.is_some(),
        "list of the candidates: expected {CLOSE_LIST:?}, got none"
    );
}

/// The list of the candidates is open. The answer waits until the window shows the list or the
/// arrow that opens it.
///
/// # Example
/// `if !solid_aim::list_is_open(world) { sketch::chooser_open(world) }`
pub(super) fn list_is_open(world: &BddWorld) -> bool {
    let shown = wait_for(LOOK_TIME, || {
        let nodes = world.query_widgets().ok()?;
        let mut names = nodes.into_iter().map(|node| node.name);
        names.find(|name| [CLOSE_LIST, pick::chooser::ARROW].contains(&name.as_str()))
    });
    shown.as_deref() == Some(CLOSE_LIST)
}

/// The rows of the open list come after its title.
fn list_rows(world: &BddWorld) -> Vec<String> {
    let nodes = world.query_widgets().expect("accessible widgets");
    let title = nodes
        .iter()
        .position(|node| node.name == pick::chooser::CHOOSER);
    let rows = nodes[title.expect("the title of the list")..].iter();
    let is_row = |name: &&String| name.starts_with(|first: char| first.is_ascii_digit());
    rows.map(|node| &node.name)
        .filter(is_row)
        .cloned()
        .collect()
}

fn middle([start, end]: [Space; 2]) -> Space {
    [0, 1, 2].map(|axis| (start[axis] + end[axis]) * 0.5)
}

#[cfg(test)]
mod tests {
    use super::{Side, middle};

    #[test]
    fn the_far_edge_of_a_side_has_its_middle_between_its_corners() {
        assert_eq!(middle(Side::Top.far_edge()), [2.0, 3.0, 2.0]);
        assert_eq!(middle(Side::Right.far_edge()), [4.0, 1.5, 0.0]);
    }
}
