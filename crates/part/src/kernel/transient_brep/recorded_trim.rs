// SPDX-License-Identifier: GPL-2.0-only
//! Faces whose loops record a parameter curve for each edge use.
//!
//! A seam needs two parameter curves on one edge and a pole needs an edge without a 3D curve.
//! A wire of 3D edges cannot give these, so such a face takes the recorded trim as it is (#4388).
use super::nurbs::build_bspline_curve2d;
use crate::{
    feature::non_parametric_base::{BrepEdgeUseModel, BrepFaceModel, BsplineCurve2dModel},
    tolerances::{CONFUSION_TOL, DEFAULT_MAX_TOL_CM},
};
use martensite_tkbrep::{
    brep::{BRepBuilder, BRepTool},
    topods::{Edge, Face, Vertex, Wire},
};
use martensite_tkernel::standard::{Failure, Handle};
use martensite_tkg2d::geom2d::Geom2dCurve;
use martensite_tkg3d::{geom::GeomSurface, top_abs::Orientation};
use martensite_tktopalgo::brep_lib::same_parameter_edge;
use std::collections::BTreeMap;

/// The edge index of a use at a pole, where the surface has an edge but space has only a point.
pub(crate) const POLE_EDGE: i32 = -1;

/// The parameter curves of one edge on one face: with the edge, and against it.
type SidePcurves = [Option<Handle<dyn Geom2dCurve>>; 2];

pub(super) struct RecordedTrim<'a> {
    pub(super) face: &'a BrepFaceModel,
    pub(super) surface: &'a Handle<dyn GeomSurface>,
    pub(super) edges: &'a [Edge],
    pub(super) vertices: &'a [Vertex],
}

impl RecordedTrim<'_> {
    /// Tell if each use of a curved face names its edge and its parameter curve.
    /// Example: `RecordedTrim::is_complete(face, edges.len())`.
    pub(super) fn is_complete(face: &BrepFaceModel, edge_count: usize) -> bool {
        let shared = |u: &BrepEdgeUseModel| usize::try_from(u.edge).is_ok_and(|i| i < edge_count);
        let mut uses = face.loops.iter().flat_map(|lp| &lp.uses).peekable();
        face.surface.kind != "plane"
            && uses.clone().any(shared)
            && uses.all(|u| u.pcurve.is_some() && (u.edge == POLE_EDGE || shared(u)))
    }

    /// Build the face before its orientation in the shell. Example: `trim.build()?`.
    pub(super) fn build(&self) -> Result<Face, String> {
        let builder = BRepBuilder::default();
        let mut face = Face::default();
        builder
            .make_face_on_surface(&mut face, self.surface, CONFUSION_TOL)
            .map_err(text)?;
        self.attach_pcurves(&face)?;
        for lp in &self.face.loops {
            let wire = self.wire(&lp.uses, &face)?;
            builder.add(&mut face, &wire).map_err(text)?;
        }
        Ok(face)
    }

    /// Recorded uses follow the face in the shell; the builder needs them on the bare surface.
    fn against_surface(&self, u: &BrepEdgeUseModel) -> bool {
        u.opposed != self.face.param_reversed
    }

    fn attach_pcurves(&self, face: &Face) -> Result<(), String> {
        let mut sides: BTreeMap<i32, SidePcurves> = BTreeMap::new();
        let uses = self.face.loops.iter().flat_map(|lp| &lp.uses);
        for u in uses.filter(|u| u.edge != POLE_EDGE) {
            let pcurve = pcurve_on_range(recorded(u)?, &self.edges[u.edge as usize])?;
            let side = usize::from(self.against_surface(u));
            if sides.entry(u.edge).or_default()[side]
                .replace(pcurve)
                .is_some()
            {
                return Err(format!(
                    "edge {} has two uses in the same direction: expected one for each side of a seam",
                    u.edge
                ));
            }
        }
        sides
            .iter()
            .try_for_each(|(index, pcurves)| self.attach_sides(*index, pcurves, face))
    }

    fn attach_sides(&self, index: i32, sides: &SidePcurves, face: &Face) -> Result<(), String> {
        let builder = BRepBuilder::default();
        let edge = &self.edges[index as usize];
        match sides {
            [Some(with), Some(against)] => {
                builder.update_edge_pcurves_on_face(edge, (with, against), face, CONFUSION_TOL)
            }
            [Some(one), None] | [None, Some(one)] => {
                builder.update_edge_pcurve_on_face(edge, one, face, CONFUSION_TOL)
            }
            [None, None] => Ok(()),
        }
        .map_err(text)?;
        certify_pcurves(&builder, edge, index)
    }

    fn wire(&self, uses: &[BrepEdgeUseModel], face: &Face) -> Result<Wire, String> {
        let builder = BRepBuilder::default();
        let mut wire = Wire::default();
        builder.make_wire(&mut wire);
        for u in uses {
            let orientation = match self.against_surface(u) {
                true => Orientation::Reversed,
                false => Orientation::Forward,
            };
            let edge = match u.edge {
                POLE_EDGE => self.pole_edge(recorded(u)?, face)?,
                shared => self.edges[shared as usize].clone(),
            };
            builder
                .add(&mut wire, &edge.oriented(orientation))
                .map_err(text)?;
        }
        Ok(wire)
    }

    fn pole_edge(&self, pcurve: &BsplineCurve2dModel, face: &Face) -> Result<Edge, String> {
        let (builder, vertex) = (BRepBuilder::default(), self.pole_vertex(pcurve)?);
        let (first, last) = knot_range(pcurve)?;
        let pcurve = build_bspline_curve2d(pcurve)?;
        let mut edge = Edge::default();
        builder.make_edge(&mut edge).map_err(text)?;
        builder
            .update_edge_pcurve_on_face(&edge, &pcurve, face, CONFUSION_TOL)
            .map_err(text)?;
        builder
            .add(&mut edge, &vertex.oriented(Orientation::Forward))
            .map_err(text)?;
        builder
            .add(&mut edge, &vertex.oriented(Orientation::Reversed))
            .map_err(text)?;
        builder
            .range_on_face(&edge, face, first, last)
            .map_err(text)?;
        builder.degenerated(&edge, true).map_err(text)?;
        Ok(edge)
    }

    /// The definition vertex at the pole that the parameter curve runs along.
    fn pole_vertex(&self, pcurve: &BsplineCurve2dModel) -> Result<&Vertex, String> {
        let uv = pcurve.poles[0];
        let surface = self.surface.get().ok_or("expected a surface")?;
        let pole = surface.d0(uv.x, uv.y).map_err(text)?;
        let gap = |vertex: &&Vertex| {
            BRepTool::pnt(vertex).map_or(f64::INFINITY, |position| position.distance(&pole))
        };
        self.vertices
            .iter()
            .min_by(|a, b| gap(a).total_cmp(&gap(b)))
            .filter(|nearest| gap(nearest) <= DEFAULT_MAX_TOL_CM)
            .ok_or_else(|| {
                let pole = pole.coordinates();
                format!("surface pole {pole:?}: expected a vertex within {DEFAULT_MAX_TOL_CM} cm")
            })
    }
}

