// SPDX-License-Identifier: GPL-2.0-only
//! A planar face as the profile of an extrusion (#4432).
//!
//! As in Inventor, the command draws the boundary of the face in a new sketch on that face. The
//! sketch and the extrusion are one change of the part, thus one Undo removes both.
use crate::{
    document::PartDocument,
    eval::{PartEvaluationService, default_part_policy},
    feature::sketch_prism::SketchPrismSelection,
    features::wire_helpers::{dto::decode_wire_ref, wire_err},
    tolerances::PLANARITY_SEW_TOL,
};
use oblikovati_foundation::{DomainError, PlanarArc, PlanarCurve, WorkPlaneFaceReference};
use oblikovati_sketch::{DocumentSketchId, Sketch2D, SketchEntityId};
use serde_json::{Value, json};

/// The argument that gives the reference key of a face in the place of a sketch.
pub(super) const ARGUMENT: &str = "profileFace";
const SUBJECT: &str = "extrude profileFace";

/// Give the arguments the sketch of a face when they name a face, and else do not change them.
pub(super) fn with_sketch_of_face(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> Result<Option<Value>, DomainError> {
    let Some(face) = args.get(ARGUMENT).and_then(Value::as_str) else {
        return Ok(None);
    };
    let key = decode_wire_ref(face, ARGUMENT)?;
    let (sketch, curves) = draw_boundary(doc, eval, key)?;
    let index = doc.sketches().wire_index(sketch).map_err(refuse)?;
    let mut args = args.clone();
    args["sketchIndex"] = json!(index);
    args["profileIndices"] = json!([profile_with(doc, sketch, curves)?]);
    Ok(Some(args))
}

/// The new sketch on the face, and the number of its curves.
fn draw_boundary(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    key: Vec<u8>,
) -> Result<(DocumentSketchId, usize), DomainError> {
    let face = WorkPlaneFaceReference::new(key.clone()).map_err(refuse)?;
    let name = format!("Sketch{}", doc.sketches().sketches().len() + 1);
    let sketch = doc.add_sketch_on_face(&name, face, Sketch2D::default())?;
    let part = eval.evaluate(doc)?;
    let plane = part.sketch_plane(doc, sketch).map_err(refuse)?;
    let curves = part.face_border_curves(&key, plane)?;
    let mut pen = BoundaryPen::new(doc);
    curves.iter().try_for_each(|curve| pen.draw(curve))?;
    let geometry = pen.geometry;
    doc.replace_sketch_geometry(sketch, geometry)?;
    Ok((sketch, curves.len()))
}

/// The region of the face has all curves of its boundary; a hole alone has only some of them.
fn profile_with(
    doc: &PartDocument,
    sketch: DocumentSketchId,
    curves: usize,
) -> Result<usize, DomainError> {
    let count = |region: &SketchPrismSelection| {
        region.outer.len() + region.holes.iter().map(Vec::len).sum::<usize>()
    };
    let regions = doc.discover_sketch_profiles(sketch, default_part_policy());
    let regions = regions.map_err(refuse)?;
    let regions: Vec<_> = regions.iter().map(|region| region.selection()).collect();
    let found = regions.iter().position(|region| count(region) == curves);
    found.ok_or_else(|| {
        let found: Vec<_> = regions.iter().map(count).collect();
        refuse(format!(
            "regions with {found:?} curves; expected one region with the {curves} edges of the face"
        ))
    })
}

fn refuse(cause: impl std::fmt::Display) -> DomainError {
    wire_err(SUBJECT, cause)
}

/// Draws the curves of a boundary. Curves that meet share their point, and each point is fixed.
struct BoundaryPen<'a> {
    doc: &'a mut PartDocument,
    geometry: Sketch2D,
    points: Vec<([f64; 2], SketchEntityId)>,
}

impl<'a> BoundaryPen<'a> {
    fn new(doc: &'a mut PartDocument) -> Self {
        Self {
            doc,
            geometry: Sketch2D::default(),
            points: Vec::new(),
        }
    }

    fn next(&mut self) -> Result<SketchEntityId, DomainError> {
        self.doc.allocate_id().map(SketchEntityId)
    }

    fn point(&mut self, at: [f64; 2]) -> Result<SketchEntityId, DomainError> {
        let is_here =
            |other: &[f64; 2]| (other[0] - at[0]).hypot(other[1] - at[1]) <= PLANARITY_SEW_TOL;
        if let Some((_, known)) = self.points.iter().find(|(other, _)| is_here(other)) {
            return Ok(*known);
        }
        let (point, ground) = (self.next()?, self.doc.allocate_id()?);
        self.geometry.add_point(point, at).map_err(refuse)?;
        let fixed = self.geometry.add_ground_point(ground, point);
        fixed.map_err(refuse)?;
        self.points.push((at, point));
        Ok(point)
    }

    fn draw(&mut self, curve: &PlanarCurve) -> Result<(), DomainError> {
        match curve {
            PlanarCurve::Segment { start, end } => {
                let ends = [self.point(*start)?, self.point(*end)?];
                let line = self.next()?;
                self.geometry.add_line(line, ends).map_err(refuse)
            }
            PlanarCurve::Arc(arc) => self.draw_conic(arc),
            PlanarCurve::Path(_) => Err(refuse_edge("a free curve")),
        }
    }

    fn draw_conic(&mut self, arc: &PlanarArc) -> Result<(), DomainError> {
        let is_round = arc.is_circular();
        if !is_round && !arc.is_closed() {
            return Err(refuse_edge("an elliptic arc"));
        }
        let (center, curve) = (self.point(arc.center)?, self.next()?);
        let geometry = &mut self.geometry;
        let drawn = match arc.is_closed() {
            true if is_round => geometry.add_circle(curve, center, arc.radii[0]),
            true => geometry.add_ellipse_xy(curve, center, arc.axis, arc.radii),
            false => return self.draw_arc(curve, center, arc),
        };
        drawn.map_err(refuse)
    }

    fn draw_arc(
        &mut self,
        curve: SketchEntityId,
        center: SketchEntityId,
        arc: &PlanarArc,
    ) -> Result<(), DomainError> {
        let [start, end] = [arc.start, arc.end()].map(|at| arc.point_at(at));
        let ends = [self.point(start)?, self.point(end)?];
        let drawn = self.geometry.add_arc(curve, center, ends, arc.sweep > 0.0);
        drawn.map_err(refuse)
    }
}

/// The public sketch has no curve that is equal to such an edge, and an approximation must not
/// give the size of a solid.
fn refuse_edge(found: &str) -> DomainError {
    refuse(format!(
        "an edge of the face is {found}; expected lines, circles, arcs, and complete ellipses"
    ))
}
