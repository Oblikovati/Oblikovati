// SPDX-License-Identifier: GPL-2.0-only
//! The position that two typed values give, and the coordinate triad of Precise Input (#4430).

/// A typed position in the length unit of the document.
///
/// # Example
/// ```
/// let point = oblikovati_gui::GuiPrecisePoint { at: [5.0, 6.0], from_triad: true };
/// assert_eq!(point.at, [5.0, 6.0]);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GuiPrecisePoint {
    pub at: [f64; 2],
    /// The position starts at the triad, and not at the origin of the sketch.
    pub from_triad: bool,
}

/// What the user does with the triad; example: `GuiTriadStep::Reset` puts it on the origin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiTriadStep {
    Reposition,
    Reset,
}

/// The triad in window pixels: its center and the ends of its X and Y axes.
///
/// # Example
/// ```
/// let ends = [[440, 300], [400, 260]];
/// let triad = oblikovati_gui::GuiSketchTriad { center: [400, 300], ends, step: 0, is_last: false, has_base: false };
/// assert_eq!(triad.ends[0][1], triad.center[1]);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiSketchTriad {
    pub center: [i32; 2],
    pub ends: [[i32; 2]; 2],
    /// How many times the tool itself moved the triad, for example to the base point.
    pub step: u64,
    /// The tool has its last position, and typed positions have no effect.
    pub is_last: bool,
    /// The tool has its base point, thus the next typed position is its end point.
    pub has_base: bool,
}

/// Which two values the user types.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Coordinates {
    #[default]
    Both,
    XAndAngle,
    YAndAngle,
    DistanceAndAngle,
}

const ANGLE: &str = "Angle (deg)";

impl Coordinates {
    pub(super) const ALL: [(Self, &'static str); 4] = [
        (Self::Both, "X and Y coordinate"),
        (Self::XAndAngle, "X coordinate and X axis angle"),
        (Self::YAndAngle, "Y coordinate and X axis angle"),
        (Self::DistanceAndAngle, "Distance and X axis angle"),
    ];

    pub(super) const fn labels(self) -> [&'static str; 2] {
        match self {
            Self::Both => ["X", "Y"],
            Self::XAndAngle => ["X", ANGLE],
            Self::YAndAngle => ["Y", ANGLE],
            Self::DistanceAndAngle => ["Distance", ANGLE],
        }
    }

    /// The position for two numbers; `None` when the direction never gets to the coordinate.
    pub(super) fn place(self, [first, second]: [f64; 2]) -> Option<[f64; 2]> {
        let (sin, cos) = second.to_radians().sin_cos();
        let along = |part: f64| (part.abs() > f64::EPSILON).then_some(first / part);
        Some(match self {
            Self::Both => [first, second],
            Self::XAndAngle => [first, along(cos)? * sin],
            Self::YAndAngle => [along(sin)? * cos, first],
            Self::DistanceAndAngle => [first * cos, first * sin],
        })
    }
}

/// A finite number with a decimal point or a decimal comma.
pub(super) fn number(text: &str) -> Option<f64> {
    let value: f64 = text.trim().replace(',', ".").parse().ok()?;
    value.is_finite().then_some(value)
}
