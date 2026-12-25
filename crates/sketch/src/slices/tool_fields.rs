// SPDX-License-Identifier: GPL-2.0-only
//! The inputs of each 2D sketch tool: its typed fields, and the picks that complete it.

use super::{SketchToolKind, doctor::SKETCH_CHECKS, tool_format::LINE_TYPES};
use oblikovati_foundation::Dimension;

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

/// The typed inputs of `kind`, in the order in which the command line fills them.
pub(crate) fn fields_for(kind: SketchToolKind) -> &'static [ToolField] {
    use SketchToolKind as K;
    match kind {
        K::Line | K::MidpointLine => AIMED_FIELDS,
        K::Rectangle | K::CenterRectangle => {
            const {
                &[
                    length("primary", "Width", ""),
                    length("secondary", "Height", ""),
                ]
            }
        }
        K::Circle => const { &[length("primary", "Radius", "")] },
        K::Ellipse => {
            const {
                &[
                    length("primary", "Major radius", ""),
                    length("secondary", "Minor radius", ""),
                ]
            }
        }
        K::Polygon => {
            const {
                &[
                    number("sides", "Sides", "6"),
                    length("primary", "Radius", ""),
                ]
            }
        }
        K::ThreePointRectangle
        | K::ThreePointCenterRectangle
        | K::StraightSlot
        | K::SlotOverall
        | K::SlotCenterPoint => AIMED_WIDTH_FIELDS,
        K::ThreePointArc => AIMED_ARC_FIELDS,
        K::ArcSlot | K::SlotCenterPointArc => const { &[length("secondary", "Width", "")] },
        K::Text => {
            const {
                &[
                    text("text", "Text", "Label"),
                    length("primary", "Height", "3.5 mm"),
                    choice("text_style", "Style", TEXT_STYLES),
                ]
            }
        }
        K::EquationCurve => {
            const {
                &[
                    text("text", "x(t); y(t)", "10 mm * t; 5 mm * sin(t)"),
                    number("primary", "t min", "0"),
                    number("secondary", "t max", "1"),
                ]
            }
        }
        _ => modify_fields(kind),
    }
}

fn modify_fields(kind: SketchToolKind) -> &'static [ToolField] {
    use SketchToolKind as K;
    match kind {
        K::Fillet => const { &[length("primary", "Radius", "2 mm")] },
        K::Chamfer => {
            const {
                &[
                    length("primary", "Distance", "2 mm"),
                    length("secondary", "Second distance", ""),
                ]
            }
        }
        K::Offset => const { &[length("primary", "Distance", "2 mm")] },
        K::Rotate => const { &[angle("primary", "Angle", "90 deg")] },
        K::Scale => const { &[number("primary", "Factor", "2")] },
        K::RectangularPattern => {
            const {
                &[
                    number("sides", "Columns", "2"),
                    length("primary", "Column spacing", "10 mm"),
                    number("rows", "Rows", "1"),
                    length("secondary", "Row spacing", "10 mm"),
                ]
            }
        }
        K::CircularPattern => {
            const {
                &[
                    number("sides", "Count", "6"),
                    angle("primary", "Angle", "360 deg"),
                ]
            }
        }
        K::CreateBlock | K::PlaceBlock => const { &[text("text", "Block Name", "Block1")] },
        _ => inspect_fields(kind),
    }
}

/// An empty field of `Format` and of `EditCoordinateSystem` keeps what the sketch has.
fn inspect_fields(kind: SketchToolKind) -> &'static [ToolField] {
    use SketchToolKind as K;
    match kind {
        K::Format => {
            const {
                &[
                    choice("lineType", "Line type", LINE_TYPES),
                    length("weight", "Line weight", ""),
                    text("color", "Color (#RRGGBB or Default)", ""),
                ]
            }
        }
        K::RegionProperties => const { &[number("profile", "Profile", "0")] },
        K::Doctor => const { &[choice("check", "Check", SKETCH_CHECKS)] },
        K::EditCoordinateSystem => {
            const {
                &[
                    number("sketch", "Sketch", ""),
                    text("origin", "Origin (x,y,z or a point)", ""),
                    text("axis", "Axis reference", ""),
                    choice("frameAxis", "Sketch axis", &["X", "Y"]),
                    choice("direction", "Direction", &["Forward", "Reverse"]),
                ]
            }
        }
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
        K::ThreePointRectangle
        | K::ThreePointCenterRectangle
        | K::ThreePointCircle
        | K::ThreePointArc
        | K::CenterPointArc
        | K::Ellipse
        | K::StraightSlot
        | K::SlotOverall
        | K::SlotCenterPoint => picks(0, 3, true),
        K::ArcSlot | K::SlotCenterPointArc => picks(0, 4, true),
        K::EquationCurve | K::AutoDimension => picks(0, 0, false),
        _ => modify_picks(kind),
    }
}

fn modify_picks(kind: SketchToolKind) -> ToolPicks {
    use SketchToolKind as K;
    let (entities, points, finishes) = match kind {
        K::Fillet | K::Chamfer | K::BridgeCurve => (2, 0, true),
        K::TangentCircle => (3, 0, true),
        K::Trim | K::Extend | K::Split | K::ExplodeBlock => (1, 0, true),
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
