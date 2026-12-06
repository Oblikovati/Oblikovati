// SPDX-License-Identifier: GPL-2.0-only
//! Static command, Ribbon, alias, shortcut, and wire metadata for all 27 2D sketch tools.

use super::SketchToolKind;
use oblikovati_api::wire::*;

/// Declarative metadata for one [`SketchToolKind`] vertical slice.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ToolMeta {
    pub command_id: &'static str,
    pub label: &'static str,
    pub category: &'static str,
    pub primary_word: &'static str,
    pub aliases: &'static [&'static str],
    pub syntax: &'static str,
    pub prompt: &'static str,
    pub options: &'static [&'static str],
    pub default_chord: Option<&'static str>,
    pub wire_method: &'static str,
    pub wire_desc: &'static str,
    pub supports_dim_input: bool,
}

const LINE_META: ToolMeta = ToolMeta {
    command_id: "Sketch.Line",
    label: "Line",
    category: "Create",
    primary_word: "LINE",
    aliases: &["L"],
    syntax: "LINE <x,y> <x,y> [Arc | Close | Undo]",
    prompt: "Specify line start point or enter coordinates",
    options: &["Arc", "Close", "Undo"],
    default_chord: Some("Shift+L"),
    wire_method: METHOD_SKETCH_ADD_ENTITY,
    wire_desc: "Add sketch line entity",
    supports_dim_input: true,
};

const MIDPOINT_LINE_META: ToolMeta = ToolMeta {
    command_id: "Sketch.MidpointLine",
    label: "Midpoint Line",
    category: "Create",
    primary_word: "MIDPOINTLINE",
    aliases: &["ML"],
    syntax: "MIDPOINTLINE <mid_x,y> <end_x,y>",
    prompt: "Specify midpoint of symmetric line",
    options: &["Length", "Undo"],
    default_chord: None,
    wire_method: METHOD_SKETCH_ADD_ENTITY,
    wire_desc: "Add midpoint-symmetric sketch line",
    supports_dim_input: true,
};

const RECTANGLE_META: ToolMeta = ToolMeta {
    command_id: "Sketch.Rectangle",
    label: "Two Point Rectangle",
    category: "Create",
    primary_word: "RECTANGLE",
    aliases: &["REC", "RECT"],
    syntax: "RECTANGLE <x1,y1> <x2,y2>",
    prompt: "Specify first rectangle corner",
    options: &["Center", "ThreePoint"],
    default_chord: Some("Shift+R"),
    wire_method: METHOD_SKETCH_RECTANGLE,
    wire_desc: "Create two-point sketch rectangle",
    supports_dim_input: true,
};

const CENTER_RECT_META: ToolMeta = ToolMeta {
    command_id: "Sketch.Rectangle.Center",
    label: "Two Point Center Rectangle",
    category: "Create",
    primary_word: "CENTERRECTANGLE",
    aliases: &["CREC"],
    syntax: "CENTERRECTANGLE <cx,cy> <width> <height>",
    prompt: "Specify rectangle center point",
    options: &["Corner"],
    default_chord: None,
    wire_method: METHOD_SKETCH_RECTANGLE,
    wire_desc: "Create center-point sketch rectangle",
    supports_dim_input: true,
};

const THREE_PT_RECT_META: ToolMeta = ToolMeta {
    command_id: "Sketch.Rectangle.ThreePoint",
    label: "Three Point Rectangle",
    category: "Create",
    primary_word: "RECTANGLE3P",
    aliases: &["REC3"],
    syntax: "RECTANGLE3P <p1> <p2> <p3>",
    prompt: "Specify first corner of oriented rectangle",
    options: &["Width", "Height"],
    default_chord: None,
    wire_method: METHOD_SKETCH_RECTANGLE,
    wire_desc: "Create three-point oriented rectangle",
    supports_dim_input: true,
};

const THREE_PT_CENTER_RECT_META: ToolMeta = ToolMeta {
    command_id: "Sketch.Rectangle.ThreePointCenter",
    label: "Three Point Center Rectangle",
    category: "Create",
    primary_word: "CENTERRECTANGLE3P",
    aliases: &["CREC3"],
    syntax: "CENTERRECTANGLE3P <center> <edge_mid> <corner>",
    prompt: "Specify center of oriented rectangle",
    options: &["Width", "Height"],
    default_chord: None,
    wire_method: METHOD_SKETCH_RECTANGLE,
    wire_desc: "Create three-point center rectangle",
    supports_dim_input: true,
};

