// SPDX-License-Identifier: GPL-2.0-only
//! A click on a row of the "Select Other" list, when the list is at rest (#4430).
//!
//! The window of the cue becomes the window of the list. For one frame it has the old size, and then
//! for one frame the old place. A click in these frames misses the row.

use crate::{a11y::A11yNode, wait::wait_for, world::BddWorld};
use std::time::Duration;

const LIST: &str = "Select Other";
const LIST_TIME: Duration = Duration::from_secs(5);

/// Click the item number `nth` of the kind `kind`; the first one is 0.
///
/// # Example
/// `list_row::choose_candidate(world, "Curve", 1)`
pub(in crate::steps::sketch3d) fn choose_candidate(world: &mut BddWorld, kind: &str, nth: usize) {
    let what = format!("{kind:?} number {nth}");
    choose(world, &what, |rows| {
        let mut of_kind = rows.iter().filter(|row| {
            let numbered = row.name.split_once(". ");
            numbered.is_some_and(|(_, item)| item.starts_with(kind))
        });
        of_kind.nth(nth)
    });
}

/// Click the row whose name starts with `start`.
///
/// # Example
/// `list_row::choose_row(world, "3. Curve")`
pub(in crate::steps::sketch3d) fn choose_row(world: &mut BddWorld, start: &str) {
    choose(world, start, |rows| {
        rows.iter().find(|row| row.name.starts_with(start))
    });
}

fn choose(world: &mut BddWorld, what: &str, find: impl Fn(&[A11yNode]) -> Option<&A11yNode>) {
    let row = wait_for(LIST_TIME, || {
        let nodes = world.query_widgets().ok()?;
        let list = nodes.iter().position(|node| node.name == LIST)?;
        let row = find(&nodes[list..])?;
        is_inside(row.bounds?, nodes[list].bounds?).then(|| row.name.clone())
    });
    let row = row.unwrap_or_else(|| panic!("{LIST:?}: expected the row {what} in the list"));
    // The click waits until the row with this full name does not move.
    let clicked = world.click_widget(&row);
    clicked.unwrap_or_else(|cause| panic!("choose {row:?}: {cause}"));
}

/// Whether the inner `[x, y, width, height]` is fully in the outer one.
fn is_inside(inner: [i16; 4], outer: [i16; 4]) -> bool {
    (0..2).all(|axis| {
        let end = |bounds: [i16; 4]| i32::from(bounds[axis]) + i32::from(bounds[axis + 2]);
        inner[axis] >= outer[axis] && end(inner) <= end(outer)
    })
}

#[cfg(test)]
mod tests {
    use super::is_inside;

    #[test]
    fn a_row_below_the_old_window_is_not_in_the_list() {
        let row = [10, 60, 80, 18];
        assert!(!is_inside(row, [5, 20, 100, 30]), "the size of the cue");
        assert!(is_inside(row, [5, 20, 100, 90]), "the size of the list");
    }
}
