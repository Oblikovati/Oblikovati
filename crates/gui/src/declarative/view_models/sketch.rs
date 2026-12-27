// SPDX-License-Identifier: GPL-2.0-only
//! Pure GUI view-model DTOs and text-formatting helpers for 2D Sketch tools & browsers (#4308).

use oblikovati_foundation::SketchLocalEntityId as SketchEntityId;
use std::collections::BTreeSet;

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

/// Boundary inclusion mode for rectangular sketch patterns.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSketchPatternBoundaryInclusion {
    #[default]
    Geometry,
    Centroids,
    OccurrenceBasePoints,
}

/// Optional boundary-fill configuration for a rectangular sketch pattern.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiSketchRectangularPatternBoundary {
    pub regions: Vec<Vec<SketchEntityId>>,
    pub inclusion: GuiSketchPatternBoundaryInclusion,
    pub base_point: Option<[f64; 2]>,
    pub base_point_entity: Option<SketchEntityId>,
}

/// Extended rectangular sketch pattern options.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiSketchRectangularPatternOptions {
    pub symmetric: [bool; 2],
    pub direction2_enabled: bool,
    pub count_values: Option<[f64; 2]>,
    pub boundary: Option<GuiSketchRectangularPatternBoundary>,
    pub boundary_excluded: BTreeSet<[u32; 2]>,
}

/// Read-only browser view of a rectangular sketch pattern definition.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiSketchRectangularPatternDefinition {
    pub seed: Vec<SketchEntityId>,
    pub counts: [u32; 2],
    pub directions: [[f64; 2]; 2],
    pub spacing: [u64; 2],
    pub fitted: bool,
    pub suppressed: BTreeSet<[u32; 2]>,
    pub options: GuiSketchRectangularPatternOptions,
}

/// One generated member occurrence inside a rectangular sketch pattern.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiSketchRectangularPatternMember {
    pub index: [u32; 2],
    pub entities: Vec<SketchEntityId>,
}

/// Read-only browser view of a recorded rectangular sketch pattern.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiSketchRectangularPattern {
    pub id: SketchEntityId,
    pub definition: GuiSketchRectangularPatternDefinition,
    pub members: Vec<GuiSketchRectangularPatternMember>,
}

/// Read-only browser view of a recorded circular sketch pattern.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiSketchCircularPattern {
    pub id: SketchEntityId,
}
