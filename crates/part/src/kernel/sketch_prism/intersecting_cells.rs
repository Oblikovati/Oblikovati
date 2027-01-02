// SPDX-License-Identifier: GPL-2.0-only
//! Convert one atomic planar face from an intersecting sketch into a single-cell `SketchProfile`.
use super::curve_pieces::SplitCurves;
use super::regions::{SketchRegionBoundary, SketchRegionCurveUse};
use super::*;
use crate::{
    feature::surfacing_feature::nurbs_from_bspline_curve,
    kernel::body_queries::nurbs_extract::edge_to_bspline_model,
    sketch::SketchEntityId,
    surfacing::{NurbsCurve3D, curve_tools::reverse_curve},
};
use martensite_tkbo::profile_extrusion::{
    ArcSense, ProfileCurve, ProfileCurveId, ProfileVertex, ProfileVertexId, SketchProfile,
};
use martensite_tkbrep::{
    brep_adaptor::BRepAdaptorCurve,
    brep_tools::{WireExplorer, outer_wire},
    topexp::Explorer,
    topods::{Edge, Face, Shape, Wire, edge, wire},
};
use martensite_tkg3d::{
    adaptor3d::Adaptor3dCurve,
    top_abs::{Orientation, ShapeEnum},
};
use martensite_tkmath::geom_abs::CurveType;

struct SampledWireEdge {
    edge: Edge,
    adaptor: BRepAdaptorCurve,
    first: f64,
    last: f64,
    start_pt: [f64; 2],
    end_pt: [f64; 2],
    reversed: bool,
}

pub(super) fn face_to_single_profile(
    atomic_face: &Face,
    source: &SketchProfile,
    split: &SplitCurves,
    weld: f64,
) -> Result<(SketchRegionBoundary, SketchProfile), EvaluationFailure> {
    let outer = outer_wire(atomic_face).map_err(|cause| cell_err("outer wire", cause))?;
    let mut builder = CellProfileBuilder::new(weld, split);
    let boundary = SketchRegionBoundary {
        outer: builder.add_wire(&outer)?,
        holes: collect_hole_wires(atomic_face, &outer, &mut builder)?,
    };
    Ok((boundary, builder.into_profile(source.plane)))
}

fn collect_hole_wires(
    atomic_face: &Face,
    outer: &Wire,
    builder: &mut CellProfileBuilder<'_>,
) -> Result<Vec<Vec<SketchRegionCurveUse>>, EvaluationFailure> {
    let mut holes = Vec::new();
    let mut explorer = Explorer::new(atomic_face.as_ref(), ShapeEnum::Wire, ShapeEnum::Shape)
        .map_err(|cause| cell_err("wire explorer", cause))?;
    while explorer.more() {
        let shape = explorer.current();
        if !shape.is_same(outer.as_ref()) {
            let hole = wire(shape).map_err(|cause| cell_err("hole wire", cause))?;
            holes.push(builder.add_wire(&hole)?);
        }
        explorer
            .next()
            .map_err(|cause| cell_err("next wire", cause))?;
    }
    Ok(holes)
}

struct CellProfileBuilder<'a> {
    split: &'a SplitCurves,
    weld: f64,
    next_vertex: u64,
    next_curve: u64,
    vertices: Vec<ProfileVertex>,
    curves: Vec<ProfileCurve>,
}

impl<'a> CellProfileBuilder<'a> {
    fn new(weld: f64, split: &'a SplitCurves) -> Self {
        Self {
            split,
            weld: weld.max(crate::tolerances::GEOMETRIC_COINCIDENCE_TOL),
            next_vertex: 1,
            next_curve: 1,
            vertices: Vec::new(),
            curves: Vec::new(),
        }
    }

    fn intern_vertex(&mut self, point: [f64; 2]) -> ProfileVertexId {
        for existing in &self.vertices {
            if (existing.point[0] - point[0]).hypot(existing.point[1] - point[1]) <= self.weld * 10.
            {
                return existing.id;
            }
        }
        let id = ProfileVertexId(self.next_vertex);
        self.next_vertex += 1;
        self.vertices.push(ProfileVertex { id, point });
        id
    }