const CIRCLE_META: ToolMeta = ToolMeta {
    command_id: "Sketch.Circle",
    label: "Center Point Circle",
    category: "Create",
    primary_word: "CIRCLE",
    aliases: &["C"],
    syntax: "CIRCLE <cx,cy> <radius>",
    prompt: "Specify circle center point",
    options: &["Diameter", "ThreePoint"],
    default_chord: Some("Shift+C"),
    wire_method: METHOD_SKETCH_ADD_ENTITY,
    wire_desc: "Add sketch circle entity",
    supports_dim_input: true,
};

const THREE_PT_CIRCLE_META: ToolMeta = ToolMeta {
    command_id: "Sketch.Circle.ThreePoint",
    label: "Three Point Circle",
    category: "Create",
    primary_word: "CIRCLE3P",
    aliases: &["C3"],
    syntax: "CIRCLE3P <p1> <p2> <p3>",
    prompt: "Specify first point on circle",
    options: &["Radius"],
    default_chord: None,
    wire_method: METHOD_SKETCH_ADD_ENTITY,
    wire_desc: "Add three-point sketch circle",
    supports_dim_input: true,
};

const THREE_PT_ARC_META: ToolMeta = ToolMeta {
    command_id: "Sketch.Arc",
    label: "Three Point Arc",
    category: "Create",
    primary_word: "ARC",
    aliases: &["A"],
    syntax: "ARC <start> <end> <mid>",
    prompt: "Specify arc start point",
    options: &["Center", "Radius"],
    default_chord: Some("Shift+A"),
    wire_method: METHOD_SKETCH_ADD_ENTITY,
    wire_desc: "Add three-point sketch arc",
    supports_dim_input: true,
};

const CENTER_ARC_META: ToolMeta = ToolMeta {
    command_id: "Sketch.Arc.CenterPoint",
    label: "Center Point Arc",
    category: "Create",
    primary_word: "CENTERARC",
    aliases: &["CA"],
    syntax: "CENTERARC <center> <start> <end>",
    prompt: "Specify arc center point",
    options: &["Radius", "Angle"],
    default_chord: None,
    wire_method: METHOD_SKETCH_ADD_ENTITY,
    wire_desc: "Add center-point sketch arc",
    supports_dim_input: true,
};

const POINT_META: ToolMeta = ToolMeta {
    command_id: "Sketch.Point",
    label: "Point",
    category: "Create",
    primary_word: "POINT",
    aliases: &["PO"],
    syntax: "POINT <x,y>",
    prompt: "Specify sketch point coordinates",
    options: &["CenterPoint"],
    default_chord: None,
    wire_method: METHOD_SKETCH_ADD_ENTITY,
    wire_desc: "Add sketch point entity",
    supports_dim_input: false,
};

const ELLIPSE_META: ToolMeta = ToolMeta {
    command_id: "Sketch.Ellipse",
    label: "Ellipse",
    category: "Create",
    primary_word: "ELLIPSE",
    aliases: &["EL"],
    syntax: "ELLIPSE <cx,cy> <major> <minor>",
    prompt: "Specify ellipse center point",
    options: &["Major", "Minor"],
    default_chord: None,
    wire_method: METHOD_SKETCH_ADD_ENTITY,
    wire_desc: "Add sketch ellipse entity",
    supports_dim_input: true,
};

const FILLET_META: ToolMeta = ToolMeta {
    command_id: "Sketch.Fillet",
    label: "Fillet",
    category: "Modify",
    primary_word: "FILLET",
    aliases: &["FIL"],
    syntax: "FILLET <radius> <entity1> <entity2>",
    prompt: "Select first curve for sketch fillet",
    options: &["Radius", "Equal"],
    default_chord: Some("Shift+F"),
    wire_method: METHOD_SKETCH_ADD_ENTITY,
    wire_desc: "Create tangent sketch fillet arc",
    supports_dim_input: true,
};

const CHAMFER_META: ToolMeta = ToolMeta {
    command_id: "Sketch.Chamfer",
    label: "Chamfer",
    category: "Modify",
    primary_word: "CHAMFER",
    aliases: &["CHA"],
    syntax: "CHAMFER <distance> <entity1> <entity2>",
    prompt: "Select first curve for sketch chamfer",
    options: &["Distance", "Angle"],
    default_chord: None,
    wire_method: METHOD_SKETCH_ADD_ENTITY,
    wire_desc: "Create sketch chamfer bevel",
    supports_dim_input: true,
};

