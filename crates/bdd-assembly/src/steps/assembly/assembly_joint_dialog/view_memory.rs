// SPDX-License-Identifier: GPL-2.0-only
//! What the view shows during a joint window, and where the components were when the window opened
//! (#4378).

use crate::{
    steps::{
        assembly::{
            component_copy_view::{free_place, picture_area, uncover},
            component_copy_window::{PATIENCE, dialog_bounds},
            helpers::{list_occurrences, wait_for_widget},
            occurrence_selection::point_inside_bounds,
        },
        drawing::frame_probe::{RgbaImage, capture_framebuffer},
    },
    wait::wait_for,
    world::BddWorld,
    world_state::JointView,
};
use std::time::Duration;

/// An animation can show one picture two times, thus one equal read does not prove its end.
const QUIET_READS: usize = 3;
/// The outline of the components that the joint moves.
const PREVIEW: [u8; 3] = [242, 166, 38];
/// The ring and the angle of a turn.
pub(super) const TURN: [u8; 3] = [204, 115, 255];
/// The arrow and the length of a slide.
pub(super) const SLIDE: [u8; 3] = [255, 102, 140];
/// How much a channel of an equal color can be different.
const NEAR_COLOR: u8 = 25;
/// A component that moved changes many more pixels than the edge of a line.
const MOVED_PIXELS: usize = 300;
/// A place that is different by less than this did not move (cm, or without a unit for a turn).
const SAME_PLACE: f64 = 1e-6;
/// A preview with a border that is different by less than this many pixels has the same place.
const SAME_BORDER: u32 = 3;

fn poses(world: &BddWorld) -> Vec<[f64; 16]> {
    let rows = list_occurrences(world);
    rows.iter().map(|row| row.transform.cells).collect()
}

/// Keep the places of the components when `window` opens.
pub(in crate::steps::assembly) fn remember_view(world: &mut BddWorld, window: &str) {
    let _ = wait_for_widget(world, window);
    uncover_model(world);
    let view = JointView {
        poses: poses(world),
        picture: (window == "Drive Joint").then(|| quiet_picture(world)),
    };
    let views = &mut world.assembly.joint_views;
    views.entry(window.to_owned()).or_default().push(view);
}

/// The window opens above the model, thus the user moves it before looking at the model.
fn uncover_model(world: &mut BddWorld) {
    let shell = world.shell.os_window.as_ref();
    let [left, top, width, height] = shell.expect("a live window").bounds;
    uncover(world, [left + width * 11 / 20, top + height / 2]);
    super::invalidate_a11y_cache();
}

fn remembered<'a>(world: &'a BddWorld, window: &str) -> &'a [JointView] {
    let views = world.assembly.joint_views.get(window);
    views.unwrap_or_else(|| panic!("{window}: expected that the scenario opened it before"))
}

/// The accepted placements are those from before the first use of `window` in the scenario.
pub(super) fn assert_original_places(world: &BddWorld, window: &str) {
    assert_places(world, window, &remembered(world, window)[0].poses, false);
}

/// The accepted placements are different from those at the start of `window`, or equal to them.
pub(super) fn assert_moved(world: &BddWorld, window: &str, expected: bool) {
    let last = remembered(world, window).last();
    let before = &last.expect("one view for each use").poses;
    assert_places(world, window, before, expected);
}

fn assert_places(world: &BddWorld, window: &str, before: &[[f64; 16]], expected: bool) {
    let has_moved = |now: &Vec<[f64; 16]>| {
        let mut cells = before.iter().flatten().zip(now.iter().flatten());
        now.len() != before.len() || cells.any(|(a, b)| (a - b).abs() > SAME_PLACE)
    };
    let found = wait_for(PATIENCE, || {
        (has_moved(&poses(world)) == expected).then_some(())
    });
    assert!(
        found.is_some(),
        "components since {window} opened: expected moved {expected}, got {:?} from {before:?}",
        poses(world)
    );
}

