// SPDX-License-Identifier: GPL-2.0-only
//! The exact borders of the letters of a sketch text, for the profile of a feature (#4426).
use super::{
    BRepAdaptorCurve, Explorer, ShapeEnum, TextPlacement, draw_text, place_samples, topods,
    vertical_shift, working_em,
};
use crate::kernel::planar_curve::sketch::text_font_file::drawable_style;
use crate::sketch::SketchText2D;
use martensite_tkbrep::brep_tools::{WireExplorer, outer_wire};
use martensite_tkernel::standard::Failure;
use martensite_tkg3d::{adaptor3d::Adaptor3dCurve, top_abs::Orientation};
use martensite_tkmath::geom_abs::CurveType;

/// The poles of a line, or of one quadratic or cubic Bezier curve.
pub(crate) type TextEdge = Vec<[f64; 2]>;
/// A closed border; each edge starts where the edge before it stops.
pub(crate) type TextLoop = Vec<TextEdge>;

/// Read each filled area of the letters: its outer border first, then its holes.
/// Example: the letter `O` gives one area with two borders.
pub(crate) fn text_areas(
    text: &SketchText2D,
    anchor: [f64; 2],
) -> Result<Vec<Vec<TextLoop>>, String> {
    let style = drawable_style(text)?;
    if text.geometry_path.is_some() {
        return Err("a text along a curve: expected a text on a straight line".into());
    }
    if style.content.trim().is_empty() {
        return Err(format!("content {:?}: expected letters", style.content));
    }
    let shape = draw_text(&style, working_em(&style, anchor, 1.0)?, 1.0)?.letters;
    let placement = TextPlacement {
        anchor,
        shift: vertical_shift(&shape, &style.v_align.0)?,
        rotation: style.rotation,
    };
    let mut faces = Explorer::new(&shape, ShapeEnum::Face, ShapeEnum::Shape).map_err(native)?;
    let mut areas = Vec::new();
    while faces.more() {
        areas.push(face_loops(faces.current(), placement)?);
        faces.next().map_err(native)?;
    }
    Ok(areas)
}

fn native(cause: Failure) -> String {
    cause.to_string()
}

fn face_loops(face: &topods::Shape, placement: TextPlacement) -> Result<Vec<TextLoop>, String> {
    let outer = outer_wire(&topods::face(face).map_err(native)?).map_err(native)?;
    let mut loops = vec![wire_loop(&outer, placement)?];
    let mut wires = Explorer::new(face, ShapeEnum::Wire, ShapeEnum::Shape).map_err(native)?;
    while wires.more() {
        let wire = topods::wire(wires.current()).map_err(native)?;
        if !wire.is_same(&outer) {
            loops.push(wire_loop(&wire, placement)?);
        }
        wires.next().map_err(native)?;
    }
    Ok(loops)
}

fn wire_loop(wire: &topods::Wire, placement: TextPlacement) -> Result<TextLoop, String> {
    let mut edges = WireExplorer::with_wire(wire).map_err(native)?;
    let mut border = Vec::new();
    while edges.more() {
        let poles = edge_poles(edges.current())?;
        border.push(place_samples(poles, placement)?);
        edges.next().map_err(native)?;
    }
    Ok(border)
}

/// The end points and end tangents fix a Bezier curve of degree two or three without an error,
/// also when the edge is only a part of the curve of the font.
fn edge_poles(edge: &topods::Edge) -> Result<TextEdge, String> {
    let curve = BRepAdaptorCurve::with_edge(edge).map_err(native)?;
    let kind = curve.get_type().map_err(native)?;
    let degree = match kind {
        CurveType::Line => 1,
        CurveType::BezierCurve => curve.degree().map_err(native)?,
        _ => 0,
    };
    let first = curve.first_parameter().map_err(native)?;
    let last = curve.last_parameter().map_err(native)?;
    let (start, leaving) = curve.d1(first).map_err(native)?;
    let (end, arriving) = curve.d1(last).map_err(native)?;
    let step = (last - first) / f64::from(degree.max(1));
    let (start, end) = ([start.x(), start.y()], [end.x(), end.y()]);
    let after = [start[0] + leaving.x() * step, start[1] + leaving.y() * step];
    let before = [end[0] - arriving.x() * step, end[1] - arriving.y() * step];
    let mut poles = match degree {
        1 => vec![start, end],
        2 => vec![start, after, end],
        3 => vec![start, after, before, end],
        _ => {
            return Err(format!(
                "letter border {kind:?} of degree {degree}: expected a line, or a Bezier curve of degree two or three"
            ));
        }
    };
    if edge.orientation() == Orientation::Reversed {
        poles.reverse();
    }
    Ok(poles)
}