const SPLIT_META: ToolMeta = ToolMeta {
    command_id: "Sketch.Split",
    label: "Split",
    category: "Modify",
    primary_word: "SPLIT",
    aliases: &["BR"],
    syntax: "SPLIT <entity> <x,y>",
    prompt: "Select sketch curve to split",
    options: &["Done"],
    default_chord: Some("Shift+X"),
    wire_method: METHOD_SKETCH_ADD_ENTITY,
    wire_desc: "Split sketch curve at intersection",
    supports_dim_input: false,
};

const OFFSET_META: ToolMeta = ToolMeta {
    command_id: "Sketch.Offset",
    label: "Offset",
    category: "Modify",
    primary_word: "OFFSET",
    aliases: &["OFF", "O"],
    syntax: "OFFSET <entity> <distance>",
    prompt: "Select sketch curve or loop to offset",
    options: &["Distance", "LoopSelect"],
    default_chord: Some("Shift+O"),
    wire_method: METHOD_SKETCH_OFFSET,
    wire_desc: "Offset sketch curve or loop",
    supports_dim_input: true,
};

const POLYGON_META: ToolMeta = ToolMeta {
    command_id: "Sketch.Polygon",
    label: "Polygon",
    category: "Create",
    primary_word: "POLYGON",
    aliases: &["POL"],
    syntax: "POLYGON <sides> <cx,cy> <radius>",
    prompt: "Specify polygon center point",
    options: &["Inscribed", "Circumscribed", "Sides"],
    default_chord: None,
    wire_method: METHOD_SKETCH_ADD_ENTITY,
    wire_desc: "Create regular sketch polygon",
    supports_dim_input: true,
};

const STRAIGHT_SLOT_META: ToolMeta = ToolMeta {
    command_id: "Sketch.Slot",
    label: "Center to Center Slot",
    category: "Create",
    primary_word: "SLOT",
    aliases: &["CSLOT"],
    syntax: "SLOT <c1> <c2> <width>",
    prompt: "Specify first slot arc center",
    options: &["Overall", "Width"],
    default_chord: None,
    wire_method: METHOD_SKETCH_ADD_ENTITY,
    wire_desc: "Create straight center-to-center slot",
    supports_dim_input: true,
};

const ARC_SLOT_META: ToolMeta = ToolMeta {
    command_id: "Sketch.Slot.Arc",
    label: "Three Point Arc Slot",
    category: "Create",
    primary_word: "ARCSLOT",
    aliases: &["ASLOT"],
    syntax: "ARCSLOT <p1> <p2> <mid> <width>",
    prompt: "Specify first arc slot center",
    options: &["CenterPoint", "Width"],
    default_chord: None,
    wire_method: METHOD_SKETCH_ADD_ENTITY,
    wire_desc: "Create curved arc slot",
    supports_dim_input: true,
};

const SPLINE_META: ToolMeta = ToolMeta {
    command_id: "Sketch.Spline",
    label: "Interpolation Spline",
    category: "Create",
    primary_word: "SPLINE",
    aliases: &["SPL"],
    syntax: "SPLINE <p1> <p2> [p3 ...] [Close | Done]",
    prompt: "Specify spline fit point",
    options: &["ControlVertex", "Close", "Done"],
    default_chord: None,
    wire_method: METHOD_SKETCH_ADD_ENTITY,
    wire_desc: "Create sketch interpolation spline",
    supports_dim_input: false,
};

const TEXT_META: ToolMeta = ToolMeta {
    command_id: "Sketch.Text",
    label: "Text",
    category: "Create",
    primary_word: "TEXT",
    aliases: &["TXT"],
    syntax: "TEXT <x,y> <content>",
    prompt: "Specify text anchor or edit rich text panel",
    options: &["Font", "Height"],
    default_chord: None,
    wire_method: METHOD_SKETCH_ADD_TEXT,
    wire_desc: "Create rich sketch text box",
    supports_dim_input: false,
};

