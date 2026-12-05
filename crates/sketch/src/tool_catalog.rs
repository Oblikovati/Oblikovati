// SPDX-License-Identifier: GPL-2.0-only
//! Exhaustive `SketchToolKind` enum and metadata catalog for all 26 sketch tools.

use oblikovati_command_core::CustomViewId;
use serde::{Deserialize, Serialize};

/// Exhaustive 2D sketch geometry, modify, block, and pattern tool kinds.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum SketchToolKind {
    Line,
    MidpointLine,
    Rectangle,
    CenterRectangle,
    ThreePointRectangle,
    ThreePointCenterRectangle,
    Circle,
    ThreePointCircle,
    ThreePointArc,
    CenterPointArc,
    Point,
    Ellipse,
    Fillet,
    Split,
    Offset,
    Polygon,
    StraightSlot,
    ArcSlot,
    Spline,
    Text,
    ProjectGeometry,
    CreateBlock,
    PlaceBlock,
    ExplodeBlock,
    RectangularPattern,
    Move,
}

impl SketchToolKind {
    pub const ALL: &'static [Self] = &[
        Self::Line,
        Self::MidpointLine,
        Self::Rectangle,
        Self::CenterRectangle,
        Self::ThreePointRectangle,
        Self::ThreePointCenterRectangle,
        Self::Circle,
        Self::ThreePointCircle,
        Self::ThreePointArc,
        Self::CenterPointArc,
        Self::Point,
        Self::Ellipse,
        Self::Fillet,
        Self::Split,
        Self::Offset,
        Self::Polygon,
        Self::StraightSlot,
        Self::ArcSlot,
        Self::Spline,
        Self::Text,
        Self::ProjectGeometry,
        Self::CreateBlock,
        Self::PlaceBlock,
        Self::ExplodeBlock,
        Self::RectangularPattern,
        Self::Move,
    ];
}

pub(crate) struct SketchToolMeta {
    pub(crate) id: &'static str,
    pub(crate) display_name: &'static str,
    pub(crate) panel: &'static str,
    pub(crate) alias: &'static str,
    pub(crate) word: &'static str,
    pub(crate) chord: Option<&'static str>,
    pub(crate) wire_method: &'static str,
    pub(crate) supports_dimension_box: bool,
    pub(crate) custom_view: Option<CustomViewId>,
}

macro_rules! meta {
    ($id:literal, $name:literal, $panel:literal, $alias:literal, $word:literal, $chord:expr, $wire:literal, $dim:expr, $view:expr) => {
        SketchToolMeta {
            id: $id,
            display_name: $name,
            panel: $panel,
            alias: $alias,
            word: $word,
            chord: $chord,
            wire_method: $wire,
            supports_dimension_box: $dim,
            custom_view: $view,
        }
    };
}