fn recorded(u: &BrepEdgeUseModel) -> Result<&BsplineCurve2dModel, String> {
    u.pcurve
        .as_ref()
        .ok_or_else(|| format!("use of edge {}: expected a pcurve", u.edge))
}

fn knot_range(pcurve: &BsplineCurve2dModel) -> Result<(f64, f64), String> {
    let ends = pcurve.knots.first().zip(pcurve.knots.last());
    let (first, last) = ends.ok_or("pcurve knots []: expected at least two knots")?;
    Ok((*first, *last))
}

/// Move the knots of the parameter curve to the range of the 3D curve.
fn pcurve_on_range(
    pcurve: &BsplineCurve2dModel,
    edge: &Edge,
) -> Result<Handle<dyn Geom2dCurve>, String> {
    let (first, last) = BRepTool::range(edge).map_err(text)?;
    let (from, to) = knot_range(pcurve)?;
    let scale = (last - first) / (to - from);
    let mut moved = pcurve.clone();
    for knot in &mut moved.knots {
        // The end knots land on the range exactly, so the ends of the two curves agree.
        *knot = match *knot {
            k if k == from => first,
            k if k == to => last,
            k => first + (k - from) * scale,
        };
    }
    build_bspline_curve2d(&moved)
}

/// Measure the parameter curves against the 3D curve and refuse a curve of another edge.
fn certify_pcurves(builder: &BRepBuilder, edge: &Edge, index: i32) -> Result<(), String> {
    builder.same_parameter(edge, false).map_err(text)?;
    same_parameter_edge(edge, CONFUSION_TOL).map_err(text)?;
    let achieved = BRepTool::edge_tolerance(edge).map_err(text)?;
    let follows = BRepTool::same_parameter(edge).map_err(text)?;
    if !follows || achieved > DEFAULT_MAX_TOL_CM {
        return Err(format!(
            "edge {index} does not follow its pcurve (tolerance {achieved} cm): expected at most {DEFAULT_MAX_TOL_CM} cm"
        ));
    }
    Ok(())
}

fn text(cause: Failure) -> String {
    cause.to_string()
}
