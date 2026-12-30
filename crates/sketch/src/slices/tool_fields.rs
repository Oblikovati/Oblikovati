// SPDX-License-Identifier: GPL-2.0-only
//! The inputs of each 2D sketch tool: its typed fields, and the picks that complete it.

use super::{SketchToolKind, doctor::SKETCH_CHECKS, tool_format::LINE_TYPES};
use crate::sketch::SketchEntityId;
use oblikovati_foundation::Dimension;
use std::sync::Mutex;

#[derive(Default)]
struct FilletSession {
    radius: Option<String>,
    anchor: Option<(SketchEntityId, f64)>,
}

static FILLET_SESSION: Mutex<FilletSession> = Mutex::new(FilletSession {
    radius: None,
    anchor: None,
});

/// Remembered radius for `Sketch.Fillet` in this session, if a fillet has been committed.
pub(crate) fn remembered_fillet_radius() -> Option<String> {
    FILLET_SESSION
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .radius
        .clone()
}

/// Record a committed fillet arc and its radius in cm; returns the session anchor arc when the
/// new arc should receive an automatic `EqualRadius` constraint.
pub(crate) fn record_fillet_commit(
    arc: SketchEntityId,
    radius_cm: f64,
    anchor_valid: impl FnOnce(SketchEntityId) -> bool,
) -> Option<SketchEntityId> {
    let mut state = FILLET_SESSION.lock().unwrap_or_else(|e| e.into_inner());
    state.radius = Some(format!("{:.3} mm", radius_cm * 10.0));
    if let Some((prev, prev_r)) = state.anchor
        && prev != arc
        && (prev_r - radius_cm).abs() <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL
        && anchor_valid(prev)
    {
        return Some(prev);
    }
    state.anchor = Some((arc, radius_cm));
    None
}

/// Clear the per-session equal-radius anchor while keeping the remembered radius across reopen.
pub(crate) fn clear_fillet_anchor() {
    FILLET_SESSION
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .anchor = None;
}

#[cfg(test)]
pub(crate) fn reset_fillet_session() {
    let mut state = FILLET_SESSION.lock().unwrap_or_else(|e| e.into_inner());
    state.radius = None;
    state.anchor = None;
}

/// One typed input of a sketch tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ToolField {
    pub id: &'static str,
    pub label: &'static str,
    /// `Unitless` for a count or a factor, `Text` for a name or an equation.
    pub dimension: Dimension,
    /// Empty when the picks give this value and the user can type it as an alternative.
    pub default: &'static str,
    /// The only values of the field; empty when the user types the value.
    pub options: &'static [&'static str],
}

impl ToolField {
    pub(crate) fn is_required(&self) -> bool {
        !self.default.is_empty()
    }
}

/// The styles that the Text tool gives to all characters.
pub(super) const TEXT_STYLES: &[&str] = &[
    "Regular",
    "Bold",
    "Italic",
    "Bold Italic",
    "Underline",
    "Strikethrough",
];

/// The picks that a tool uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ToolPicks {
    pub entities: usize,
    pub points: usize,
    /// The last pick finishes the tool. Other tools take more picks until the user presses Enter.
    pub finishes: bool,
}

const fn length(id: &'static str, label: &'static str, default: &'static str) -> ToolField {
    ToolField {
        id,
        label,
        dimension: Dimension::Length,
        default,
        options: &[],
    }
}

const fn angle(id: &'static str, label: &'static str, default: &'static str) -> ToolField {
    ToolField {
        id,
        label,
        dimension: Dimension::Angle,
        default,
        options: &[],
    }
}

const fn number(id: &'static str, label: &'static str, default: &'static str) -> ToolField {
    ToolField {
        id,
        label,
        dimension: Dimension::Unitless,
        default,
        options: &[],
    }
}

const fn text(id: &'static str, label: &'static str, default: &'static str) -> ToolField {
    ToolField {
        id,
        label,
        dimension: Dimension::Text,
        default,
        options: &[],
    }
}

/// A field with a list of values; the first value is the default.
const fn choice(
    id: &'static str,
    label: &'static str,
    options: &'static [&'static str],
) -> ToolField {
    ToolField {
        id,
        label,
        dimension: Dimension::Text,
        default: options[0],
        options,
    }
}

/// The fields for a second pick that the user can also give as a length and a direction.
const AIMED_FIELDS: &[ToolField] = &[length("primary", "Length", ""), angle("angle", "Angle", "")];

const AIMED_WIDTH_FIELDS: &[ToolField] = &[
    length("primary", "Length", ""),
    angle("angle", "Angle", ""),
    length("secondary", "Width", ""),
];

