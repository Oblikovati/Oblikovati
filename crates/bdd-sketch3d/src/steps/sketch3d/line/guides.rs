// SPDX-License-Identifier: GPL-2.0-only
//! The triad and the guides of the 3D Line command, read from the picture of the view (#4430).
//! The contract does not tell what the command draws, thus the steps compare pictures.

use crate::{
    steps::{drawing::frame_probe::capture_framebuffer, sketch3d::shared_live},
    wait::wait_for,
    world::BddWorld,
};
use std::time::Duration;

type Color = [u8; 3];

const PICTURE_TIME: Duration = Duration::from_secs(2);
/// The time between two pictures of a view that must not change.
const FRAMES: Duration = Duration::from_millis(150);
/// The compared part of the view is a square with this side, in pixels. It has the origin near its
/// left side, because the panel of the command covers the view at the left.
const SIDE: usize = 200;
const LEFT: usize = 30;
/// Two colors with a smaller difference in each channel look the same.
const SAME: u8 = 24;
/// Fewer changed pixels than this are not a visible change.
const VISIBLE: usize = 20;
/// A plane marker fills at least a square with this side, a line does not.
const FILLED: usize = 6;
/// The names of the kept pictures in the state of the scenario.
const WITHOUT: &str = "view before the command";
const INITIAL: &str = "view with the initial guides";
const BEFORE_KEY: &str = "view before the key";

/// Keep the view before the command starts.
///
/// # Example
/// `guides::note_without(world)`
pub(in crate::steps::sketch3d) fn note_without(world: &mut BddWorld) {
    note(world, WITHOUT);
}

/// Keep the view with the guides that a scenario starts with.
///
/// # Example
/// `guides::note_initial(world)`
pub(super) fn note_initial(world: &mut BddWorld) {
    note(world, INITIAL);
}

/// Keep the view before a key changes the guides.
///
/// # Example
/// `guides::note_before_key(world)`
pub(super) fn note_before_key(world: &mut BddWorld) {
    note(world, BEFORE_KEY);
}

/// The command draws lines around the origin that were not there before. The view is kept.
///
/// # Example
/// `guides::triad_is_drawn(world)`
pub(super) fn triad_is_drawn(world: &mut BddWorld) {
    settles(world, WITHOUT, "a triad", |changed| {
        count(changed) >= VISIBLE
    });
    note_initial(world);
}

/// The command draws filled areas around the origin that were not there before.
///
/// # Example
/// `guides::plane_markers_are_drawn(world)`
pub(super) fn plane_markers_are_drawn(world: &mut BddWorld) {
    settles(world, WITHOUT, "filled plane markers", has_filled_square);
}

/// The view had the triad while the command was active, and it is now as before the command.
///
/// # Example
/// `guides::are_away(world)`
pub(in crate::steps::sketch3d) fn are_away(world: &mut BddWorld) {
    let drawn = count(&differences(&kept(world, WITHOUT), &kept(world, INITIAL)));
    assert!(
        drawn >= VISIBLE,
        "triad: expected it during the command, got {drawn} drawn pixels"
    );
    settles(world, WITHOUT, "no triad", |changed| {
        count(changed) < VISIBLE
    });
}

/// The last key changed the guides.
///
/// # Example
/// `guides::have_changed(world)`
pub(super) fn have_changed(world: &mut BddWorld) {
    settles(world, BEFORE_KEY, "different guides", |changed| {
        count(changed) >= VISIBLE
    });
}

/// The guides look as they did at the start of the scenario.
///
/// # Example
/// `guides::are_initial(world)`
pub(super) fn are_initial(world: &mut BddWorld) {
    have_changed(world);
    settles(world, INITIAL, "the initial guides", |changed| {
        count(changed) < VISIBLE
    });
}

/// The last key gave an area the amber color, which it did not have before.
///
/// # Example
/// `guides::marker_is_amber(world)`
pub(super) fn marker_is_amber(world: &mut BddWorld) {
    let before = kept(world, BEFORE_KEY);
    let old = before.iter().filter(|color| is_amber(color)).count();
    let mut now = 0;
    let settled = wait_for(PICTURE_TIME, || {
        now = view(world).iter().filter(|color| is_amber(color)).count();
        (now >= old + FILLED * FILLED).then_some(())
    });
    assert!(
        settled.is_some(),
        "amber plane marker: {old} pixels before, got {now}"
    );
}

/// The Ortho guide lines are in the view or not. With them, more of the view is drawn than before
/// the last key.
///
/// # Example
/// `guides::lines_are_shown(world, true)`
pub(super) fn lines_are_shown(world: &mut BddWorld, shown: bool) {
    have_changed(world);
    let without = kept(world, WITHOUT);
    let before = count(&differences(&without, &kept(world, BEFORE_KEY)));
    let now = count(&differences(&without, &view(world)));
    assert_eq!(
        now > before,
        shown,
        "guide lines: {before} drawn pixels before, got {now}"
    );
}

/// The vertical axis through the origin has gaps.
///
/// # Example
/// `guides::vertical_axis_is_dashed(world)`
pub(super) fn vertical_axis_is_dashed(world: &mut BddWorld) {
    let changed = differences(&kept(world, WITHOUT), &view(world));
    let near = LEFT - 2..=LEFT + 2;
    let dashes = near.map(|column| dashes(&changed, column)).max();
    assert!(
        dashes >= Some(3),
        "vertical axis: expected dashes, got {dashes:?} parts"
    );
}

