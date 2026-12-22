// SPDX-License-Identifier: GPL-2.0-only
//! Drawing view-model enums and UI defaults (#4308).

pub const CENTERLINE_OVERSHOOT_MM: f64 = 4.;
pub const DEFAULT_BREAK_GAP_MM: f64 = 5.0;
pub const DEFAULT_BREAK_DISPLAY: f64 = 1.0;
pub const DEFAULT_BREAK_SYMBOLS: u8 = 1;
pub const DEFAULT_BREAK_OUT_DEPTH_MM: f64 = 0.0;
pub const DEFAULT_SECTION_DEPTH_MM: f64 = 10.0;
pub const DEFAULT_OVERLAY_MODEL_STATE: &str = "Primary";
pub const DEFAULT_OVERLAY_DESIGN_VIEW: &str = "Primary";
pub const DEFAULT_OVERLAY_LABEL_FORMAT: &str = "[<MODEL STATE>]";

/// Individual terminator style for a dimension or leader arrowhead.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiDrawingArrowheadStyle {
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

impl GuiDrawingArrowheadStyle {
    const TABLE: [(Self, &'static str); 21] = [
        (Self::ByStyle, "By Style"),
        (Self::Open, "Open"),
        (Self::Blank, "Blank"),
        (Self::Closed, "Closed"),
        (Self::Filled, "Filled"),
        (Self::FilledHalf1, "Filled Half 1"),
        (Self::FilledHalf2, "Filled Half 2"),
        (Self::Flared, "Flared"),
        (Self::FlaredHalf1, "Flared Half 1"),
        (Self::FlaredHalf2, "Flared Half 2"),
        (Self::Circle, "Circle"),
        (Self::None, "None"),
        (Self::SmallDot, "Small Dot"),
        (Self::LargeDot, "Large Dot"),
        (Self::Oblique, "Oblique"),
        (Self::Origin, "Origin"),
        (Self::ThickLine, "Thick Line"),
        (Self::Datum60Blank, "Datum 60 Blank"),
        (Self::Datum60Filled, "Datum 60 Filled"),
        (Self::Datum45Blank, "Datum 45 Blank"),
        (Self::Datum45Filled, "Datum 45 Filled"),
    ];

    const fn build_all() -> [Self; 21] {
        let mut out = [Self::ByStyle; 21];
        let mut i = 0;
        while i < 21 {
            out[i] = Self::TABLE[i].0;
            i += 1;
        }
        out
    }

    pub const ALL: [Self; 21] = Self::build_all();

    pub fn label(self) -> &'static str {
        Self::TABLE[self as usize].1
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiDrawingBreakStyle {
    Rectangular,
    #[default]
    Structural,
}

impl GuiDrawingBreakStyle {
    pub const fn allows_symbols(self) -> bool {
        matches!(self, Self::Structural)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiDrawingBreakOrientation {
    #[default]
    Horizontal,
    Vertical,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiDrawingBreakOutDepthMode {
    #[default]
    FromPoint,
    ToSketch,
    ToHole,
    ThroughPart,
}

impl GuiDrawingBreakOutDepthMode {
    pub const ALL: [Self; 4] = [
        Self::FromPoint,
        Self::ToSketch,
        Self::ToHole,
        Self::ThroughPart,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::FromPoint => "From Point",
            Self::ToSketch => "To Sketch",
            Self::ToHole => "To Hole",
            Self::ThroughPart => "Through Part",
        }
    }

    pub const fn allows_depth_value(self) -> bool {
        matches!(self, Self::FromPoint)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiDetailFenceShape {
    #[default]
    Circular,
    Rectangular,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiDetailCutoutShape {
    Irregular,
    #[default]
    Smooth,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSectionDepthMode {
    #[default]
    Full,
    Distance,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSectionMethod {
    #[default]
    Projected,
    Aligned,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSectionCutEdges {
    #[default]
    Smooth,
    Jagged,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSectionArrowheadStyle {
    #[default]
    ByStyle,
    Open,
    Closed,
    Filled,
    Circle,
    None,
}

impl GuiSectionArrowheadStyle {
    pub const ALL: [Self; 6] = [
        Self::ByStyle,
        Self::Open,
        Self::Closed,
        Self::Filled,
        Self::Circle,
        Self::None,
    ];

    pub const fn label(self) -> &'static str {
        const LABELS: [&str; 6] = ["By Style", "Open", "Closed", "Filled", "Circle", "None"];
        LABELS[self as usize]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiDrawingOverlayLayer {
    #[default]
    AsOverlay,
    AsParts,
}

impl GuiDrawingOverlayLayer {
    pub const ALL: [Self; 2] = [Self::AsOverlay, Self::AsParts];

    pub const fn label(self) -> &'static str {
        match self {
            Self::AsOverlay => "As Overlay",
            Self::AsParts => "As Parts",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiDrawingDimensionKind {
    #[default]
    LinearHorizontal,
    LinearVertical,
    LinearAligned,
    LinearRotated,
    Radius,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiDrawingTextAlignment {
    Left,
    #[default]
    Center,
    Right,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiDrawingToleranceMethod {
    #[default]
    Default,
    Basic,
    Reference,
    Symmetric,
    Deviation,
    LimitsStacked,
    LimitsLinear,
    Max,
    Min,
    LimitsFitsStacked,
    LimitsFitsLinear,
    LimitsFitsShowSize,
    LimitsFitsShowTolerance,
}

impl GuiDrawingToleranceMethod {
    pub const ALL: [Self; 13] = [
        Self::Default,
        Self::Basic,
        Self::Reference,
        Self::Symmetric,
        Self::Deviation,
        Self::LimitsStacked,
        Self::LimitsLinear,
        Self::Max,
        Self::Min,
        Self::LimitsFitsStacked,
        Self::LimitsFitsLinear,
        Self::LimitsFitsShowSize,
        Self::LimitsFitsShowTolerance,
    ];

    pub fn label(self) -> &'static str {
        const LABELS: [&str; 13] = [
            "Default",
            "Basic",
            "Reference",
            "Symmetric",
            "Deviation",
            "Limits - Stacked",
            "Limits - Linear",
            "MAX",
            "MIN",
            "Limits/Fits - Stacked",
            "Limits/Fits - Linear",
            "Limits/Fits - Show Size Limits",
            "Limits/Fits - Show Tolerance",
        ];
        LABELS[self as usize]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiDrawingInspectionShape {
    #[default]
    None,
    Rounded,
    Angular,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiDrawingLinearUnit {
    #[default]
    Millimeters,
    Inches,
    Centimeters,
    Meters,
}

impl GuiDrawingLinearUnit {
    pub const ALL: [Self; 4] = [
        Self::Millimeters,
        Self::Inches,
        Self::Centimeters,
        Self::Meters,
    ];

    pub fn label(self) -> &'static str {
        const LABELS: [&str; 4] = ["Millimeters", "Inches", "Centimeters", "Meters"];
        LABELS[self as usize]
    }

    pub fn suffix(self) -> &'static str {
        const SUFFIXES: [&str; 4] = ["mm", "in", "cm", "m"];
        SUFFIXES[self as usize]
    }

    pub fn from_mm(self, mm: f64) -> f64 {
        const DIVISORS: [f64; 4] = [1.0, 25.4, 10.0, 1000.0];
        mm / DIVISORS[self as usize]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiDrawingOrdinateAxis {
    #[default]
    Vertical,
    Horizontal,
}