const AIMED_ARC_FIELDS: &[ToolField] = &[
    length("primary", "Length", ""),
    angle("angle", "Angle", ""),
    length("secondary", "Radius", ""),
];

const CENTER_ARC_FIELDS: &[ToolField] = &[
    length("primary", "Radius", ""),
    angle("angle", "Start Angle", ""),
    angle("secondary", "Sweep", ""),
];

const RECT_FIELDS: &[ToolField] = &[
    length("primary", "Width", ""),
    length("secondary", "Height", ""),
];
const CIRCLE_FIELDS: &[ToolField] = &[length("primary", "Radius", "")];
const ELLIPSE_FIELDS: &[ToolField] = &[
    length("primary", "Major radius", ""),
    length("secondary", "Minor radius", ""),
];
const POLYGON_FIELDS: &[ToolField] = &[
    number("sides", "Sides", "6"),
    length("primary", "Radius", ""),
];
const ARC_SLOT_FIELDS: &[ToolField] = &[length("secondary", "Width", "")];
const TEXT_FONTS: &[&str] = &["Tahoma", "Arial", "Times New Roman"];
const TEXT_FIELDS: &[ToolField] = &[
    text("text", "Text", "Label"),
    choice("font", "Font", TEXT_FONTS),
    length("primary", "Height", "3.05 mm"),
    choice("text_style", "Style", TEXT_STYLES),
    angle("start_angle", "Start Angle", "0.00 deg"),
    number("stretch", "Stretch", "100"),
];
const EQUATION_FIELDS: &[ToolField] = &[
    text("text", "x(t); y(t)", "10 mm * t; 5 mm * sin(t)"),
    number("primary", "t min", "0"),
    number("secondary", "t max", "1"),
];
const SPLINE_FIT_METHODS: &[&str] = &["smooth", "chord", "sweet"];
const SPLINE_FIELDS: &[ToolField] = &[choice("fitMethod", "Fit method", SPLINE_FIT_METHODS)];
const FILLET_FIELDS: &[ToolField] = &[length("primary", "Radius", "2 mm")];
const CHAMFER_FIELDS: &[ToolField] = &[
    length("primary", "Distance", "2 mm"),
    length("secondary", "Second distance", ""),
    angle("angle", "Angle", ""),
];
const OFFSET_FIELDS: &[ToolField] = &[length("primary", "Distance", "2 mm")];
/// The angle is empty until the user gives the center.
const ROTATE_FIELDS: &[ToolField] = &[
    angle("primary", "Angle", ""),
    choice(
        "dimensions",
        "Relax Dimensions",
        &["Prompt", "Always", "Never", "If No Equation"],
    ),
    choice(
        "relations",
        "Break Constraints",
        &["Prompt", "Always", "Never"],
    ),
];
const SCALE_FIELDS: &[ToolField] = &[number("primary", "Factor", "2")];
const RECT_PATTERN_FIELDS: &[ToolField] = &[
    number("sides", "Columns", "2"),
    length("primary", "Column spacing", "10 mm"),
    number("rows", "Rows", "1"),
    length("secondary", "Row spacing", "10 mm"),
];
const CIRC_PATTERN_FIELDS: &[ToolField] = &[
    number("sides", "Count", "6"),
    angle("primary", "Angle", "360 deg"),
];
const BLOCK_NAME_FIELDS: &[ToolField] = &[text("text", "Block Name", "Block1")];
const FORMAT_FIELDS: &[ToolField] = &[
    choice("lineType", "Line type", LINE_TYPES),
    length("weight", "Line weight", ""),
    text("color", "Color (#RRGGBB or Default)", ""),
];
const REGION_FIELDS: &[ToolField] = &[number("profile", "Profile", "0")];
const DOCTOR_FIELDS: &[ToolField] = &[choice("check", "Check", SKETCH_CHECKS)];
const FRAME_FIELDS: &[ToolField] = &[
    number("sketch", "Sketch", ""),
    text("origin", "Origin (x,y,z or a point)", ""),
    text("axis", "Axis reference", ""),
    choice("frameAxis", "Sketch axis", &["X", "Y"]),
    choice("direction", "Direction", &["Forward", "Reverse"]),
];

