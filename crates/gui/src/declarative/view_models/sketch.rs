// SPDX-License-Identifier: GPL-2.0-only
//! Pure GUI view-model DTOs and text-formatting helpers for 2D Sketch tools & browsers (#4308).

/// Curve format toggle supported on sketch geometry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSketchCurveFormat {
    Construction,
    Centerline,
}

impl GuiSketchCurveFormat {
    /// Returns the display label for this sketch curve format.
    pub fn label(self) -> &'static str {
        match self {
            Self::Construction => "Construction",
            Self::Centerline => "Centerline",
        }
    }
}

/// Degree-of-freedom glyph kind rendered on active sketches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiFreedomIndicatorKind {
    Translation,
    Rotation,
}
