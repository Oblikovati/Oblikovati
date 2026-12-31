// SPDX-License-Identifier: GPL-2.0-only
//! A free place for a right click, whose menu covers as little of the sketch as possible (#4430).

use crate::steps::camera_view::Pixel;
use crate::steps::sketch::pick::shapes::{ScreenSketch, Segment, along, distance, part_of};
use crate::steps::sketch::splines_ellipse_group::ellipse_pick::is_covered;

/// The center of the directions of the menu is at the pointer, and its rows are below. These are the
/// distances from the pointer to the left or the right side, and to the top of the menu.
const MENU: [f64; 2] = [235.0, 74.0];

/// The item of a menu decides how many rows it has.
#[derive(Clone, Copy, Debug)]
pub enum MenuRows {
    /// A relation or a dimension.
    OfMark,
    /// A curve, also when the click is on a free place and the curve is selected.
    OfCurve,
}

impl MenuRows {
    /// The distance from the pointer to the bottom of the longest menu of this item.
    fn below(self) -> f64 {
        match self {
            Self::OfMark => 355.0,
            Self::OfCurve => 440.0,
        }
    }
}

/// A right click this near to a curve is on the curve.
const FREE_PIXELS: f64 = 28.0;
/// The parts of a curve that tell how much of it the menu covers.
const SAMPLES: u32 = 12;

impl ScreenSketch {
    /// The free place of the net whose menu covers the fewest complete curves, and then the fewest
    /// parts of curves. Without a free place it is the usual empty place.
    ///
    /// # Example
    /// `shapes.menu_place(view.window(), &labels, &windows)`
    pub fn menu_place(&self, window: [f64; 4], taken: &[Pixel], blocked: &[[i16; 4]]) -> Pixel {
        let covered = |at: &Pixel| self.hidden_by_menu((window, MenuRows::OfCurve), *at);
        let is_blocked = |at: &Pixel| is_covered(blocked, at.map(|part| part.round() as i16));
        let free = |at: &Pixel| self.clearance(*at, taken) >= FREE_PIXELS && !is_blocked(at);
        let places = Self::net(window).chain(left_places(window)).filter(free);
        let best = places.min_by_key(covered);
        best.unwrap_or_else(|| self.empty_place(window, taken))
    }

    /// The number of curves that the user cannot see at all while the menu of a click at `at` is
    /// open, and the number of their hidden parts. A part outside of the view is also hidden.
    ///
    /// # Example
    /// `shapes.hidden_by_menu((view.window(), MenuRows::OfCurve), [700.0, 300.0]) == (0, 0)`
    pub fn hidden_by_menu(&self, menu: ([f64; 4], MenuRows), at: Pixel) -> (usize, usize) {
        let curves = self.curve_samples();
        let hidden = curves.iter().map(|parts| {
            let hidden = parts.iter().filter(|part| is_hidden(at, menu, **part));
            (hidden.count(), parts.len())
        });
        let hidden: Vec<_> = hidden.collect();
        let complete = hidden.iter().filter(|(some, all)| some == all).count();
        (complete, hidden.iter().map(|(some, _)| some).sum())
    }

    fn curve_samples(&self) -> Vec<Vec<Pixel>> {
        let parts = || (0..=SAMPLES).map(|step| f64::from(step) / f64::from(SAMPLES));
        // The end of a line is also the end of its neighbor, thus a visible end proves nothing.
        let inner = || parts().map(|part| 0.04 + 0.92 * part);
        let on_line = |line: &Segment| inner().map(|part| part_of(*line, part)).collect::<Vec<_>>();
        let around = |[center, edge]: &Segment| {
            let radius = distance(*center, *edge);
            let turn = |part: f64| along(*center, part * std::f64::consts::TAU, radius);
            parts().map(turn).collect::<Vec<_>>()
        };
        let lines = self.lines.iter().map(on_line);
        let arcs = self.arcs.iter().map(|[_, middle]| vec![*middle]);
        let round = self.circles.iter().map(around);
        let bends = self.bends.iter().filter(|row| !row.is_empty()).cloned();
        lines.chain(round).chain(arcs).chain(bends).collect()
    }
}