/// The picture without the color that the pointer gives to a component.
fn quiet_picture(world: &mut BddWorld) -> RgbaImage {
    let free = free_place(world);
    world.hover_at(free).expect("move the pointer away");
    // The camera can still move to its new place, thus the picture is ready when it does not change.
    let picture = || capture_framebuffer(world);
    settled(picture, |now, last| now.pixels == last.pixels)
        .unwrap_or_else(|last| panic!("view of {} bytes: expected no motion", last.pixels.len()))
}

/// Read again until `QUIET_READS` reads in sequence are the same; the last value when they never are.
fn settled<T>(mut read: impl FnMut() -> T, same: impl Fn(&T, &T) -> bool) -> Result<T, T> {
    let mut last = read();
    let mut equal = 0;
    let quiet = wait_for(PATIENCE, || {
        let now = read();
        equal = if same(&now, &last) { equal + 1 } else { 0 };
        last = now;
        (equal >= QUIET_READS).then_some(())
    });
    match quiet {
        Some(()) => Ok(last),
        None => Err(last),
    }
}

/// The view shows the components at other places than when Drive opened, or at the same ones.
pub(super) fn assert_driven(world: &mut BddWorld, expected: bool) {
    let last = remembered(world, "Drive Joint").last().cloned();
    let before = last.and_then(|view| view.picture);
    let before = before.expect("a picture of the view from the start of Drive");
    let mut count = 0;
    let settled = wait_for(Duration::from_secs(4), || {
        let now = quiet_picture(world);
        let is_other = |index: usize| !is_close(&before.pixels[index..], &now.pixels[index..]);
        count = view_pixels(world, &now, is_other).len();
        ((count > MOVED_PIXELS) == expected).then_some(())
    });
    assert!(
        settled.is_some(),
        "view since Drive opened: expected moved {expected}, got {count} different pixels"
    );
}

fn is_close(a: &[u8], b: &[u8]) -> bool {
    let mut channels = a.iter().zip(b).take(3);
    channels.all(|(a, b)| a.abs_diff(*b) < NEAR_COLOR)
}

/// The columns and the rows of the pixels that `is_wanted` accepts, in the view beside the browser,
/// the ribbon, the ViewCube, and the open window.
fn view_pixels(
    world: &BddWorld,
    picture: &RgbaImage,
    is_wanted: impl Fn(usize) -> bool,
) -> Vec<[u32; 2]> {
    let window = world.shell.os_window.as_ref();
    let [left, top, width, height] = window.expect("a live window").bounds;
    let area = [
        left + width / 4,
        top + height / 5,
        width / 2,
        height * 7 / 10,
    ];
    let [columns, rows] = picture_area(world, picture, area);
    let nodes = world.query_widgets().expect("accessible widgets");
    let title = world.assembly.active_dialog.as_deref().unwrap_or_default();
    let dialog = dialog_bounds(&nodes, title);
    let hidden = dialog.map(|bounds| picture_area(world, picture, bounds));
    let is_hidden = |column: u32, row: u32| {
        let hidden = hidden.as_ref();
        hidden.is_some_and(|[columns, rows]| columns.contains(&column) && rows.contains(&row))
    };
    let mut found = Vec::new();
    for row in rows {
        let wanted = columns.clone().filter(|column| {
            let index = 4 * (row * picture.width + column) as usize;
            !is_hidden(*column, row) && is_wanted(index)
        });
        found.extend(wanted.map(|column| [column, row]));
    }
    found
}

fn colored_pixels(world: &mut BddWorld, color: [u8; 3]) -> Vec<[u32; 2]> {
    let picture = capture_framebuffer(world);
    let has_color = |index: usize| is_close(&picture.pixels[index..], &color);
    view_pixels(world, &picture, has_color)
}

