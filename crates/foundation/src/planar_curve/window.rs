// SPDX-License-Identifier: GPL-2.0-only
//! A rectangle or a disc through which a part of a plane is seen.

use super::{PlanarArc, PlanarBorder, PlanarCurve};
use std::f64::consts::TAU;

/// The two shapes that limit a crop, a detail, and a break-out of a drawing view.
///
/// ```
/// use oblikovati_foundation::PlanarWindow;
/// let window = PlanarWindow::Disc { center: [0.0; 2], radius: 5.0 };
/// assert_eq!(window.borders().len(), 1);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PlanarWindow {
    Rectangle { min: [f64; 2], max: [f64; 2] },
    Disc { center: [f64; 2], radius: f64 },
}

impl PlanarWindow {
    /// The borders for [`PlanarCurve::clip`].
    ///
    /// ```
    /// use oblikovati_foundation::PlanarWindow;
    /// let window = PlanarWindow::Rectangle { min: [0.0; 2], max: [4.0, 2.0] };
    /// assert!(window.borders().iter().all(|border| border.excess([1.0, 1.0]) < 0.0));
    /// ```
    pub fn borders(self) -> Vec<PlanarBorder> {
        let half_plane = |normal, offset| PlanarBorder::HalfPlane { normal, offset };
        match self {
            Self::Disc { center, radius } => vec![PlanarBorder::Disc { center, radius }],
            Self::Rectangle { min, max } => vec![
                half_plane([1.0, 0.0], max[0]),
                half_plane([-1.0, 0.0], -min[0]),
                half_plane([0.0, 1.0], max[1]),
                half_plane([0.0, -1.0], -min[1]),
            ],
        }
    }

    /// The closed outline of the window.
    ///
    /// ```
    /// use oblikovati_foundation::PlanarWindow;
    /// let window = PlanarWindow::Rectangle { min: [0.0; 2], max: [4.0, 2.0] };
    /// assert_eq!(window.outline().len(), 4);
    /// ```
    pub fn outline(self) -> Vec<PlanarCurve> {
        match self {
            Self::Disc { center, radius } => vec![PlanarCurve::Arc(PlanarArc {
                center,
                axis: [1.0, 0.0],
                radii: [radius; 2],
                start: 0.0,
                sweep: TAU,
            })],
            Self::Rectangle { min, max } => {
                let corners = [min, [max[0], min[1]], max, [min[0], max[1]]];
                (0..4)
                    .map(|k| PlanarCurve::Segment {
                        start: corners[k],
                        end: corners[(k + 1) % 4],
                    })
                    .collect()
            }
        }
    }

    /// Move the window with a similarity that keeps the axes parallel.
    ///
    /// ```
    /// use oblikovati_foundation::PlanarWindow;
    /// let window = PlanarWindow::Disc { center: [1.0, 0.0], radius: 2.0 };
    /// let large = window.scaled(10.0, [5.0, 5.0]);
    /// assert_eq!(large, PlanarWindow::Disc { center: [15.0, 5.0], radius: 20.0 });
    /// ```
    pub fn scaled(self, factor: f64, shift: [f64; 2]) -> Self {
        let place = |p: [f64; 2]| [p[0] * factor + shift[0], p[1] * factor + shift[1]];
        match self {
            Self::Rectangle { min, max } => Self::Rectangle {
                min: place(min),
                max: place(max),
            },
            Self::Disc { center, radius } => Self::Disc {
                center: place(center),
                radius: radius * factor,
            },
        }
    }
}
