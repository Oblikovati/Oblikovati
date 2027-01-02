// SPDX-License-Identifier: GPL-2.0-only
//! Drawing dimension and leader terminator arrowhead styles.
use serde::{Deserialize, Serialize};

/// Individual terminator style for a dimension or leader arrowhead.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DrawingArrowheadStyle {
    #[default]
    ByStyle,
    Open,
    Blank,
    Closed,
    Filled,
    FilledHalf1,
    FilledHalf2,
    Flared,
    FlaredHalf1,
    FlaredHalf2,
    Circle,
    None,
    SmallDot,
    LargeDot,
    Oblique,
    Origin,
    ThickLine,
    Datum60Blank,
    Datum60Filled,
    Datum45Blank,
    Datum45Filled,
}

impl DrawingArrowheadStyle {
    /// All terminator styles in Change Arrowhead palette order.
    pub const ALL: [Self; 21] = [
        Self::ByStyle,
        Self::Open,
        Self::Blank,
        Self::Closed,
        Self::Filled,
        Self::FilledHalf1,
        Self::FilledHalf2,
        Self::Flared,
        Self::FlaredHalf1,
        Self::FlaredHalf2,
        Self::Circle,
        Self::None,
        Self::SmallDot,
        Self::LargeDot,
        Self::Oblique,
        Self::Origin,
        Self::ThickLine,
        Self::Datum60Blank,
        Self::Datum60Filled,
        Self::Datum45Blank,
        Self::Datum45Filled,
    ];

    /// Display label in the Change Arrowhead palette.
    /// Example: `DrawingArrowheadStyle::SmallDot.label()` is `"Small Dot"`.
    pub const fn label(self) -> &'static str {
        match self {
            Self::ByStyle => "By Style",
            Self::Open => "Open",
            Self::Blank => "Blank",
            Self::Closed => "Closed",
            Self::Filled => "Filled",
            Self::FilledHalf1 => "Filled Half 1",
            Self::FilledHalf2 => "Filled Half 2",
            Self::Flared => "Flared",
            Self::FlaredHalf1 => "Flared Half 1",
            Self::FlaredHalf2 => "Flared Half 2",
            Self::Circle => "Circle",
            Self::None => "None",
            _ => self.secondary_label(),
        }
    }

    const fn secondary_label(self) -> &'static str {
        match self {
            Self::SmallDot => "Small Dot",
            Self::LargeDot => "Large Dot",
            Self::Oblique => "Oblique",
            Self::Origin => "Origin",
            Self::ThickLine => "Thick Line",
            Self::Datum60Blank => "Datum 60 Blank",
            Self::Datum60Filled => "Datum 60 Filled",
            Self::Datum45Blank => "Datum 45 Blank",
            Self::Datum45Filled => "Datum 45 Filled",
            _ => "",
        }
    }
}
