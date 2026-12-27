// SPDX-License-Identifier: GPL-2.0-only
//! Geometric congruence grouping (`brep.identicalBodies`) (#4217).
use super::{TransientBrepRegistry, surfacing::surface_area};
use crate::kernel::body_queries::collect_unique_shapes;
use martensite_tkbrep::{
    brep::BRepTool,
    topods::{self, Shape},
};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkgeombase::gprop::GProps;
use martensite_tkmath::bnd::OrientedBoundingBox;
use martensite_tktopalgo::{brep_bnd_lib::BRepBndLib, brep_gprop::BRepGProp};
use oblikovati_api::wire::BrepIdenticalBodiesResult;

impl TransientBrepRegistry {
    /// Group transient handles that are geometrically identical up to rigid transform (and reflection).
    pub fn identical_bodies(
        &self,
        handles: &[i64],
        tolerance: f64,
        match_topology: bool,
        match_reflection: bool,
    ) -> Result<BrepIdenticalBodiesResult, String> {
        let tol = effective_tolerance(tolerance);
        let signatures = handles
            .iter()
            .map(|&h| BodySignature::compute(self.shape(h)?))
            .collect::<Result<Vec<_>, _>>()?;
        let groups = group_signatures(&signatures, tol, match_topology, match_reflection);
        Ok(BrepIdenticalBodiesResult {
            groups: (!groups.is_empty()).then_some(groups),
        })
    }
}

fn effective_tolerance(tolerance: f64) -> f64 {
    if tolerance > 0.0 && tolerance.is_finite() {
        tolerance
    } else {
        crate::tolerances::GEOMETRIC_COINCIDENCE_TOL
    }
}

fn group_signatures(
    signatures: &[BodySignature],
    tol: f64,
    match_topology: bool,
    match_reflection: bool,
) -> Vec<Option<Vec<i64>>> {
    let mut assigned = vec![false; signatures.len()];
    let mut groups = Vec::new();
    let opts = (tol, match_topology, match_reflection);
    for i in 0..signatures.len() {
        if !assigned[i] {
            assigned[i] = true;
            groups.push(Some(collect_matching_group(
                signatures,
                &mut assigned,
                i,
                opts,
            )));
        }
    }
    groups
}

fn collect_matching_group(
    signatures: &[BodySignature],
    assigned: &mut [bool],
    i: usize,
    (tol, match_topology, match_reflection): (f64, bool, bool),
) -> Vec<i64> {
    let mut group = vec![i as i64];
    for j in (i + 1)..signatures.len() {
        if !assigned[j]
            && signatures[i].matches(&signatures[j], tol, match_topology, match_reflection)
        {
            assigned[j] = true;
            group.push(j as i64);
        }
    }
    group
}

struct BodySignature {
    volume: f64,
    area: f64,
    faces: usize,
    edges: usize,
    vertices: usize,
    obb_extents: [f64; 3],
    chirality: f64,
}

impl BodySignature {
    fn compute(shape: &Shape) -> Result<Self, String> {
        let faces = collect_unique_shapes(shape, ShapeEnum::Face, ShapeEnum::Shape)?.len();
        let edges = collect_unique_shapes(shape, ShapeEnum::Edge, ShapeEnum::Shape)?.len();
        let vertex_shapes = collect_unique_shapes(shape, ShapeEnum::Vertex, ShapeEnum::Shape)?;
        let (volume, center) = volume_and_center(shape);
        let area = surface_area(shape)?;
        let obb_extents = sorted_obb_extents(shape);
        let chirality = vertex_chirality(&vertex_shapes, center);
        Ok(Self {
            volume,
            area,
            faces,
            edges,
            vertices: vertex_shapes.len(),
            obb_extents,
            chirality,
        })
    }

    fn matches(
        &self,
        other: &Self,
        tol: f64,
        match_topology: bool,
        match_reflection: bool,
    ) -> bool {
        if match_topology && !self.same_topology(other) {
            return false;
        }
        if !rel_eq(self.volume, other.volume, tol) || !rel_eq(self.area, other.area, tol) {
            return false;
        }
        let obb_tol = tol.max(1e-4);
        if (0..3).any(|k| !rel_eq(self.obb_extents[k], other.obb_extents[k], obb_tol)) {
            return false;
        }
        match_reflection || !self.is_mirrored(other, tol)
    }

    fn same_topology(&self, other: &Self) -> bool {
        self.faces == other.faces && self.edges == other.edges && self.vertices == other.vertices
    }

    fn is_mirrored(&self, other: &Self, tol: f64) -> bool {
        self.chirality.abs() > tol
            && other.chirality.abs() > tol
            && self.chirality.signum() != other.chirality.signum()
    }
}

fn volume_and_center(shape: &Shape) -> (f64, [f64; 3]) {
    let mut vprops = GProps::new();
    let volume = if BRepGProp::volume_properties(shape, &mut vprops, true, false, false).is_ok() {
        vprops.mass().abs()
    } else {
        0.0
    };
    let cm = vprops.centre_of_mass();
    (volume, [cm.x(), cm.y(), cm.z()])
}

fn sorted_obb_extents(shape: &Shape) -> [f64; 3] {
    let mut obb = OrientedBoundingBox::default();
    let mut extents = [0.0; 3];
    if BRepBndLib::add_obb(shape, &mut obb, false, false, true).is_ok() {
        let h = obb.half_sizes();
        extents = [2.0 * h.x, 2.0 * h.y, 2.0 * h.z];
        extents.sort_by(f64::total_cmp);
    }
    extents
}

fn vertex_chirality(vertex_shapes: &[Shape], c: [f64; 3]) -> f64 {
    let mut pts = Vec::with_capacity(vertex_shapes.len());
    for vs in vertex_shapes {
        if let Ok(v) = topods::vertex(vs)
            && let Ok(p) = BRepTool::pnt(&v)
        {
            pts.push([p.x() - c[0], p.y() - c[1], p.z() - c[2]]);
        }
    }
    pts.windows(3).map(|w| dot3(w[0], cross3(w[1], w[2]))).sum()
}

fn rel_eq(a: f64, b: f64, tol: f64) -> bool {
    let scale = a.abs().max(b.abs()).max(1.0);
    (a - b).abs() <= tol * scale
}

use crate::vec3::cross as cross3;

use crate::vec3::dot as dot3;