/// The typed inputs of `kind`, in the order in which the command line fills them.
pub(crate) fn fields_for(kind: SketchToolKind) -> &'static [ToolField] {
    use SketchToolKind as K;
    match kind {
        K::Line | K::MidpointLine => AIMED_FIELDS,
        K::Rectangle | K::CenterRectangle => RECT_FIELDS,
        K::Circle => CIRCLE_FIELDS,
        K::Ellipse => ELLIPSE_FIELDS,
        K::Polygon => POLYGON_FIELDS,
        K::ThreePointRectangle
        | K::ThreePointCenterRectangle
        | K::StraightSlot
        | K::SlotOverall
        | K::SlotCenterPoint => AIMED_WIDTH_FIELDS,
        K::ThreePointArc => AIMED_ARC_FIELDS,
        K::CenterPointArc => CENTER_ARC_FIELDS,
        _ => modify_fields(kind),
    }
}

fn modify_fields(kind: SketchToolKind) -> &'static [ToolField] {
    use SketchToolKind as K;
    match kind {
        K::ArcSlot | K::SlotCenterPointArc => ARC_SLOT_FIELDS,
        K::Text => TEXT_FIELDS,
        K::EquationCurve => EQUATION_FIELDS,
        K::Fillet => FILLET_FIELDS,
        K::Chamfer => CHAMFER_FIELDS,
        K::Offset => OFFSET_FIELDS,
        K::Rotate => ROTATE_FIELDS,
        K::Scale => SCALE_FIELDS,
        K::RectangularPattern => RECT_PATTERN_FIELDS,
        K::CircularPattern => CIRC_PATTERN_FIELDS,
        K::CreateBlock | K::PlaceBlock => BLOCK_NAME_FIELDS,
        _ => inspect_fields(kind),
    }
}

/// An empty field of `Format` and of `EditCoordinateSystem` keeps what the sketch has.
fn inspect_fields(kind: SketchToolKind) -> &'static [ToolField] {
    use SketchToolKind as K;
    match kind {
        K::Format => FORMAT_FIELDS,
        K::Spline => SPLINE_FIELDS,
        K::RegionProperties => REGION_FIELDS,
        K::Doctor => DOCTOR_FIELDS,
        K::EditCoordinateSystem => FRAME_FIELDS,
        _ => &[],
    }
}

/// The picks that `kind` uses.
pub(crate) fn picks_for(kind: SketchToolKind) -> ToolPicks {
    use SketchToolKind as K;
    let picks = |entities, points, finishes| ToolPicks {
        entities,
        points,
        finishes,
    };
    match kind {
        K::Point | K::PlaceBlock => picks(0, 1, true),
        K::Text => picks(0, 1, false),
        K::Line | K::Spline | K::SplineControlVertex => picks(0, 2, false),
        K::ArcSlot | K::SlotCenterPointArc => picks(0, 4, true),
        K::EquationCurve | K::AutoDimension => picks(0, 0, false),
        _ if is_three_point_draw(kind) => picks(0, 3, true),
        _ => modify_picks(kind),
    }
}

fn is_three_point_draw(kind: SketchToolKind) -> bool {
    use SketchToolKind as K;
    matches!(
        kind,
        K::ThreePointRectangle
            | K::ThreePointCenterRectangle
            | K::ThreePointCircle
            | K::ThreePointArc
            | K::CenterPointArc
            | K::Ellipse
            | K::StraightSlot
            | K::SlotOverall
            | K::SlotCenterPoint
    )
}

fn modify_picks(kind: SketchToolKind) -> ToolPicks {
    use SketchToolKind as K;
    let (entities, points, finishes) = match kind {
        K::Fillet | K::Chamfer | K::BridgeCurve => (2, 0, true),
        K::TangentCircle => (3, 0, true),
        K::Trim | K::Extend | K::Split | K::SplineInsertPoint | K::ExplodeBlock => (1, 0, true),
        K::Move | K::Copy | K::Stretch => (1, 2, true),
        K::Rotate | K::Scale | K::CircularPattern => (1, 1, kind != K::CircularPattern),
        K::Mirror => (2, 0, false),
        K::Offset | K::ProjectGeometry | K::Construction | K::CreateBlock => (1, 0, false),
        K::RectangularPattern | K::Format => (1, 0, false),
        K::RegionProperties | K::Doctor | K::EditCoordinateSystem => (0, 0, false),
        _ => (0, 2, true),
    };
    ToolPicks {
        entities,
        points,
        finishes,
    }
}

/// The typed fields that replace the last points of a drawing tool, such as the radius of a circle.
pub(crate) fn typed_shape(kind: SketchToolKind) -> &'static [&'static str] {
    use SketchToolKind as K;
    match kind {
        K::Circle | K::Polygon => &["primary"],
        K::Rectangle | K::CenterRectangle | K::Ellipse => &["primary", "secondary"],
        _ => &[],
    }
}