    fn alloc_curve_id(&mut self) -> ProfileCurveId {
        let id = ProfileCurveId(self.next_curve);
        self.next_curve += 1;
        id
    }

    fn into_profile(
        self,
        plane: martensite_tkbo::profile_extrusion::ProfilePlane,
    ) -> SketchProfile {
        SketchProfile {
            plane,
            vertices: self.vertices,
            curves: self.curves,
        }
    }

    fn add_wire(&mut self, wire: &Wire) -> Result<Vec<SketchRegionCurveUse>, EvaluationFailure> {
        let mut uses = Vec::new();
        let mut exp = WireExplorer::with_wire(wire).map_err(|c| cell_err("wire explorer", c))?;
        while exp.more() {
            uses.push(self.add_wire_edge(exp.current())?);
            exp.next().map_err(|c| cell_err("next edge", c))?;
        }
        dedup_wire_uses(&mut uses);
        Ok(uses)
    }

    fn add_wire_edge(&mut self, shape: &Shape) -> Result<SketchRegionCurveUse, EvaluationFailure> {
        let native_edge = edge(shape).map_err(|cause| cell_err("wire edge", cause))?;
        let sampled = sample_wire_edge(native_edge)?;
        let parent = self.split.curve_of(shape).ok_or_else(|| {
            let (from, to) = (sampled.start_pt, sampled.end_pt);
            let msg = format!("edge from {from:?} to {to:?}: expected a piece of a sketch curve");
            Phase::Profile.refused(Kind::InvalidGeometry, Entity::Body, msg)
        })?;
        self.push_sampled_curve(&sampled)?;
        Ok(SketchRegionCurveUse {
            curve: SketchEntityId(parent.0),
            reversed: sampled.reversed,
        })
    }

    fn push_sampled_curve(&mut self, sampled: &SampledWireEdge) -> Result<(), EvaluationFailure> {
        let curve_id = self.alloc_curve_id();
        let kind = sampled
            .adaptor
            .get_type()
            .map_err(|cause| cell_err("curve type", cause))?;
        match kind {
            CurveType::Line => self.push_line(curve_id, sampled),
            CurveType::Circle => self.push_circle_or_arc(curve_id, sampled)?,
            _ => self.push_spline(curve_id, sampled)?,
        }
        Ok(())
    }

    /// A piece of an ellipse is an exact rational spline.
    fn push_spline(
        &mut self,
        id: ProfileCurveId,
        sampled: &SampledWireEdge,
    ) -> Result<(), EvaluationFailure> {
        let curve = oriented_spline(sampled)
            .map_err(|cause| Phase::Profile.refused(Kind::InvalidGeometry, Entity::Body, cause))?;
        let ends = [sampled.start_pt, sampled.end_pt].map(|point| self.intern_vertex(point));
        self.curves.push(spline_between(id, ends, curve));
        Ok(())
    }

    fn push_line(&mut self, id: ProfileCurveId, sampled: &SampledWireEdge) {
        let start = self.intern_vertex(sampled.start_pt);
        let end = self.intern_vertex(sampled.end_pt);
        self.curves.push(ProfileCurve::Line { id, start, end });
    }

    fn push_circle_or_arc(
        &mut self,
        id: ProfileCurveId,
        sampled: &SampledWireEdge,
    ) -> Result<(), EvaluationFailure> {
        let circle = sampled
            .adaptor
            .circle()
            .map_err(|cause| cell_err("edge circle", cause))?;
        let center = [circle.location().x(), circle.location().y()];
        if is_full_circle(sampled) {
            let radius = circle.radius();
            self.curves
                .push(ProfileCurve::Circle { id, center, radius });
            return Ok(());
        }
        self.push_arc(id, sampled, center, circle.axis().direction().z() >= 0.);
        Ok(())
    }

