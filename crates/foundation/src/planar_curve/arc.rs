// SPDX-License-Identifier: GPL-2.0-only
//! An arc of a circle or of an ellipse, in the form of its main axes.

use std::f64::consts::{PI, TAU};

/// The most chords that a display arc gets, so that a very small deflection stays affordable.
const MAXIMUM_DISPLAY_CHORDS: f64 = 4096.0;

/// An arc of an ellipse; the two radii of a circle are equal and its `axis` is `[1, 0]`.
///
/// ```
/// use oblikovati_foundation::PlanarArc;
/// let quarter = PlanarArc {
///     center: [1.0, 0.0],
///     axis: [1.0, 0.0],
///     radii: [2.0, 2.0],
///     start: 0.0,
///     sweep: std::f64::consts::FRAC_PI_2,
/// };
/// assert_eq!(quarter.point_at(0.0), [3.0, 0.0]);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlanarArc {
    pub center: [f64; 2],
    /// Unit direction of the major radius.
    pub axis: [f64; 2],
    /// Major radius, then minor radius.
    pub radii: [f64; 2],
    /// Parameter of the first point, in radians from `axis`.
    pub start: f64,
    /// Signed parameter length; positive is counterclockwise.
    pub sweep: f64,
}

impl PlanarArc {
    /// Turn the conjugate radii `u` and `v` into the main axes of the ellipse.
    pub(super) fn from_conjugate(
        center: [f64; 2],
        u: [f64; 2],
        v: [f64; 2],
        range: [f64; 2],
    ) -> Self {
        let phase = 0.5 * (2.0 * dot(u, v)).atan2(dot(u, u) - dot(v, v));
        let (sin, cos) = phase.sin_cos();
        let major = [u[0] * cos + v[0] * sin, u[1] * cos + v[1] * sin];
        let minor = [v[0] * cos - u[0] * sin, v[1] * cos - u[1] * sin];
        let radius = major[0].hypot(major[1]);
        let side = turn_side(major, minor);
        Self {
            center,
            axis: unit_or_x(major, radius),
            radii: [radius, minor[0].hypot(minor[1])],
            start: side * (range[0] - phase),
            sweep: side * (range[1] - range[0]),
        }
    }

    /// Make a circle of an arc with radii that agree in `tolerance`.
    pub(super) fn rounded(self, tolerance: f64) -> Self {
        if self.radii[0] - self.radii[1] > tolerance {
            return self;
        }
        let radius = 0.5 * (self.radii[0] + self.radii[1]);
        Self {
            axis: [1.0, 0.0],
            radii: [radius; 2],
            start: self.axis[1].atan2(self.axis[0]) + self.start,
            ..self
        }
    }

    /// The ends of an arc that is seen edge-on. It can turn back in its range, thus the ends of
    /// the segment are not always the ends of the arc.
    pub(super) fn flattened(self) -> [[f64; 2]; 2] {
        let (low, high) = (self.start.min(self.end()), self.start.max(self.end()));
        let first_turn = (low / PI).ceil() as i64;
        let turns = (first_turn..first_turn + 2)
            .map(|k| k as f64 * PI)
            .filter(|t| *t <= high);
        let reach = turns
            .chain([low, high])
            .map(|t| self.radii[0] * t.cos())
            .fold([f64::INFINITY, f64::NEG_INFINITY], |[a, b], x| {
                [a.min(x), b.max(x)]
            });
        reach.map(|x| {
            [
                self.center[0] + x * self.axis[0],
                self.center[1] + x * self.axis[1],
            ]
        })
    }

    pub(super) fn map_similar(self, place: impl Fn([f64; 2]) -> [f64; 2]) -> Self {
        let center = place(self.center);
        let (major, minor) = self.mapped_axes(center, &place);
        let radius = major[0].hypot(major[1]);
        let side = turn_side(major, minor);
        let moved = Self {
            center,
            axis: unit_or_x(major, radius),
            radii: [radius, self.radii[1] * (radius / self.radii[0])],
            start: side * self.start,
            sweep: side * self.sweep,
        };
        // Equal radii stay equal: the same factor scales both of them.
        if self.is_circular() {
            moved.rounded(f64::INFINITY)
        } else {
            moved
        }
    }

