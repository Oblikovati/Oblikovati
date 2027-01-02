// SPDX-License-Identifier: GPL-2.0-only
//! Convert one atomic planar face from an intersecting sketch into a single-cell `SketchProfile`.
use super::regions::{SketchRegionBoundary, SketchRegionCurveUse};
use super::*;
use crate::sketch::SketchEntityId;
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
use std::collections::BTreeMap;

struct SampledWireEdge {
    adaptor: BRepAdaptorCurve,
    first: f64,
    last: f64,
    mid: [f64; 2],
    start_pt: [f64; 2],
    end_pt: [f64; 2],
    reversed: bool,
}

pub(super) fn face_to_single_profile(
    atomic_face: &Face,
    source: &SketchProfile,
    source_vertices: &BTreeMap<ProfileVertexId, [f64; 2]>,
    weld: f64,
) -> Result<Option<(SketchRegionBoundary, SketchProfile)>, EvaluationFailure> {
    let outer = outer_wire(atomic_face).map_err(|cause| cell_err("outer wire", cause))?;
    let mut builder = CellProfileBuilder::new(weld);
    let Some(outer_uses) = builder.add_wire(&outer, &source.curves, source_vertices)? else {
        return Ok(None);
    };
    let holes = collect_hole_wires(atomic_face, &outer, &mut builder, (source, source_vertices))?;
    let boundary = SketchRegionBoundary {
        outer: outer_uses,
        holes,
    };
    Ok(Some((boundary, builder.into_profile(source.plane))))
}

fn collect_hole_wires(
    atomic_face: &Face,
    outer: &Wire,
    builder: &mut CellProfileBuilder,
    (source, source_vertices): (&SketchProfile, &BTreeMap<ProfileVertexId, [f64; 2]>),
) -> Result<Vec<Vec<SketchRegionCurveUse>>, EvaluationFailure> {
    let mut holes = Vec::new();
    let mut explorer = Explorer::new(atomic_face.as_ref(), ShapeEnum::Wire, ShapeEnum::Shape)
        .map_err(|cause| cell_err("wire explorer", cause))?;
    while explorer.more() {
        let shape = explorer.current();
        if let Some(uses) = maybe_add_hole_wire(shape, outer, builder, source, source_vertices)? {
            holes.push(uses);
        }
        explorer
            .next()
            .map_err(|cause| cell_err("next wire", cause))?;
    }
    Ok(holes)
}

fn maybe_add_hole_wire(
    shape: &Shape,
    outer: &Wire,
    builder: &mut CellProfileBuilder,
    source: &SketchProfile,
    source_vertices: &BTreeMap<ProfileVertexId, [f64; 2]>,
) -> Result<Option<Vec<SketchRegionCurveUse>>, EvaluationFailure> {
    if shape.is_same(outer.as_ref()) {
        return Ok(None);
    }
    let hole_wire = wire(shape).map_err(|cause| cell_err("hole wire", cause))?;
    builder.add_wire(&hole_wire, &source.curves, source_vertices)
}

struct CellProfileBuilder {
    weld: f64,
    next_vertex: u64,
    next_curve: u64,
    vertices: Vec<ProfileVertex>,
    curves: Vec<ProfileCurve>,
}