/// The view shows lines of this color, or none.
pub(super) fn assert_view_has(world: &mut BddWorld, color: [u8; 3], expected: bool) {
    let mut count = 0;
    let settled = wait_for(Duration::from_secs(4), || {
        count = colored_pixels(world, color).len();
        ((count > 0) == expected).then_some(())
    });
    assert!(
        settled.is_some(),
        "view: expected color {color:?} is {expected}, got {count} pixels"
    );
}

pub(super) fn assert_preview(world: &mut BddWorld, expected: bool) {
    assert_view_has(world, PREVIEW, expected);
}

/// The left, right, top, and bottom border of the preview.
fn borders(pixels: &[[u32; 2]]) -> Option<[u32; 4]> {
    let first = pixels.first()?;
    let start = [first[0], first[0], first[1], first[1]];
    Some(pixels.iter().fold(start, |ends, [column, row]| {
        [
            ends[0].min(*column),
            ends[1].max(*column),
            ends[2].min(*row),
            ends[3].max(*row),
        ]
    }))
}

fn is_same_place(a: Option<[u32; 4]>, b: Option<[u32; 4]>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => a.iter().zip(b).all(|(a, b)| a.abs_diff(b) < SAME_BORDER),
        (a, b) => a.is_none() && b.is_none(),
    }
}

/// The borders of the preview after its animation came to its end.
fn settled_preview(world: &mut BddWorld) -> Option<[u32; 4]> {
    let place = || borders(&colored_pixels(world, PREVIEW));
    settled(place, |now, last| now == last)
        .unwrap_or_else(|last| panic!("preview: expected a place without motion, got {last:?}"))
}

/// Keep the place of the preview before the scenario changes it.
pub(super) fn mark_preview(world: &mut BddWorld) {
    let mark = settled_preview(world);
    world.assembly.preview_marks.push(mark);
}

/// The preview has another place than before the last change; `goes_back` tells that it is the
/// place before the change before that one.
pub(super) fn assert_preview_changed(world: &mut BddWorld, goes_back: bool) {
    let now = settled_preview(world);
    let marks = &world.assembly.preview_marks;
    let last = marks.last().copied().flatten();
    // Without a motion there is no preview; the place before the first change can be such a one.
    assert!(
        goes_back || now.is_some(),
        "expected a preview in the view, got none"
    );
    assert!(
        !is_same_place(now, last),
        "preview: expected another place than {last:?}, got {now:?}"
    );
    if goes_back {
        let first = marks.iter().rev().nth(1).copied().flatten();
        assert!(
            is_same_place(now, first),
            "preview: expected the place {first:?}, got {now:?}"
        );
    }
}

/// The view shows `text` as the value of a motion in the color of the motion.
pub(super) fn assert_annotation(world: &mut BddWorld, text: &str, color: [u8; 3]) {
    let window = world.shell.os_window.as_ref();
    let view = window.map(|window| window.bounds);
    let shown = wait_for(PATIENCE, || {
        let nodes = world.query_widgets().ok()?;
        let mut labels = nodes.iter().filter(|node| node.role == "label");
        labels.find(|node| {
            let is_in_view = |place| point_inside_bounds(place, view);
            node.name == text && node.center().is_some_and(is_in_view)
        })?;
        Some(())
    });
    assert!(
        shown.is_some(),
        "view: expected the value {text:?} at the joint"
    );
    assert_view_has(world, color, true);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_borders_hold_all_pixels() {
        assert_eq!(borders(&[]), None);
        assert_eq!(borders(&[[5, 9], [2, 11], [7, 3]]), Some([2, 7, 3, 11]));
    }

    #[test]
    fn a_preview_that_goes_away_is_not_at_the_same_place() {
        let at = Some([2, 7, 3, 11]);
        assert!(is_same_place(at, Some([3, 7, 3, 10])));
        assert!(!is_same_place(at, Some([9, 14, 3, 11])));
        assert!(!is_same_place(at, None));
    }
}