    fn push_arc(
        &mut self,
        id: ProfileCurveId,
        sampled: &SampledWireEdge,
        center: [f64; 2],
        z_pos: bool,
    ) {
        let start = self.intern_vertex(sampled.start_pt);
        let end = self.intern_vertex(sampled.end_pt);
        let sense = arc_sense(z_pos, sampled.reversed);
        self.curves.push(ProfileCurve::Arc {
            id,
            start,
            end,
            center,
            sense,
        });
    }
}

fn spline_between(
    id: ProfileCurveId,
    [start, end]: [ProfileVertexId; 2],
    curve: NurbsCurve3D,
) -> ProfileCurve {
    let poles = curve.control_points.iter().map(|&[x, y, _]| [x, y]);
    ProfileCurve::Spline {
        id,
        start,
        end,
        degree: curve.degree as u32,
        poles: poles.collect(),
        weights: curve.weights,
        knots: curve.knots,
    }
}

fn oriented_spline(sampled: &SampledWireEdge) -> Result<NurbsCurve3D, String> {
    let (first, last) = (sampled.first, sampled.last);
    let model = edge_to_bspline_model(&sampled.edge, &sampled.adaptor, first, last)?;
    let curve = nurbs_from_bspline_curve(&model).map_err(|cause| cause.to_string())?;
    Ok(match sampled.reversed {
        true => reverse_curve(&curve),
        false => curve,
    })
}

fn sample_wire_edge(native_edge: Edge) -> Result<SampledWireEdge, EvaluationFailure> {
    let adaptor = BRepAdaptorCurve::with_edge(&native_edge)
        .map_err(|cause| cell_err("edge adaptor", cause))?;
    let (first, last) = edge_param_bounds(&adaptor)?;
    let reversed = native_edge.orientation() == Orientation::Reversed;
    let (start_pt, end_pt) = oriented_endpoints(&adaptor, first, last, reversed)?;
    Ok(SampledWireEdge {
        edge: native_edge,
        adaptor,
        first,
        last,
        start_pt,
        end_pt,
        reversed,
    })
}

fn edge_param_bounds(adaptor: &BRepAdaptorCurve) -> Result<(f64, f64), EvaluationFailure> {
    let first = adaptor
        .first_parameter()
        .map_err(|cause| cell_err("first param", cause))?;
    let last = adaptor
        .last_parameter()
        .map_err(|cause| cell_err("last param", cause))?;
    Ok((first, last))
}

fn oriented_endpoints(
    adaptor: &BRepAdaptorCurve,
    first: f64,
    last: f64,
    reversed: bool,
) -> Result<([f64; 2], [f64; 2]), EvaluationFailure> {
    let p_first = eval_xy(adaptor, first, "edge start")?;
    let p_last = eval_xy(adaptor, last, "edge end")?;
    Ok(if reversed {
        (p_last, p_first)
    } else {
        (p_first, p_last)
    })
}

fn eval_xy(adaptor: &BRepAdaptorCurve, u: f64, label: &str) -> Result<[f64; 2], EvaluationFailure> {
    let p = adaptor.value(u).map_err(|cause| cell_err(label, cause))?;
    Ok([p.x(), p.y()])
}

fn is_full_circle(sampled: &SampledWireEdge) -> bool {
    (sampled.last - sampled.first - std::f64::consts::TAU).abs()
        <= crate::tolerances::COARSE_SOLVER_TOL
}

fn arc_sense(z_pos: bool, reversed: bool) -> ArcSense {
    if z_pos ^ reversed {
        ArcSense::CounterClockwise
    } else {
        ArcSense::Clockwise
    }
}

fn dedup_wire_uses(uses: &mut Vec<SketchRegionCurveUse>) {
    // Collapse seam-split sub-edges (e.g. a circle split at u = 0) into one authored curve use.
    uses.dedup_by_key(|item| item.curve);
    if uses.len() > 1 && uses.first().map(|item| item.curve) == uses.last().map(|item| item.curve) {
        uses.pop();
    }
}

fn cell_err(context: &str, cause: martensite_tkernel::standard::Failure) -> EvaluationFailure {
    Phase::Profile.native(Entity::Body, context.into(), cause)
}