fn note(world: &mut BddWorld, name: &str) {
    let colors = still_view(world);
    let text = colors.iter().flatten().map(|part| format!("{part:02x}"));
    let text: String = text.collect();
    world.sketch.kv.insert(name.into(), text);
}

fn kept(world: &BddWorld, name: &str) -> Vec<Color> {
    let text = world.sketch.kv.get(name);
    let text = text.unwrap_or_else(|| panic!("{name}: expected a step that keeps it"));
    let digit = |sign: u8| (sign as char).to_digit(16).expect("a hexadecimal digit") as u8;
    let pairs = text.as_bytes().as_chunks::<2>().0;
    let parts: Vec<u8> = pairs
        .iter()
        .map(|[high, low]| digit(*high) * 16 + digit(*low))
        .collect();
    parts.as_chunks::<3>().0.to_vec()
}

fn settles(world: &mut BddWorld, name: &str, wanted: &str, fits: impl Fn(&[bool]) -> bool) {
    let old = kept(world, name);
    let mut changed = Vec::new();
    let settled = wait_for(PICTURE_TIME, || {
        changed = differences(&old, &view(world));
        fits(&changed).then_some(())
    });
    let found = count(&changed);
    assert!(
        settled.is_some(),
        "expected {wanted}, got {found} pixels unlike the {name}"
    );
}

/// The view when it does not change any more. A dialog that closes can stay for some frames.
fn still_view(world: &mut BddWorld) -> Vec<Color> {
    let mut last = view(world);
    let settled = wait_for(PICTURE_TIME, || {
        std::thread::sleep(FRAMES);
        let before = std::mem::replace(&mut last, view(world));
        (count(&differences(&before, &last)) == 0).then_some(())
    });
    assert!(settled.is_some(), "view: expected it without changes");
    last
}

/// The colors around the origin, row by row. The pointer is away from them.
fn view(world: &mut BddWorld) -> Vec<Color> {
    shared_live::hover_viewport_offset(world, 200, 220);
    let img = capture_framebuffer(world);
    let left = img.width as usize / 2 - LEFT;
    let top = img.height as usize / 2 - SIDE / 2;
    let places = (0..SIDE).flat_map(|row| (0..SIDE).map(move |column| [left + column, top + row]));
    let colors = places.map(|[x, y]| {
        let at = (y * img.width as usize + x) * 4;
        [0, 1, 2].map(|channel| img.pixels[at + channel])
    });
    colors.collect()
}

fn differences(old: &[Color], new: &[Color]) -> Vec<bool> {
    let differ = |(a, b): (&Color, &Color)| (0..3).any(|part| a[part].abs_diff(b[part]) > SAME);
    old.iter().zip(new).map(differ).collect()
}

fn count(changed: &[bool]) -> usize {
    changed.iter().filter(|is_changed| **is_changed).count()
}

fn has_filled_square(changed: &[bool]) -> bool {
    let last = SIDE - FILLED;
    let is_filled = |left: usize, top: usize| {
        (top..top + FILLED).all(|row| (left..left + FILLED).all(|x| changed[row * SIDE + x]))
    };
    (0..=last).any(|top| (0..=last).any(|left| is_filled(left, top)))
}

fn dashes(changed: &[bool], column: usize) -> usize {
    let drawn: Vec<bool> = (0..SIDE).map(|row| changed[row * SIDE + column]).collect();
    drawn.chunk_by(|a, b| a == b).filter(|part| part[0]).count()
}

fn is_amber([red, green, blue]: &Color) -> bool {
    *red > 170 && (100..=215).contains(green) && *blue < 110 && red > green
}

#[cfg(test)]
mod tests {
    use super::{SIDE, count, dashes, differences, has_filled_square, is_amber};

    fn drawn(is_drawn: impl Fn(usize, usize) -> bool) -> Vec<bool> {
        let places = (0..SIDE).flat_map(|row| (0..SIDE).map(move |column| (column, row)));
        places.map(|(column, row)| is_drawn(column, row)).collect()
    }

    #[test]
    fn a_line_is_not_a_plane_marker() {
        assert!(!has_filled_square(&drawn(|column, _| column < 3)));
        assert!(has_filled_square(&drawn(
            |column, row| column < 9 && row < 9
        )));
    }

    #[test]
    fn a_dashed_axis_has_more_than_one_part() {
        assert_eq!(dashes(&drawn(|_, _| true), 100), 1);
        assert_eq!(dashes(&drawn(|_, row| row % 20 < 10), 100), SIDE / 20);
    }

    #[test]
    fn a_small_difference_of_a_color_is_no_change() {
        let changed = differences(
            &[[10, 10, 10], [10, 10, 10]],
            &[[20, 10, 10], [200, 10, 10]],
        );
        assert_eq!((count(&changed), changed[1]), (1, true));
    }

    #[test]
    fn amber_is_between_red_and_yellow() {
        assert!(is_amber(&[255, 191, 0]));
        assert!(!is_amber(&[255, 0, 0]) && !is_amber(&[255, 255, 0]));
    }
}
