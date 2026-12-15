// SPDX-License-Identifier: GPL-2.0-only
//! Pure GUI view-model DTOs and text-formatting helpers for 2D Sketch tools & browsers (#4308).

use oblikovati_api::types::{Color, SketchTextRun};
use oblikovati_foundation::SketchLocalEntityId as SketchEntityId;
use std::collections::BTreeSet;
use std::ops::Range;

/// Canonical display label for the built-in File Name linked text field.
pub const SKETCH_TEXT_FILE_NAME_LABEL: &str = "FILENAME";

/// Curve format toggle supported on sketch geometry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSketchCurveFormat {
    Construction,
    Centerline,
}

impl GuiSketchCurveFormat {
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

/// Image orientation (90-degree CCW turns and horizontal flip) for sketch images.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GuiSketchImageOrientation {
    pub quarter_turns_ccw: u8,
    pub flip_horizontal: bool,
}

/// Representation choice for a 2D sketch equation curve.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSketchEquationRepresentation {
    #[default]
    Parametric,
    Explicit,
}

/// Coordinate system choice for a 2D sketch equation curve.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSketchEquationCoordinateSystem {
    #[default]
    Cartesian,
    Polar,
}

/// Boundary inclusion mode for circular sketch patterns.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSketchPatternBoundaryMode {
    #[default]
    Geometry,
    Centroids,
    BasePoint,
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

/// Rectangular pattern inputs before spacing expressions are evaluated by the host.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiSketchRectangularPatternRequest {
    pub seed: Vec<SketchEntityId>,
    pub counts: [u32; 2],
    pub directions: [[f64; 2]; 2],
    pub spacing: [String; 2],
    pub fitted: bool,
    pub suppressed: BTreeSet<[u32; 2]>,
    pub associative: bool,
    pub options: GuiSketchRectangularPatternOptions,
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

/// Signed step factor along a rectangular pattern axis for preview and editor calculations.
pub fn axis_factor(
    index: u32,
    count: u32,
    fitted: bool,
    symmetric: bool,
    preview_count: Option<f64>,
) -> f64 {
    let step = if !symmetric || index == 0 {
        index as i32
    } else if count.is_multiple_of(2) {
        let half = (count / 2) as i32;
        if (index as i32) <= half {
            index as i32
        } else {
            -((index as i32) - half)
        }
    } else {
        let pair = index.div_ceil(2) as i32;
        if index % 2 == 1 { pair } else { -pair }
    };
    let k = f64::from(step);
    if fitted && count > 1 {
        let denom = preview_count
            .filter(|&c| c > 1.0 && c.is_finite())
            .map_or_else(|| f64::from(count - 1), |c| c - 1.0);
        k / denom
    } else {
        k
    }
}

/// Reading direction along a Geometry Text path.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum GuiGeometryTextDirection {
    #[default]
    Forward,
    Reverse,
}

/// Side of a Geometry Text path.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum GuiGeometryTextPosition {
    #[default]
    First,
    Second,
}

/// Optional per-character-range font family and height overrides for Geometry Text.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiGeometryTextCharacterRun {
    pub start: u32,
    pub end: u32,
    pub family: Option<String>,
    pub height_cm: Option<f64>,
}

/// Authored placeholder and expanded display UTF-8 byte ranges for one linked sketch text field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiSketchTextFieldSpan {
    pub authored: Range<usize>,
    pub display: Range<usize>,
}

/// Text and field bounds for an editor displaying expanded linked values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiSketchTextFieldProjection {
    pub content: String,
    pub fields: Vec<GuiSketchTextFieldSpan>,
}

/// Read a uniform width in percent across formatting runs; default is `Some(100.)`.
pub fn uniform_sketch_text_width(content: &str, runs: &[SketchTextRun]) -> Option<f64> {
    uniform_text_property(content, runs, 100., |run| {
        *run.width_percent.as_deref().unwrap_or(&100.)
    })
}

/// Read an overall text color across formatting runs (`Some(None)` means inherited everywhere).
pub fn uniform_sketch_text_color<'a>(
    content: &str,
    runs: &'a [SketchTextRun],
) -> Option<Option<&'a Color>> {
    uniform_text_property(content, runs, None, |run| run.color.as_deref())
}

fn uniform_text_property<'a, T: Copy + PartialEq>(
    content: &str,
    runs: &'a [SketchTextRun],
    base: T,
    value: impl Fn(&'a SketchTextRun) -> T,
) -> Option<T> {
    let mut prior_end = 0;
    let mut result = None;
    for run in runs {
        let current = value(run);
        let expected = *result.get_or_insert(if run.start == 0 { current } else { base });
        if current != expected || (run.start != prior_end && expected != base) {
            return None;
        }
        prior_end = run.end;
    }
    let uniform = result.unwrap_or(base);
    (uniform == base || usize::try_from(prior_end).ok() == Some(content.chars().count()))
        .then_some(uniform)
}

/// Convert percent width to a positive finite font scale factor.
pub fn sketch_text_width_factor(percent: f64) -> Option<f32> {
    let factor = (percent / 100.) as f32;
    (factor.is_finite() && factor > 0.).then_some(factor)
}