impl CellProfileBuilder {
    fn new(weld: f64) -> Self {
        Self {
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

    fn add_wire(
        &mut self,
        wire: &Wire,
        source_curves: &[ProfileCurve],
        source_vertices: &BTreeMap<ProfileVertexId, [f64; 2]>,
    ) -> Result<Option<Vec<SketchRegionCurveUse>>, EvaluationFailure> {
        let mut uses = Vec::new();
        let mut exp = WireExplorer::with_wire(wire).map_err(|c| cell_err("wire explorer", c))?;
        while exp.more() {
            let Some(item) = self.add_wire_edge(exp.current(), source_curves, source_vertices)?
            else {
                return Ok(None);
            };
            uses.push(item);
            exp.next().map_err(|c| cell_err("next edge", c))?;
        }
        dedup_wire_uses(&mut uses);
        Ok((!uses.is_empty()).then_some(uses))
    }

    fn add_wire_edge(
        &mut self,
        shape: &Shape,
        source_curves: &[ProfileCurve],
        source_vertices: &BTreeMap<ProfileVertexId, [f64; 2]>,
    ) -> Result<Option<SketchRegionCurveUse>, EvaluationFailure> {
        let native_edge = edge(shape).map_err(|cause| cell_err("wire edge", cause))?;
        let sampled = sample_wire_edge(&native_edge)?;
        let parent = match_parent_curve(sampled.mid, source_curves, source_vertices);
        if !self.push_sampled_curve(&sampled)? {
            return Ok(None);
        }
        Ok(Some(SketchRegionCurveUse {
            curve: SketchEntityId(parent.0),
            reversed: sampled.reversed,
        }))
    }

    fn push_sampled_curve(&mut self, sampled: &SampledWireEdge) -> Result<bool, EvaluationFailure> {
        let curve_id = self.alloc_curve_id();
        let kind = sampled
            .adaptor
            .get_type()
            .map_err(|cause| cell_err("curve type", cause))?;
        match kind {
            CurveType::Line => self.push_line(curve_id, sampled),
            CurveType::Circle => self.push_circle_or_arc(curve_id, sampled)?,
            _ => return Ok(false),
        }
        Ok(true)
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

fn sample_wire_edge(native_edge: &Edge) -> Result<SampledWireEdge, EvaluationFailure> {
    let adaptor = BRepAdaptorCurve::with_edge(native_edge)
        .map_err(|cause| cell_err("edge adaptor", cause))?;
    let (first, last) = edge_param_bounds(&adaptor)?;
    let mid = eval_xy(&adaptor, 0.5 * (first + last), "edge midpoint")?;
    let reversed = native_edge.orientation() == Orientation::Reversed;
    let (start_pt, end_pt) = oriented_endpoints(&adaptor, first, last, reversed)?;
    Ok(SampledWireEdge {
        adaptor,
        first,
        last,
        mid,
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

fn match_parent_curve(
    point: [f64; 2],
    curves: &[ProfileCurve],
    vertices: &BTreeMap<ProfileVertexId, [f64; 2]>,
) -> ProfileCurveId {
    curves
        .iter()
        .filter_map(|curve| curve_distance(point, curve, vertices))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map_or(ProfileCurveId(0), |(id, _)| id)
}

fn curve_distance(
    point: [f64; 2],
    curve: &ProfileCurve,
    vertices: &BTreeMap<ProfileVertexId, [f64; 2]>,
) -> Option<(ProfileCurveId, f64)> {
    match curve {
        ProfileCurve::Line { id, start, end } => {
            let (&a, &b) = (vertices.get(start)?, vertices.get(end)?);
            Some((*id, point_to_segment_distance(point, a, b)))
        }
        ProfileCurve::Circle { id, center, radius } => {
            Some((*id, radial_distance(point, *center, *radius)))
        }
        ProfileCurve::Arc {
            id, start, center, ..
        } => Some((*id, arc_distance(point, *start, *center, vertices)?)),
        _ => None,
    }
}

fn arc_distance(
    point: [f64; 2],
    start: ProfileVertexId,
    center: [f64; 2],
    vertices: &BTreeMap<ProfileVertexId, [f64; 2]>,
) -> Option<f64> {
    let &a = vertices.get(&start)?;
    let radius = (a[0] - center[0]).hypot(a[1] - center[1]);
    Some(radial_distance(point, center, radius))
}

fn radial_distance(point: [f64; 2], center: [f64; 2], radius: f64) -> f64 {
    ((point[0] - center[0]).hypot(point[1] - center[1]) - radius).abs()
}

fn point_to_segment_distance(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len_sq = dx * dx + dy * dy;
    if len_sq <= crate::tolerances::SQUARED_PARAMETRIC_TOL {
        return (p[0] - a[0]).hypot(p[1] - a[1]);
    }
    let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / len_sq).clamp(0., 1.);
    let proj = [a[0] + t * dx, a[1] + t * dy];
    (p[0] - proj[0]).hypot(p[1] - proj[1])
}

fn cell_err(context: &str, cause: martensite_tkernel::standard::Failure) -> EvaluationFailure {
    Phase::Profile.native(Entity::Body, context.into(), cause)
}
