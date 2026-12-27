// SPDX-License-Identifier: GPL-2.0-only
//! Exact planar curves that the projection of a B-rep edge gives (#4397).
//!
//! A straight edge gives a segment, and a circle or an ellipse gives a conic arc. The type comes
//! from the geometry of the edge. No reader fits a circle to sampled points.

mod arc;
mod clip;
mod join;
mod window;

pub use arc::PlanarArc;
pub use clip::PlanarBorder;
pub use window::PlanarWindow;

/// One projected curve in a plane, in the length unit of its source.
///
/// ```
/// use oblikovati_foundation::PlanarCurve;
/// let edge_on = PlanarCurve::from_conic([0.0; 2], [2.0, 0.0], [0.0; 2], [0.0, 1.0], 1e-7);
/// assert!(matches!(edge_on, PlanarCurve::Segment { .. }));
/// ```
#[derive(Clone, Debug, PartialEq)]
pub enum PlanarCurve {
    Segment {
        start: [f64; 2],
        end: [f64; 2],
    },
    Arc(PlanarArc),
    /// Points on a curve that is not a line and not a conic, in curve order.
    Path(Vec<[f64; 2]>),
}

impl PlanarCurve {
    /// The curve `center + cos(t) * u + sin(t) * v` for `t` in `range`. A conic flatter than
    /// `tolerance` is a segment, and a conic with radii that agree in `tolerance` is a circle.
    ///
    /// ```
    /// use oblikovati_foundation::PlanarCurve;
    /// let turn = [0.0, std::f64::consts::TAU];
    /// let circle = PlanarCurve::from_conic([1.0, 2.0], [3.0, 0.0], [0.0, 3.0], turn, 1e-7);
    /// let PlanarCurve::Arc(arc) = circle else { panic!("expected an arc") };
    /// assert!(arc.is_circular() && arc.is_closed());
    /// ```
    pub fn from_conic(
        center: [f64; 2],
        u: [f64; 2],
        v: [f64; 2],
        range: [f64; 2],
        tolerance: f64,
    ) -> Self {
        let arc = PlanarArc::from_conjugate(center, u, v, range);
        if arc.radii[1] <= tolerance {
            let [start, end] = arc.flattened();
            return Self::Segment { start, end };
        }
        Self::Arc(arc.rounded(tolerance))
    }

    /// A curve through `points`; points on one line in `tolerance` give a segment.
    ///
    /// ```
    /// use oblikovati_foundation::PlanarCurve;
    /// let flat = PlanarCurve::from_points(vec![[0.0, 0.0], [1.0, 0.0], [2.0, 0.0]], 1e-7);
    /// assert_eq!(flat, PlanarCurve::Segment { start: [0.0; 2], end: [2.0, 0.0] });
    /// ```
    pub fn from_points(points: Vec<[f64; 2]>, tolerance: f64) -> Self {
        join::straight(&points, tolerance).unwrap_or(Self::Path(points))
    }

    /// Move the curve with a similarity (shift, turn, mirror, and equal scale) of its plane.
    ///
    /// ```
    /// use oblikovati_foundation::PlanarCurve;
    /// let line = PlanarCurve::Segment { start: [0.0; 2], end: [1.0, 0.0] };
    /// let moved = line.map_similar(|[x, y]| [10.0 * x, 10.0 * y]);
    /// assert_eq!(moved, PlanarCurve::Segment { start: [0.0; 2], end: [10.0, 0.0] });
    /// ```
    pub fn map_similar(&self, place: impl Fn([f64; 2]) -> [f64; 2]) -> Self {
        match self {
            Self::Segment { start, end } => Self::Segment {
                start: place(*start),
                end: place(*end),
            },
            Self::Arc(arc) => Self::Arc(arc.map_similar(place)),
            Self::Path(points) => Self::Path(points.iter().map(|p| place(*p)).collect()),
        }
    }

    /// Points for display. The chords stay in `deflection` of a conic; a path keeps its points.
    ///
    /// ```
    /// use oblikovati_foundation::PlanarCurve;
    /// let line = PlanarCurve::Segment { start: [0.0; 2], end: [1.0, 0.0] };
    /// assert_eq!(line.display_points(0.1), [[0.0, 0.0], [1.0, 0.0]]);
    /// ```
    pub fn display_points(&self, deflection: f64) -> Vec<[f64; 2]> {
        match self {
            Self::Segment { start, end } => vec![*start, *end],
            Self::Arc(arc) => arc.display_points(deflection),
            Self::Path(points) => points.clone(),
        }
    }

    /// Unite the curves that lie on the same line or conic and touch, and drop the copies. A
    /// surface seam cuts an outline, thus the outline of a sphere arrives as two half circles.
    ///
    /// ```
    /// use oblikovati_foundation::PlanarCurve;
    /// let part = |a, b| PlanarCurve::Segment { start: [a, 0.0], end: [b, 0.0] };
    /// assert_eq!(PlanarCurve::join(vec![part(0.0, 1.0), part(1.0, 2.0)], 1e-7), [part(0.0, 2.0)]);
    /// ```
    pub fn join(curves: Vec<Self>, tolerance: f64) -> Vec<Self> {
        join::join(curves, tolerance)
    }

    /// The parts of the curve inside all borders of `region`. A curve that lies on a border in
    /// `tolerance` is inside.
    ///
    /// ```
    /// use oblikovati_foundation::{PlanarBorder, PlanarCurve};
    /// let line = PlanarCurve::Segment { start: [0.0; 2], end: [4.0, 0.0] };
    /// let left = PlanarBorder::HalfPlane { normal: [1.0, 0.0], offset: 1.0 };
    /// let kept = PlanarCurve::Segment { start: [0.0; 2], end: [1.0, 0.0] };
    /// assert_eq!(line.clip(&[left], 1e-9), [kept]);
    /// ```
    pub fn clip(&self, region: &[PlanarBorder], tolerance: f64) -> Vec<Self> {
        clip::clip(self, region, tolerance)
    }
}

fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
