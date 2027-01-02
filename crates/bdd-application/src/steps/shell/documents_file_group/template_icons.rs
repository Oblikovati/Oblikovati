// SPDX-License-Identifier: GPL-2.0-only
//! The size of the icons in the template gallery, measured in the picture of the window (#4429).

use super::ops;
use crate::{
    a11y::A11yNode,
    steps::{
        drawing::frame_probe::pictures_at,
        shell::live_controls::{eventually, nodes},
    },
    world::BddWorld,
};
use cucumber::{then, when};
use std::collections::BTreeMap;

/// The gallery scrolls, thus a tile of one of these types is on the screen in each view.
const TYPES: [&str; 2] = [".oad", ".opd"];
const ICON: &str = "template icon";
/// A color that is farther than this from the background is a part of the icon or of the text.
const INK: u16 = 60;

/// The height of the icon in the first tile on the screen. The icon is the tallest connected
/// shape, because the letters of the name are smaller.
fn icon_height(world: &mut BddWorld) -> Result<i16, String> {
    // A new layout of the gallery has no place for a tile in its first frame.
    let place = tile_place(world)?;
    let side = usize::from(place[2].max(place[3]).unsigned_abs());
    let picture = pictures_at(world, &[place], side).remove(0);
    let rows = tallest_shape(&ink(&picture), side);
    Ok((rows * usize::from(place[3].unsigned_abs()) / side) as i16)
}

fn tile_place(world: &BddWorld) -> Result<[i16; 4], String> {
    let is_tile = |node: &A11yNode| TYPES.iter().any(|end| node.name.ends_with(end));
    let mut tiles = nodes(world);
    tiles.retain(|node| node.role == "check box" && is_tile(node));
    let place = tiles.iter().find_map(|tile| tile.bounds);
    place.ok_or_else(|| format!("tile of {TYPES:?}: expected one in view, got {tiles:?}"))
}

/// The places that do not have the most frequent color.
fn ink(picture: &[[u8; 3]]) -> Vec<bool> {
    let mut counts = BTreeMap::new();
    for color in picture {
        *counts.entry(*color).or_insert(0_usize) += 1;
    }
    let (paper, _) = counts.into_iter().max_by_key(|it| it.1).expect("a picture");
    let apart = |it: &[u8; 3]| (0..3).map(|at| u16::from(it[at].abs_diff(paper[at]))).sum();
    picture.iter().map(|it| INK < apart(it)).collect()
}

/// The number of rows of the tallest connected shape in a square picture.
fn tallest_shape(ink: &[bool], side: usize) -> usize {
    let mut is_open = ink.to_vec();
    let heights = (0..ink.len()).map(|start| shape_height(&mut is_open, side, start));
    heights.max().unwrap_or_default()
}

/// Remove the shape at `start` from the open places, and give its number of rows.
fn shape_height(is_open: &mut [bool], side: usize, start: usize) -> usize {
    let mut ends: Option<[usize; 2]> = None;
    let mut waiting = vec![start];
    while let Some(place) = waiting.pop() {
        if !std::mem::take(&mut is_open[place]) {
            continue;
        }
        let row = place / side;
        let [top, bottom] = ends.unwrap_or([row; 2]);
        ends = Some([top.min(row), bottom.max(row)]);
        waiting.extend(neighbors(place, side));
    }
    ends.map_or(0, |[top, bottom]| bottom - top + 1)
}

fn neighbors(place: usize, side: usize) -> impl Iterator<Item = usize> {
    let (row, column) = (place / side, place % side);
    let around = move |at: usize| at.saturating_sub(1)..(at + 2).min(side);
    around(row).flat_map(move |row| around(column).map(move |column| row * side + column))
}

/// Change the size, and keep the size from before for the check.
fn choose_size(world: &mut BddWorld, size: &str) {
    ops::ensure_template_chooser_open(world);
    let before = eventually("template icon", || icon_height(world));
    let kept = [0, 0, 0, before];
    world.shell.places_before.insert(ICON.into(), kept);
    ops::choose_template_display(world, size);
}

/// Wait until the icon has a share of its size from before, in percent.
fn await_share(world: &mut BddWorld, shares: std::ops::RangeInclusive<i32>) {
    let [.., before] = world.shell.places_before[ICON];
    eventually("size of the template icon", || {
        let now = icon_height(world)?;
        let share = 100 * i32::from(now) / i32::from(before.max(1));
        let message = || format!("expected {shares:?} percent of {before}, got {now}");
        shares.contains(&share).then_some(()).ok_or_else(message)
    });
}

#[when("I choose Extra large icons in the template display menu")]
#[when("the user chooses Extra large icons in the template display menu")]
fn choose_extra_large(world: &mut BddWorld) {
    choose_size(world, "Extra Large Icons");
}

#[then("the template gallery displays extra-large tiles")]
fn icons_are_larger(world: &mut BddWorld) {
    await_share(world, 120..=400);
}

#[when("I choose Small icons in the template display menu")]
#[when("the user chooses Small icons in the template display menu")]
fn choose_small(world: &mut BddWorld) {
    choose_size(world, "Small Icons");
}

#[then("the template gallery displays small icons")]
fn icons_are_smaller(world: &mut BddWorld) {
    await_share(world, 10..=60);
}

#[when("I choose Medium icons in the template display menu")]
#[when("the user chooses Medium icons in the template display menu")]
fn choose_medium(world: &mut BddWorld) {
    ops::ensure_template_chooser_open(world);
    // The table of the details has no tile, and no check of a size follows there.
    if icon_height(world).is_ok() {
        return choose_size(world, "Medium Icons");
    }
    ops::choose_template_display(world, "Medium Icons");
}

/// The view before had the small icons or the list.
#[then("the template gallery displays medium-sized icons")]
#[then("the gallery displays medium-sized template icons")]
fn icons_are_medium(world: &mut BddWorld) {
    await_share(world, 130..=300);
}

#[cfg(test)]
mod tests {
    use super::{ink, tallest_shape};

    #[test]
    fn the_tallest_shape_is_the_icon_and_not_a_letter() {
        let rows = ["......", ".##...", ".#.#..", "..##..", "......", "#..#.#"];
        let marks = rows.concat();
        let color = |mark| if mark == '#' { [200; 3] } else { [30; 3] };
        let picture: Vec<_> = marks.chars().map(color).collect();
        assert_eq!(tallest_shape(&ink(&picture), 6), 3);
        assert_eq!(tallest_shape(&ink(&[[30; 3]; 36]), 6), 0);
    }
}