    fn mapped_axes(
        self,
        center: [f64; 2],
        place: &impl Fn([f64; 2]) -> [f64; 2],
    ) -> ([f64; 2], [f64; 2]) {
        let r = self.radii[0];
        let major = mapped_offset(
            self.center,
            center,
            [self.axis[0] * r, self.axis[1] * r],
            place,
        );
        let minor = mapped_offset(
            self.center,
            center,
            [-self.axis[1] * r, self.axis[0] * r],
            place,
        );
        (major, minor)
    }

    /// The parameter of the last point.
    ///
    /// ```
    /// # use oblikovati_foundation::PlanarArc;
    /// # let arc = PlanarArc { center: [0.0; 2], axis: [1.0, 0.0], radii: [1.0; 2], start: 1.0, sweep: 2.0 };
    /// assert_eq!(arc.end(), 3.0);
    /// ```
    pub fn end(self) -> f64 {
        self.start + self.sweep
    }

    /// The point at the parameter `angle`, in radians from `axis`.
    ///
    /// ```
    /// # use oblikovati_foundation::PlanarArc;
    /// # let arc = PlanarArc { center: [5.0, 0.0], axis: [1.0, 0.0], radii: [2.0, 1.0], start: 0.0, sweep: 1.0 };
    /// assert_eq!(arc.point_at(0.0), [7.0, 0.0]);
    /// ```
    pub fn point_at(self, angle: f64) -> [f64; 2] {
        let (x, y) = (self.radii[0] * angle.cos(), self.radii[1] * angle.sin());
        [
            self.center[0] + x * self.axis[0] - y * self.axis[1],
            self.center[1] + x * self.axis[1] + y * self.axis[0],
        ]
    }

    /// True for an arc of a circle.
    ///
    /// ```
    /// # use oblikovati_foundation::PlanarArc;
    /// # let arc = PlanarArc { center: [0.0; 2], axis: [1.0, 0.0], radii: [2.0, 1.9], start: 0.0, sweep: 1.0 };
    /// assert!(!arc.is_circular());
    /// ```
    pub fn is_circular(self) -> bool {
        self.radii[0].total_cmp(&self.radii[1]).is_eq()
    }

    /// True for a full turn.
    ///
    /// ```
    /// # use oblikovati_foundation::PlanarArc;
    /// # let arc = PlanarArc { center: [0.0; 2], axis: [1.0, 0.0], radii: [1.0; 2], start: 0.0, sweep: 1.0 };
    /// assert!(!arc.is_closed());
    /// ```
    pub fn is_closed(self) -> bool {
        self.sweep.abs() >= TAU - crate::ANGULAR_TOLERANCE_RAD
    }

    pub(super) fn display_points(self, deflection: f64) -> Vec<[f64; 2]> {
        // The sagitta of a chord over the angle a on the major radius is r * (1 - cos(a / 2)).
        let flat = (1.0 - deflection / self.radii[0]).clamp(0.0, 1.0);
        let chords = (self.sweep.abs() / (2.0 * flat.acos())).ceil();
        let count = chords.clamp(1.0, MAXIMUM_DISPLAY_CHORDS) as u32;
        (0..=count)
            .map(|i| self.point_at(self.start + self.sweep * f64::from(i) / f64::from(count)))
            .collect()
    }
}

fn dot(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

fn mapped_offset(
    origin: [f64; 2],
    mapped_origin: [f64; 2],
    offset: [f64; 2],
    place: &impl Fn([f64; 2]) -> [f64; 2],
) -> [f64; 2] {
    let tip = place([origin[0] + offset[0], origin[1] + offset[1]]);
    [tip[0] - mapped_origin[0], tip[1] - mapped_origin[1]]
}

fn turn_side(major: [f64; 2], minor: [f64; 2]) -> f64 {
    let cross = major[0] * minor[1] - major[1] * minor[0];
    if cross < 0.0 { -1.0 } else { 1.0 }
}

fn unit_or_x(vector: [f64; 2], length: f64) -> [f64; 2] {
    if length > 0.0 {
        vector.map(|c| c / length)
    } else {
        [1.0, 0.0]
    }
}