/// The free part of the window at the left of the usual net. A menu there is beside a sketch in the
/// middle of the free part.
fn left_places([left, top, width, height]: [f64; 4]) -> impl Iterator<Item = Pixel> {
    let rows = (0..9).map(move |row| top + height * (0.35 + 0.05 * f64::from(row)));
    rows.flat_map(move |y| [0.42, 0.46].map(|part| [left + width * part, y]))
}

/// No picture shows the place `part` while the menu of a click at `at` is open.
pub fn is_hidden(at: Pixel, (window, rows): ([f64; 4], MenuRows), part: Pixel) -> bool {
    !is_in_view(window, part) || covers(at, (window[1] + window[3], rows), part)
}

/// The parts of the window at the left and at the top that the browser and the ribbon take.
const PANELS: Pixel = [0.25, 0.22];

/// The place is in the view, which is the window `[left, top, width, height]` without its panels.
///
/// # Example
/// `is_in_view([0.0, 0.0, 1600.0, 1000.0], [800.0, 500.0])`
pub fn is_in_view([left, top, width, height]: [f64; 4], [x, y]: Pixel) -> bool {
    let start = [left + PANELS[0] * width, top + PANELS[1] * height];
    (start[0]..=left + width).contains(&x) && (start[1]..=top + height).contains(&y)
}

fn covers([x, y]: Pixel, (bottom, rows): (f64, MenuRows), [across, down]: Pixel) -> bool {
    let height = MENU[1] + rows.below();
    let top = (y - MENU[1]).min(bottom - height);
    (across - x).abs() <= MENU[0] && (top..=top + height).contains(&down)
}

#[cfg(test)]
mod tests {
    use super::{MenuRows::OfCurve, ScreenSketch, covers, is_hidden};

    /// Scenario "Right-click a planar circle while a separate Parallel relation is selected": the
    /// menu of the circle must not hide the rectangle below it.
    #[test]
    fn a_curve_below_the_menu_is_hidden_until_the_view_is_closer() {
        let window = [0.0, 0.0, 1600.0, 1000.0];
        let line_at = |y: f64| ScreenSketch {
            lines: vec![[[600.0, y], [700.0, y]]],
            ..ScreenSketch::default()
        };
        assert_eq!(
            line_at(500.0)
                .hidden_by_menu((window, OfCurve), [650.0, 200.0])
                .0,
            1
        );
        assert_eq!(
            line_at(700.0).hidden_by_menu((window, OfCurve), [650.0, 200.0]),
            (0, 0)
        );
        assert_eq!(
            line_at(1200.0)
                .hidden_by_menu((window, OfCurve), [650.0, 200.0])
                .0,
            1
        );
        assert!(is_hidden([650.0, 200.0], (window, OfCurve), [-5.0, 900.0]));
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
        let place = shapes.menu_place([0.0, 0.0, 1600.0, 1000.0], &[], &[]);
        assert!(shapes.clearance(place, &[]) >= 28.0, "{place:?}");
        let hidden = corners
            .iter()
            .filter(|corner| covers(place, (1000.0, OfCurve), **corner));
        assert_eq!(hidden.count(), 0, "{place:?}");
    }

    #[test]
    fn a_right_click_is_not_on_the_window_of_a_tool() {
        let (shapes, window) = (ScreenSketch::default(), [0.0, 0.0, 1600.0, 1000.0]);
        let first = shapes.menu_place(window, &[], &[]);
        let [left, top] = first.map(|part| part as i16 - 40);
        let beside = shapes.menu_place(window, &[], &[[left, top, 80, 80]]);
        assert!(first != beside, "{beside:?} is on the window");
    }
}
