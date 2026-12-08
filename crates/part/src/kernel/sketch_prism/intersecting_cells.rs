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
    topods::{Face, Wire, edge, wire},
};
use martensite_tkg3d::{
    adaptor3d::Adaptor3dCurve,
    top_abs::{Orientation, ShapeEnum},
};
use martensite_tkmath::geom_abs::CurveType;
use std::collections::BTreeMap;

pub(super) fn face_to_single_profile(
    atomic_face: &Face,
    source: &SketchProfile,
    source_vertices: &BTreeMap<ProfileVertexId, [f64; 2]>,
    weld: f64,
) -> Result<Option<(SketchRegionBoundary, SketchProfile)>, EvaluationFailure> {
    let outer = outer_wire(atomic_face)
        .map_err(|cause| Phase::Profile.native(Entity::Body, "outer wire".into(), cause))?;
    let mut builder = CellProfileBuilder::new(weld);
    let Some(outer_uses) = builder.add_wire(&outer, &source.curves, source_vertices)? else {
        return Ok(None);
    };
    let mut holes = Vec::new();
    let mut explorer = Explorer::new(atomic_face.as_ref(), ShapeEnum::Wire, ShapeEnum::Shape)
        .map_err(|cause| Phase::Profile.native(Entity::Body, "wire explorer".into(), cause))?;
    while explorer.more() {
        let shape = explorer.current();
        if !shape.is_same(outer.as_ref()) {
            let hole_wire = wire(shape)
                .map_err(|cause| Phase::Profile.native(Entity::Body, "hole wire".into(), cause))?;
            if let Some(hole_uses) =
                builder.add_wire(&hole_wire, &source.curves, source_vertices)?
            {
                holes.push(hole_uses);
            }
        }
        explorer
            .next()
            .map_err(|cause| Phase::Profile.native(Entity::Body, "next wire".into(), cause))?;
    }
    Ok(Some((
        SketchRegionBoundary {
            outer: outer_uses,
            holes,
        },
        SketchProfile {
            plane: source.plane,
            vertices: builder.vertices,
            curves: builder.curves,
        },
    )))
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

    fn add_wire(
        &mut self,
        wire: &Wire,
        source_curves: &[ProfileCurve],
        source_vertices: &BTreeMap<ProfileVertexId, [f64; 2]>,
    ) -> Result<Option<Vec<SketchRegionCurveUse>>, EvaluationFailure> {
        let mut uses = Vec::new();
        let mut explorer = WireExplorer::with_wire(wire)
            .map_err(|cause| Phase::Profile.native(Entity::Body, "wire explorer".into(), cause))?;
        while explorer.more() {
            let native_edge = edge(explorer.current())
                .map_err(|cause| Phase::Profile.native(Entity::Body, "wire edge".into(), cause))?;
            let adaptor = BRepAdaptorCurve::with_edge(&native_edge).map_err(|cause| {
                Phase::Profile.native(Entity::Body, "edge adaptor".into(), cause)
            })?;
            let first = adaptor.first_parameter().map_err(|cause| {
                Phase::Profile.native(Entity::Body, "first param".into(), cause)
            })?;
            let last = adaptor
                .last_parameter()
                .map_err(|cause| Phase::Profile.native(Entity::Body, "last param".into(), cause))?;
            let mid = adaptor.value(0.5 * (first + last)).map_err(|cause| {
                Phase::Profile.native(Entity::Body, "edge midpoint".into(), cause)
            })?;
            let p_first = adaptor
                .value(first)
                .map_err(|cause| Phase::Profile.native(Entity::Body, "edge start".into(), cause))?;
            let p_last = adaptor
                .value(last)
                .map_err(|cause| Phase::Profile.native(Entity::Body, "edge end".into(), cause))?;
            let reversed = native_edge.orientation() == Orientation::Reversed;
            let (start_pt, end_pt) = if reversed {
                ([p_last.x(), p_last.y()], [p_first.x(), p_first.y()])
            } else {
                ([p_first.x(), p_first.y()], [p_last.x(), p_last.y()])
            };
            let parent = match_parent_curve([mid.x(), mid.y()], source_curves, source_vertices);
            let curve_id = self.alloc_curve_id();
            match adaptor
                .get_type()
                .map_err(|cause| Phase::Profile.native(Entity::Body, "curve type".into(), cause))?
            {
                CurveType::Line => {
                    let start = self.intern_vertex(start_pt);
                    let end = self.intern_vertex(end_pt);
                    self.curves.push(ProfileCurve::Line {
                        id: curve_id,
                        start,
                        end,
                    });
                }
                CurveType::Circle => {
                    let circle = adaptor.circle().map_err(|cause| {
                        Phase::Profile.native(Entity::Body, "edge circle".into(), cause)
                    })?;
                    let center = [circle.location().x(), circle.location().y()];
                    if (last - first - std::f64::consts::TAU).abs()
                        <= crate::tolerances::COARSE_SOLVER_TOL
                    {
                        self.curves.push(ProfileCurve::Circle {
                            id: curve_id,
                            center,
                            radius: circle.radius(),
                        });
                    } else {
                        let start = self.intern_vertex(start_pt);
                        let end = self.intern_vertex(end_pt);
                        let z_pos = circle.axis().direction().z() >= 0.;
                        let sense = if z_pos ^ reversed {
                            ArcSense::CounterClockwise
                        } else {
                            ArcSense::Clockwise
                        };
                        self.curves.push(ProfileCurve::Arc {
                            id: curve_id,
                            start,
                            end,
                            center,
                            sense,
                        });
                    }
                }
                _ => return Ok(None),
            }
            uses.push(SketchRegionCurveUse {
                curve: SketchEntityId(parent.0),
                reversed,
            });
            explorer
                .next()
                .map_err(|cause| Phase::Profile.native(Entity::Body, "next edge".into(), cause))?;
        }
        // Collapse seam-split sub-edges (e.g. a circle split at u = 0) into one authored curve use.
        uses.dedup_by_key(|item| item.curve);
        if uses.len() > 1
            && uses.first().map(|item| item.curve) == uses.last().map(|item| item.curve)
        {
            uses.pop();
        }
        Ok((!uses.is_empty()).then_some(uses))
    }
}

fn match_parent_curve(
    point: [f64; 2],
    curves: &[ProfileCurve],
    vertices: &BTreeMap<ProfileVertexId, [f64; 2]>,
) -> ProfileCurveId {
    let mut best = (ProfileCurveId(0), f64::INFINITY);
    for curve in curves {
        let (id, dist) = match curve {
            ProfileCurve::Line { id, start, end } => {
                let (Some(&a), Some(&b)) = (vertices.get(start), vertices.get(end)) else {
                    continue;
                };
                (*id, point_to_segment_distance(point, a, b))
            }
            ProfileCurve::Circle { id, center, radius } => {
                let r = (point[0] - center[0]).hypot(point[1] - center[1]);
                (*id, (r - radius).abs())
            }
            ProfileCurve::Arc {
                id, start, center, ..
            } => {
                let Some(&a) = vertices.get(start) else {
                    continue;
                };
                let radius = (a[0] - center[0]).hypot(a[1] - center[1]);
                let r = (point[0] - center[0]).hypot(point[1] - center[1]);
                (*id, (r - radius).abs())
            }
            _ => continue,
        };
        if dist < best.1 {
            best = (id, dist);
        }
    }
    best.0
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