const PROJECT_META: ToolMeta = ToolMeta {
    command_id: "Sketch.ProjectGeometry",
    label: "Project Geometry",
    category: "Create",
    primary_word: "PROJECTGEOMETRY",
    aliases: &["PROJ"],
    syntax: "PROJECTGEOMETRY <ref_id>",
    prompt: "Select model edge, vertex, or sketch curve to project",
    options: &["CutEdges", "Silhouette", "Done"],
    default_chord: None,
    wire_method: METHOD_SKETCH_PROJECT,
    wire_desc: "Project geometry into active sketch",
    supports_dim_input: false,
};

const CREATE_BLOCK_META: ToolMeta = ToolMeta {
    command_id: "Sketch.CreateBlock",
    label: "Create Block",
    category: "Layout",
    primary_word: "CREATEBLOCK",
    aliases: &["BLK"],
    syntax: "CREATEBLOCK <name> <x,y>",
    prompt: "Select geometry and specify block insertion point",
    options: &["Name", "InsertPoint"],
    default_chord: None,
    wire_method: METHOD_SKETCH_BLOCK_DEFINITION_CREATE,
    wire_desc: "Create sketch block definition",
    supports_dim_input: false,
};

const PLACE_BLOCK_META: ToolMeta = ToolMeta {
    command_id: "Sketch.PlaceBlock",
    label: "Place Block",
    category: "Layout",
    primary_word: "PLACEBLOCK",
    aliases: &["PBLK"],
    syntax: "PLACEBLOCK <name> <x,y>",
    prompt: "Specify block placement point",
    options: &["Rotate", "Done"],
    default_chord: None,
    wire_method: METHOD_SKETCH_ADD_BLOCK_INSTANCE,
    wire_desc: "Place sketch block instance",
    supports_dim_input: false,
};

const EXPLODE_BLOCK_META: ToolMeta = ToolMeta {
    command_id: "Sketch.ExplodeBlock",
    label: "Explode Block",
    category: "Layout",
    primary_word: "EXPLODEBLOCK",
    aliases: &["EBLK"],
    syntax: "EXPLODEBLOCK <instance_id>",
    prompt: "Select sketch block instance to explode",
    options: &["Done"],
    default_chord: None,
    wire_method: METHOD_SKETCH_EXPLODE_BLOCK_INSTANCE,
    wire_desc: "Explode sketch block instance",
    supports_dim_input: false,
};

const RECT_PATTERN_META: ToolMeta = ToolMeta {
    command_id: "Sketch.RectangularPattern",
    label: "Rectangular Pattern",
    category: "Pattern",
    primary_word: "SKETCHPATTERN",
    aliases: &["RPAT"],
    syntax: "SKETCHPATTERN <count> <spacing>",
    prompt: "Select sketch geometry for rectangular pattern",
    options: &["Count", "Spacing", "Direction2"],
    default_chord: None,
    wire_method: METHOD_SKETCH_ADD_PATTERN,
    wire_desc: "Create rectangular sketch pattern",
    supports_dim_input: true,
};

const MOVE_META: ToolMeta = ToolMeta {
    command_id: "Sketch.Move",
    label: "Move",
    category: "Modify",
    primary_word: "MOVE",
    aliases: &["MV"],
    syntax: "MOVE <dx,dy>",
    prompt: "Select sketch geometry and base point to move",
    options: &["Copy", "PreciseInput"],
    default_chord: None,
    wire_method: METHOD_SKETCH_COMMIT_MOVE,
    wire_desc: "Move selected sketch entities",
    supports_dim_input: true,
};

const ALL_TOOL_META: [ToolMeta; 27] = [
    LINE_META,
    MIDPOINT_LINE_META,
    RECTANGLE_META,
    CENTER_RECT_META,
    THREE_PT_RECT_META,
    THREE_PT_CENTER_RECT_META,
    CIRCLE_META,
    THREE_PT_CIRCLE_META,
    THREE_PT_ARC_META,
    CENTER_ARC_META,
    POINT_META,
    ELLIPSE_META,
    FILLET_META,
    CHAMFER_META,
    SPLIT_META,
    OFFSET_META,
    POLYGON_META,
    STRAIGHT_SLOT_META,
    ARC_SLOT_META,
    SPLINE_META,
    TEXT_META,
    PROJECT_META,
    CREATE_BLOCK_META,
    PLACE_BLOCK_META,
    EXPLODE_BLOCK_META,
    RECT_PATTERN_META,
    MOVE_META,
];

pub(crate) fn meta_for(kind: SketchToolKind) -> &'static ToolMeta {
    &ALL_TOOL_META[kind as usize]
}
