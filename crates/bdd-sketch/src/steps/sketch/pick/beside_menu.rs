// SPDX-License-Identifier: GPL-2.0-only
//! A view in which the menu of a right click leaves a part of each curve free (#4430).

use super::{Target, look_above_menu, look_at_curves_by, places_on, screen_sketch};
use crate::world::BddWorld;
use oblikovati_bdd_core::steps::sketch::{menu_covers, pick::menu_room::is_in_view};

/// The parts of the usual distance that a user tries until no complete curve is below the menu, and
/// the places of the sketch beside the middle of the view.
const DISTANCES: [f64; 6] = [1.0, 0.8, 0.65, 0.5, 0.4, 0.33];
const TO_SIDE: [f64; 3] = [0.0, 0.35, -0.35];
const TO_TOP: [f64; 5] = [0.0, 0.35, -0.35, 0.7, -0.7];

type CloserView = (f64, [f64; 2]);

fn closer_views() -> impl Iterator<Item = CloserView> {
    let places = || TO_SIDE.iter().flat_map(|x| TO_TOP.map(|y| [*x, y]));
    let views = DISTANCES.into_iter();
    views.flat_map(move |part| places().map(move |beside| (part, beside)))
}

/// Look at the sketch so that `hidden`, the number of curves without a visible part, is zero, or as
/// small as possible.
///
/// # Example
/// `pick::look_beside_its_menu(world, |_| 0)`
pub(in crate::steps::sketch) fn look_beside_its_menu(
    world: &BddWorld,
    hidden: impl Fn(&BddWorld) -> usize,
) {
    look_above_menu(world);
    let mut fewest = hidden(world);
    let mut best = None;
    for view in closer_views() {
        if fewest == 0 {
            return;
        }
        look_at_curves_by(world, view.0, view.1);
        let count = hidden(world);
        if count < fewest {
            (fewest, best) = (count, Some(view));
        }
    }
    match best {
        Some((part, beside)) => look_at_curves_by(world, part, beside),
        None => look_above_menu(world),
    }
}

/// The distances and the places at the side of an open menu, which is wider than the usual sketch.
const PAST_DISTANCES: [f64; 3] = [1.0, 1.5, 2.0];
const PAST_MENU: [[f64; 2]; 4] = [[0.9, 0.0], [-0.9, 0.0], [0.0, 0.9], [0.0, -0.9]];

/// Move the view while the menu stays open, until a part of each of `targets` is beside the menu. The
/// menu of a mark can be higher than the free part of the view beside its curves.
///
/// # Example
/// `pick::look_past_open_menu(world, &[Target::CirclePerimeter])`
pub(in crate::steps::sketch) fn look_past_open_menu(world: &BddWorld, targets: &[Target]) {
    let is_seen = |target: &Target| {
        let window = screen_sketch(world).1.window();
        let mut places = places_on(world, *target).into_iter();
        places.any(|at| is_in_view(window, at.map(f64::from)) && !menu_covers(world, at))
    };
    let views = PAST_DISTANCES.into_iter();
    let mut views = views.flat_map(|part| PAST_MENU.map(|beside| (part, beside)));
    while !targets.iter().all(is_seen) {
        let Some((part, beside)) = views.next() else {
            return;
        };
        look_at_curves_by(world, part, beside);
    }
}

#[cfg(test)]
mod tests {
    use super::closer_views;

    #[test]
    fn the_first_view_is_the_farthest_one_with_the_sketch_in_the_middle() {
        assert_eq!(closer_views().next(), Some((1.0, [0.0, 0.0])));
        assert_eq!(closer_views().count(), 90);
    }
}
