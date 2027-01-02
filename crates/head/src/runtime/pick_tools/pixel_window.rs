// SPDX-License-Identifier: GPL-2.0-only
//! Distances and boxes in pixels of the view (#4405).

pub(super) type Pixel = [i32; 2];

/// The box that the user drags. A drag to the left also takes what crosses its border.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct PixelWindow {
    low: Pixel,
    high: Pixel,
    crossing: bool,
}

impl PixelWindow {
    pub(super) fn of_drag(from: Pixel, to: Pixel) -> Self {
        Self {
            low: [from[0].min(to[0]), from[1].min(to[1])],
            high: [from[0].max(to[0]), from[1].max(to[1])],
            crossing: to[0] < from[0],
        }
    }

    pub(super) fn contains(&self, at: Pixel) -> bool {
        (0..2).all(|axis| (self.low[axis]..=self.high[axis]).contains(&at[axis]))
    }

    /// Whether the box takes an object with these lines. An object without a line is not in it.
    pub(super) fn takes(&self, lines: &[[Pixel; 2]]) -> bool {
        if self.crossing {
            return lines.iter().any(|line| self.touches(*line));
        }
        !lines.is_empty() && lines.iter().flatten().all(|at| self.contains(*at))
    }

    /// The part of the line between the two borders of each axis is not empty.
    fn touches(&self, [from, to]: [Pixel; 2]) -> bool {
        let mut part = [0.0_f64, 1.0];
        for axis in 0..2 {
            let start = f64::from(from[axis]);
            let step = f64::from(to[axis]) - start;
            let [low, high] = [self.low[axis], self.high[axis]].map(f64::from);
            if step == 0.0 {
                if start < low || start > high {
                    return false;
                }
                continue;
            }
            let ends = [(low - start) / step, (high - start) / step];
            part = [
                part[0].max(ends[0].min(ends[1])),
                part[1].min(ends[0].max(ends[1])),
            ];
        }
        part[0] <= part[1]
    }

    /// The common part with the box from `low` to `high`; `None` when there is none.
    pub(super) fn common(&self, [low, high]: [Pixel; 2]) -> Option<[Pixel; 2]> {
        let low = [0, 1].map(|axis| self.low[axis].max(low[axis]));
        let high = [0, 1].map(|axis| self.high[axis].min(high[axis]));
        (0..2)
            .all(|axis| low[axis] <= high[axis])
            .then_some([low, high])
    }
}

/// The distance in pixels from `at` to a line; a line without a length is a point.
pub(super) fn gap_to_line(at: Pixel, [from, to]: [Pixel; 2]) -> f64 {
    let [at, from, to] = [at, from, to].map(|pixel| pixel.map(f64::from));
    let along = [to[0] - from[0], to[1] - from[1]];
    let side = [at[0] - from[0], at[1] - from[1]];
    let square = along[0] * along[0] + along[1] * along[1];
    let part = if square > 0.0 {
        ((side[0] * along[0] + side[1] * along[1]) / square).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (side[0] - part * along[0]).hypot(side[1] - part * along[1])
}

/// `at` is inside the polygon with these corners.
pub(super) fn is_inside(at: Pixel, corners: &[Pixel]) -> bool {
    let [x, y] = at.map(f64::from);
    let count = corners.len();
    let crossed = (0..count).filter(|index| {
        let [a, b] = [corners[*index], corners[(index + 1) % count]].map(|it| it.map(f64::from));
        (a[1] > y) != (b[1] > y) && x < a[0] + (y - a[1]) * (b[0] - a[0]) / (b[1] - a[1])
    });
    crossed.count() % 2 == 1
}

/// The corners of the box around the pixels.
pub(super) fn bounds(pixels: impl Iterator<Item = Pixel>) -> Option<[Pixel; 2]> {
    pixels.map(|at| [at, at]).reduce(|[low, high], [at, _]| {
        [
            [low[0].min(at[0]), low[1].min(at[1])],
            [high[0].max(at[0]), high[1].max(at[1])],
        ]
    })
}

#[cfg(test)]
#[path = "pixel_window_tests.rs"]
mod tests;
