// SPDX-License-Identifier: GPL-2.0-only
//! What the view shows for a chosen row: colored edges, a blue plane, or a blue axis.

use crate::{
    a11y::A11yNode,
    steps::{
        drawing::frame_probe::pictures_at,
        shell::live_controls::{eventually, nodes},
    },
    world::BddWorld,
};
pub(crate) use oblikovati_bdd_core::steps::shell::browser_tree::view_colors::PROBES;

const ENOUGH: usize = 12;
/// A chosen plane or axis goes across the view. The points of a sketch have fewer blue probes.
const ACROSS: usize = 100;

/// The part of the view around the model, away from the view cube and the navigation bar.
fn model_area(world: &BddWorld) -> [i16; 4] {
    let [x, y] = crate::steps::part::part_viewport_center(world);
    [x - 330, y - 230, 660, 460]
}

fn count(world: &mut BddWorld, is_marked: fn(&[u8; 3]) -> bool) -> usize {
    let area = model_area(world);
    let picture = pictures_at(world, &[area], PROBES).remove(0);
    picture.iter().filter(|it| is_marked(it)).count()
}

fn expect(
    world: &mut BddWorld,
    (what, least): (&str, usize),
    is_marked: fn(&[u8; 3]) -> bool,
    shown: bool,
) {
    eventually(what, || {
        let found = count(world, is_marked);
        let message = || format!("expected shown = {shown}, got {found} colored points");
        ((found >= least) == shown)
            .then_some(())
            .ok_or_else(message)
    });
}

/// The edges of a chosen feature or body have the selection color.
pub(super) fn expect_edges(world: &mut BddWorld, shown: bool) {
    let is_edge = |[red, green, blue]: &[u8; 3]| {
        *green > red.saturating_add(60) && *blue > red.saturating_add(60)
    };
    expect(world, ("colored edges", ENOUGH), is_edge, shown);
}

/// The view shows a surface or a line in the selection color for a plane or an axis of the origin.
/// The selection color of the default scheme is teal, and a surface lets the background through.
pub(super) fn expect_blue(world: &mut BddWorld, shown: bool) {
    expect(world, ("blue origin item", ACROSS), is_origin_mark, shown);
}

/// The green lines of a sketch have some blue too, but much less than green (#4405).
fn is_origin_mark([red, green, blue]: &[u8; 3]) -> bool {
    *blue > red.saturating_add(40) && *green <= blue.saturating_add(40)
}

/// The view shows a model or a sketch and not only its background.
pub(super) fn expect_drawn(world: &mut BddWorld) {
    let area = model_area(world);
    eventually("picture in the view", || {
        let picture = pictures_at(world, &[area], PROBES).remove(0);
        let colors: std::collections::BTreeSet<_> = picture.into_iter().collect();
        let message = || format!("expected more than one color, got {colors:?}");
        (colors.len() > 2).then_some(()).ok_or_else(message)
    });
}

/// The points of a place where the rule is true.
fn marked(world: &mut BddWorld, place: [i16; 4], is_marked: fn(&[u8; 3]) -> bool) -> usize {
    let picture = pictures_at(world, &[place], PROBES).remove(0);
    picture.iter().filter(|it| is_marked(it)).count()
}

/// A field that has no value shows its hint, thus its place has light points.
pub(super) fn expect_ink(world: &mut BddWorld, [x, y, width, height]: [i16; 4]) {
    let inside = [x + 4, y + 3, width - 8, height - 6];
    let ink = marked(world, inside, |it| it.iter().all(|part| *part > 130));
    assert!(ink >= ENOUGH, "hint: expected light points, got {ink}");
}

/// Each row with the query has the yellow mark of the search below its text.
pub(super) fn expect_matches(world: &mut BddWorld, query: &str) {
    let query = query.to_lowercase();
    let mut rows = nodes(world);
    rows.retain(|it| it.role == "tree item" && it.name.to_lowercase().contains(&query));
    assert!(!rows.is_empty(), "expected a row with {query:?}, got none");
    for row in rows {
        let place = row.bounds.expect("a row on the screen");
        let is_yellow = |[red, green, blue]: &[u8; 3]| {
            *red > blue.saturating_add(50) && *green > blue.saturating_add(30)
        };
        let found = marked(world, place, is_yellow);
        assert!(
            found >= ENOUGH,
            "{row:?}: expected a mark, got {found} points"
        );
    }
}

/// The row that had the keyboard keeps a line around it, but it is not chosen.
pub(super) fn expect_outline(world: &mut BddWorld, name: &str) {
    super::tree::expect_chosen(world, name, false);
    let row = super::tree::row(world, name).bounds;
    let [x, y, width, height] = row.expect("a row on the screen");
    let around = [x - 1, y - 1, width + 2, height + 2];
    // The accent color of the theme is purple.
    let is_line = |[red, green, blue]: &[u8; 3]| {
        *blue > red.saturating_add(60) && *blue > green.saturating_add(60)
    };
    let found = marked(world, around, is_line);
    assert!(
        found >= ENOUGH,
        "{name}: expected a line, got {found} points"
    );
}

/// The lightest point of the text in each of two rows.
pub(super) fn brightest_text(world: &mut BddWorld, rows: [&A11yNode; 2]) -> [u32; 2] {
    let places = rows.map(|it| it.bounds.expect("a row on the screen"));
    let pictures = pictures_at(world, &places, PROBES);
    let light = |it: &[u8; 3]| it.iter().map(|part| u32::from(*part)).sum::<u32>() / 3;
    let brightest = |it: &Vec<[u8; 3]>| it.iter().map(light).max().unwrap_or_default();
    [0, 1].map(|index| brightest(&pictures[index]))
}

#[cfg(test)]
mod tests {
    use super::is_origin_mark;

    #[test]
    fn a_green_line_of_a_sketch_is_no_plane_or_axis() {
        assert!(is_origin_mark(&[26, 77, 72]), "a plane on the background");
        assert!(is_origin_mark(&[64, 140, 255]), "an axis");
        assert!(!is_origin_mark(&[61, 217, 102]), "a line of a sketch");
        assert!(!is_origin_mark(&[28, 30, 38]), "the background");
    }
}
