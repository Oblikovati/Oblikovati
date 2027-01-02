// SPDX-License-Identifier: GPL-2.0-only
//! The panel values of a feature that a subdivision tool made (#4405).
use super::{
    super::{
        freeform_edits::parts::{CagePart, edit_of, source_ids},
        panel_parts::{number, shown_choice},
    },
    panel::{PLANES, SMOOTH_MODES, WELDS, fields as f},
    request::KEEPS_SOURCE,
    show_targets::{
        curve_values, cut_points, extrusion_values, form_values, surface_values, symmetry_values,
    },
    table::SUBDIV_TOOLS,
    tool_args::SHARPEST,
};
use crate::{
    feature::surfacing_feature::{CageEdit, CagePick, CageTool, SurfacingFeatureDefinition},
    features::spec::prelude::*,
    surfacing::subd::{
        BevelWidth, CageSmoothing, EdgeBevel, EdgeInsertion, EdgePlane, HoleFill, VertexWeld,
    },
};

pub(super) type Shown = Vec<(&'static str, PanelValue)>;

pub(super) fn show(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some((cage, CageEdit::Tool { applied })) = edit_of(def) else {
        return InitialPanelValues::new();
    };
    let (name, mut shown) = tool(cage, &applied.tool);
    shown.push((f::OPERATION, shown_choice(SUBDIV_TOOLS, name)));
    let keeps = cage.replaced_source().is_none();
    if let Some(piece) = applied.piece {
        let source = if keeps { KEEPS_SOURCE } else { "replace" };
        shown.push((f::PIECE, PanelValue::Text(format!("{piece} {source}"))));
    }
    let looped = if name == "planarize" {
        f::PLANAR_LOOP
    } else {
        f::EDGE_LOOP
    };
    shown.push((looped, PanelValue::Toggle(applied.picks_loops)));
    InitialPanelValues::from_iter(shown.into_iter().map(|(id, value)| (id.to_owned(), value)))
}

fn tool(cage: &SurfacingFeatureDefinition, tool: &CageTool) -> (&'static str, Shown) {
    let (name, edges, mut shown) = match tool {
        CageTool::Bevel { edges, bevel } => ("bevel", edges, bevel_values(*bevel)),
        CageTool::Crease { edges, sharpness } => {
            let shown = number(*sharpness * SHARPEST);
            ("crease", edges, vec![(f::SHARPNESS, shown)])
        }
        CageTool::FillHole { edges, fill } => ("fillHole", edges, vec![fill_mode(*fill)]),
        CageTool::InsertEdge { edges, insertion } => {
            ("insertEdge", edges, insertion_values(*insertion))
        }
        CageTool::Planarize { edges, plane } => ("planarize", edges, plane_values(*plane)),
        CageTool::Unweld { edges } => ("unweld", edges, Vec::new()),
        other => return form_tool(cage, other),
    };
    shown.push((f::EDGES, CagePart::Edge.shown_of(cage, edges)));
    (name, shown)
}

fn fill_mode(fill: HoleFill) -> (&'static str, PanelValue) {
    let text = match fill {
        HoleFill::Single => "Single Face",
        HoleFill::Several => "Multiple Faces",
    };
    (f::FILL_MODE, choice_value(text))
}

fn form_tool(cage: &SurfacingFeatureDefinition, tool: &CageTool) -> (&'static str, Shown) {
    let on_faces = |faces: &[CagePick]| (f::FACES, CagePart::Face.shown_of(cage, faces));
    match tool {
        CageTool::Delete { faces } => ("delete", vec![on_faces(faces)]),
        CageTool::Extract { faces } => ("extract", vec![on_faces(faces)]),
        CageTool::Extrude { .. } => ("extrude", extrusion_values(cage, tool)),
        CageTool::Cut { path } => ("cut", vec![cut_points(cage, path)]),
        CageTool::AlignToCurve { .. } => ("alignToCurve", curve_values(cage, tool)),
        CageTool::AlignToSurface { .. } => ("alignToSurface", surface_values(cage, tool)),
        CageTool::SymmetryAlign { tolerance_cm } => {
            ("symmetryAlign", symmetry_values(cage, *tolerance_cm))
        }
        CageTool::Thicken { .. } => ("thicken", thicken_values(cage, tool)),
        CageTool::Smooth { .. } => ("smooth", smooth_values(cage, tool)),
        other => two_sides(cage, other),
    }
}

fn smooth_values(cage: &SurfacingFeatureDefinition, tool: &CageTool) -> Shown {
    let CageTool::Smooth {
        vertices,
        mode,
        strength,
    } = tool
    else {
        return Vec::new();
    };
    vec![
        (f::VERTICES, CagePart::Vertex.shown_of(cage, vertices)),
        smooth_mode(*mode),
        (f::STRENGTH, number(*strength)),
    ]
}

fn smooth_mode(mode: CageSmoothing) -> (&'static str, PanelValue) {
    let name = match mode {
        CageSmoothing::Smooth => "smooth",
        CageSmoothing::Relax => "relax",
    };
    (f::SMOOTH_MODE, shown_choice(SMOOTH_MODES, name))
}

pub(super) fn shown_bodies(cage: &SurfacingFeatureDefinition) -> (&'static str, PanelValue) {
    let bodies = source_ids(cage).into_iter();
    let bodies = bodies.map(|id| format!("freeform/{id}")).collect();
    (f::BODIES, sel_val(bodies))
}

fn thicken_values(cage: &SurfacingFeatureDefinition, tool: &CageTool) -> Shown {
    let CageTool::Thicken {
        thickness_cm,
        has_creases,
    } = tool
    else {
        return Vec::new();
    };
    vec![
        shown_bodies(cage),
        (f::THICKNESS, expr_val(*thickness_cm, "cm")),
        (f::CREASE_EDGES, PanelValue::Toggle(*has_creases)),
    ]
}

fn two_sides(cage: &SurfacingFeatureDefinition, tool: &CageTool) -> (&'static str, Shown) {
    let edges = |sides| shown_sides(cage, (CagePart::Edge, EDGE_SIDES), sides);
    let (shown, form) = match tool {
        CageTool::Weld { sides, weld } => {
            let weld = weld_values(*weld).into_iter().collect();
            return ("weld", [edges(sides), weld].concat());
        }
        CageTool::BridgeFaces { sides, rows, form } => {
            let faces = shown_sides(cage, (CagePart::Face, FACE_SIDES), sides);
            (bridge(faces, "Faces", *rows), form)
        }
        CageTool::BridgeEdges { sides, rows, form } => (bridge(edges(sides), "Edges", *rows), form),
        _ => return ("bridge", Vec::new()),
    };
    ("bridge", [shown, form_values(cage, *form)].concat())
}

const EDGE_SIDES: [&str; 2] = [f::EDGES, f::OTHER_EDGES];
const FACE_SIDES: [&str; 2] = [f::FACES, f::OTHER_FACES];

fn shown_sides(
    cage: &SurfacingFeatureDefinition,
    (part, fields): (CagePart, [&'static str; 2]),
    sides: &[Vec<CagePick>; 2],
) -> Shown {
    let sides = fields.into_iter().zip(sides);
    sides
        .map(|(field, side)| (field, part.shown_of(cage, side)))
        .collect()
}

fn bridge(mut sides: Shown, type_name: &str, rows: usize) -> Shown {
    sides.push((f::PICK_TYPE, choice_value(type_name)));
    sides.push((f::DIVISIONS, number(rows as f64)));
    sides
}

fn bevel_values(bevel: EdgeBevel) -> Shown {
    let mut shown = vec![
        (f::DIVISIONS, number(bevel.divisions as f64)),
        (f::CROWN, number(bevel.crown)),
    ];
    shown.extend(match bevel.width {
        BevelWidth::DistanceCm(width) => [
            (f::OFFSET_MODE, choice_value("Distance")),
            (f::BEVEL_WIDTH, expr_val(width, "cm")),
        ],
        BevelWidth::Relative(share) => [
            (f::OFFSET_MODE, choice_value("Relative")),
            (f::BEVEL_SHARE, number(share)),
        ],
    });
    shown
}

fn insertion_values(insertion: EdgeInsertion) -> Shown {
    let crosses = ["Parallel Edges", "Perpendicular"][usize::from(insertion.crosses)];
    let sides = ["Single", "Both"][usize::from(insertion.is_on_both_sides)];
    let (offset, place) = match insertion.distance_cm {
        Some(distance) => (
            "Distance",
            (f::PARAMETER_DISTANCE, expr_val(distance, "cm")),
        ),
        None => ("Relative", (f::PARAMETER, number(insertion.location))),
    };
    vec![
        (f::INSERT_MODE, choice_value(crosses)),
        (f::SIDES_MODE, choice_value(sides)),
        (f::PICK_LOOP, PanelValue::Toggle(!insertion.is_in_one_face)),
        (f::EDGE_FLOW, PanelValue::Toggle(insertion.keeps_surface)),
        (f::INSERT_OFFSET, choice_value(offset)),
        place,
    ]
}

fn plane_values(plane: EdgePlane) -> Shown {
    let name = match plane.normal {
        None => "fit",
        Some([1.0, 0.0, 0.0]) => "x",
        Some([0.0, 1.0, 0.0]) => "y",
        Some([0.0, 0.0, 1.0]) => "z",
        Some(_) => "view",
    };
    let projection = ["Closest", "Adaptive"][usize::from(plane.is_adaptive)];
    let mut shown = vec![
        (f::PLANE_TYPE, shown_choice(PLANES, name)),
        (f::PROJECTION, choice_value(projection)),
        (f::LOCK_ENDS, PanelValue::Toggle(plane.locks_ends)),
    ];
    if let Some(normal) = plane.normal {
        let text = normal.map(|part| part.to_string()).join(",");
        shown.push((f::VIEW, PanelValue::Text(text)));
    }
    shown
}

fn weld_values(weld: VertexWeld) -> Shown {
    let choice = |name| (f::WELD_TYPE, shown_choice(WELDS, name));
    match weld {
        VertexWeld::ToLast => vec![choice("target")],
        VertexWeld::ToMiddle => vec![choice("midpoint")],
        VertexWeld::Within { tolerance_cm } => vec![
            choice("tolerance"),
            (f::WELD_TOLERANCE, expr_val(tolerance_cm, "cm")),
        ],
    }
}
