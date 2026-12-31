// SPDX-License-Identifier: GPL-2.0-only
//! A free place for a right click, whose menu covers as little of the sketch as possible (#4430).

use crate::steps::camera_view::Pixel;
use crate::steps::sketch::pick::shapes::{ScreenSketch, Segment, along, distance, part_of};

/// The center of the directions of the menu is at the pointer, and its rows are below. These are the
/// distances from the pointer to the left, the top, the right, and the bottom of the menu.
const MENU: [f64; 4] = [230.0, 60.0, 230.0, 340.0];
/// The menu stays in the window, thus it moves up near the bottom.
const MENU_HEIGHT: f64 = MENU[1] + MENU[3];
/// A right click this near to a curve is on the curve.
const FREE_PIXELS: f64 = 28.0;
/// The parts of a curve that tell how much of it the menu covers.
const SAMPLES: u32 = 12;

impl ScreenSketch {
    /// The free place of the net whose menu covers the fewest complete curves, and then the fewest
    /// parts of curves. Without a free place it is the usual empty place.
    ///
    /// # Example
    /// `shapes.menu_place(view.window(), &labels)`
    pub fn menu_place(&self, window: [f64; 4], taken: &[Pixel]) -> Pixel {
        let covered = |at: &Pixel| self.hidden_by_menu(window, *at);
        let free = |at: &Pixel| self.clearance(*at, taken) >= FREE_PIXELS;
        let places = Self::net(window).filter(free);
        let best = places.min_by_key(covered);
        best.unwrap_or_else(|| self.empty_place(window, taken))
    }

    /// The number of curves that the user cannot see at all while the menu of a click at `at` is
    /// open, and the number of their hidden parts. A part outside of the window is also hidden.
    ///
    /// # Example
    /// `shapes.hidden_by_menu(view.window(), [700.0, 300.0]) == (0, 0)`
    pub fn hidden_by_menu(&self, window: [f64; 4], at: Pixel) -> (usize, usize) {
        let curves = self.curve_samples();
        let hidden = curves.iter().map(|parts| {
            let hidden = parts.iter().filter(|part| is_hidden(at, window, **part));
            (hidden.count(), parts.len())
        });
        let hidden: Vec<_> = hidden.collect();
        let complete = hidden.iter().filter(|(some, all)| some == all).count();
        (complete, hidden.iter().map(|(some, _)| some).sum())
    }

    fn curve_samples(&self) -> Vec<Vec<Pixel>> {
        let parts = || (0..=SAMPLES).map(|step| f64::from(step) / f64::from(SAMPLES));
        let on_line = |line: &Segment| parts().map(|part| part_of(*line, part)).collect::<Vec<_>>();
        let around = |[center, edge]: &Segment| {
            let radius = distance(*center, *edge);
            let turn = |part: f64| along(*center, part * std::f64::consts::TAU, radius);
            parts().map(turn).collect::<Vec<_>>()
        };
        let lines = self.lines.iter().map(on_line);
        let arcs = self.arcs.iter().map(|[_, middle]| vec![*middle]);
        let round = self.circles.iter().map(around);
        lines.chain(round).chain(arcs).collect()
    }
}

/// No picture shows the place `part` while the menu of a click at `at` is open.
pub fn is_hidden(at: Pixel, window: [f64; 4], part: Pixel) -> bool {
    !is_in_window(window, part) || covers(at, window[1] + window[3], part)
}

/// The place is in the window `[left, top, width, height]`.
fn is_in_window([left, top, width, height]: [f64; 4], [x, y]: Pixel) -> bool {
    (left..=left + width).contains(&x) && (top..=top + height).contains(&y)
}

fn covers([x, y]: Pixel, bottom: f64, [across, down]: Pixel) -> bool {
    let top = (y - MENU[1]).min(bottom - MENU_HEIGHT);
    let is_beside = across < x - MENU[0] || across > x + MENU[2];
    !is_beside && (top..=top + MENU_HEIGHT).contains(&down)
}

#[cfg(test)]
mod tests {
    use super::{ScreenSketch, covers, is_hidden};

    /// Scenario "Right-click a planar circle while a separate Parallel relation is selected": the
    /// menu of the circle must not hide the rectangle below it.
    #[test]
    fn a_curve_below_the_menu_is_hidden_until_the_view_is_closer() {
        let window = [0.0, 0.0, 1600.0, 1000.0];
        let line_at = |y: f64| ScreenSketch {
            lines: vec![[[600.0, y], [700.0, y]]],
            ..ScreenSketch::default()
        };
        assert_eq!(line_at(500.0).hidden_by_menu(window, [650.0, 200.0]).0, 1);
        assert_eq!(
            line_at(600.0).hidden_by_menu(window, [650.0, 200.0]),
            (0, 0)
        );
        assert_eq!(line_at(1200.0).hidden_by_menu(window, [650.0, 200.0]).0, 1);
        assert!(is_hidden([650.0, 200.0], window, [-5.0, 900.0]));
    }

    #[test]
    fn the_menu_opens_beside_the_rectangle_and_not_on_it() {
        let corners = [
            [700.0, 300.0],
            [950.0, 300.0],
            [950.0, 480.0],
            [700.0, 480.0],
        ];
        let side = |at: usize| [corners[at], corners[(at + 1) % 4]];
        let shapes = ScreenSketch {
            lines: (0..4).map(side).collect(),
            ..ScreenSketch::default()
        };
        let place = shapes.menu_place([0.0, 0.0, 1600.0, 1000.0], &[]);
        assert!(shapes.clearance(place, &[]) >= 28.0, "{place:?}");
        let hidden = corners
            .iter()
            .filter(|corner| covers(place, 1000.0, **corner));
        assert_eq!(hidden.count(), 0, "{place:?}");
    }
}