pub(crate) fn tool_meta(kind: SketchToolKind) -> SketchToolMeta {
    match kind {
        SketchToolKind::Line => meta!(
            "Sketch.Line",
            "Line",
            "Create",
            "L",
            "LINE",
            Some("Shift+L"),
            "sketch.addEntity",
            true,
            None
        ),
        SketchToolKind::MidpointLine => meta!(
            "Sketch.MidpointLine",
            "Midpoint Line",
            "Create",
            "ML",
            "MIDLINE",
            Some("Alt+L"),
            "sketch.addEntity",
            true,
            None
        ),
        SketchToolKind::Rectangle => meta!(
            "Sketch.Rectangle",
            "Two Point Rectangle",
            "Create",
            "REC",
            "RECTANGLE",
            Some("Shift+R"),
            "sketch.addEntity",
            true,
            None
        ),
        SketchToolKind::CenterRectangle => meta!(
            "Sketch.CenterRectangle",
            "Two Point Center Rectangle",
            "Create",
            "CREC",
            "CENTERRECT",
            None,
            "sketch.addEntity",
            true,
            None
        ),
        SketchToolKind::ThreePointRectangle => meta!(
            "Sketch.ThreePointRectangle",
            "Three Point Rectangle",
            "Create",
            "3REC",
            "RECT3",
            None,
            "sketch.addEntity",
            true,
            None
        ),
        SketchToolKind::ThreePointCenterRectangle => meta!(
            "Sketch.ThreePointCenterRectangle",
            "Three Point Center Rectangle",
            "Create",
            "3CREC",
            "CRECT3",
            None,
            "sketch.addEntity",
            true,
            None
        ),
        SketchToolKind::Circle => meta!(
            "Sketch.Circle",
            "Center Point Circle",
            "Create",
            "C",
            "CIRCLE",
            Some("Shift+C"),
            "sketch.addEntity",
            true,
            None
        ),
        SketchToolKind::ThreePointCircle => meta!(
            "Sketch.ThreePointCircle",
            "Three Point Circle",
            "Create",
            "3C",
            "CIRCLE3",
            None,
            "sketch.addEntity",
            true,
            None
        ),
        SketchToolKind::ThreePointArc => meta!(
            "Sketch.ThreePointArc",
            "Three Point Arc",
            "Create",
            "A",
            "ARC",
            Some("Shift+A"),
            "sketch.addEntity",
            true,
            None
        ),
        SketchToolKind::CenterPointArc => meta!(
            "Sketch.CenterPointArc",
            "Center Point Arc",
            "Create",
            "CA",
            "CENTERARC",
            None,
            "sketch.addEntity",
            true,
            None
        ),
        SketchToolKind::Point => meta!(
            "Sketch.Point",
            "Point",
            "Create",
            "PT",
            "POINT",
            Some("Shift+P"),
            "sketch.addEntity",
            false,
            None
        ),
        SketchToolKind::Ellipse => meta!(
            "Sketch.Ellipse",
            "Ellipse",
            "Create",
            "EL",
            "ELLIPSE",
            Some("Shift+E"),
            "sketch.addEntity",
            true,
            None
        ),
        SketchToolKind::Fillet => meta!(
            "Sketch.Fillet",
            "Sketch Fillet",
            "Create",
            "SF",
            "SKETCHFILLET",
            Some("Shift+F"),
            "sketch.addEntity",
            true,
            None
        ),
        SketchToolKind::Split => meta!(
            "Sketch.Split",
            "Split",
            "Modify",
            "SP",
            "SPLIT",
            Some("Shift+X"),
            "sketch.split",
            false,
            None
        ),
        SketchToolKind::Offset => meta!(
            "Sketch.Offset",
            "Offset",
            "Modify",
            "OF",
            "OFFSET",
            Some("Shift+O"),
            "sketch.offset",
            true,
            None
        ),
        SketchToolKind::Polygon => meta!(
            "Sketch.Polygon",
            "Polygon",
            "Create",
            "PL",
            "POLYGON",
            Some("Alt+P"),
            "sketch.addEntity",
            true,
            None
        ),
        SketchToolKind::StraightSlot => meta!(
            "Sketch.StraightSlot",
            "Straight Slot",
            "Create",
            "SL",
            "SLOT",
            Some("Alt+S"),
            "sketch.addEntity",
            true,
            None
        ),
        SketchToolKind::ArcSlot => meta!(
            "Sketch.ArcSlot",
            "Arc Slot",
            "Create",
            "ASL",
            "ARCSLOT",
            None,
            "sketch.addEntity",
            true,
            None
        ),
        SketchToolKind::Spline => meta!(
            "Sketch.Spline",
            "Spline",
            "Create",
            "SPL",
            "SPLINE",
            Some("Shift+S"),
            "sketch.addEntity",
            false,
            None
        ),
        SketchToolKind::Text => meta!(
            "Sketch.Text",
            "Text",
            "Create",
            "TX",
            "TEXT",
            Some("Shift+T"),
            "sketch.addText",
            false,
            Some(CustomViewId::SketchRichText)
        ),
        SketchToolKind::ProjectGeometry => meta!(
            "Sketch.ProjectGeometry",
            "Project Geometry",
            "Create",
            "PG",
            "PROJECT",
            Some("Shift+G"),
            "sketch.projectGeometry",
            false,
            None
        ),
        SketchToolKind::CreateBlock => meta!(
            "Sketch.CreateBlock",
            "Create Block",
            "Layout",
            "CB",
            "CREATEBLOCK",
            None,
            "sketch.createBlock",
            false,
            None
        ),
        SketchToolKind::PlaceBlock => meta!(
            "Sketch.PlaceBlock",
            "Place Block",
            "Layout",
            "PB",
            "PLACEBLOCK",
            None,
            "sketch.placeBlock",
            false,
            None
        ),
        SketchToolKind::ExplodeBlock => meta!(
            "Sketch.ExplodeBlock",
            "Explode Block",
            "Layout",
            "EB",
            "EXPLODEBLOCK",
            None,
            "sketch.explodeBlock",
            false,
            None
        ),
        SketchToolKind::RectangularPattern => meta!(
            "Sketch.RectangularPattern",
            "Rectangular Pattern",
            "Pattern",
            "RPAT",
            "SKETCHPATTERN",
            None,
            "sketch.addPattern",
            true,
            None
        ),
        SketchToolKind::Move => meta!(
            "Sketch.Move",
            "Move",
            "Modify",
            "MV",
            "MOVE",
            Some("Shift+M"),
            "sketch.transform",
            true,
            None
        ),
    }
}
