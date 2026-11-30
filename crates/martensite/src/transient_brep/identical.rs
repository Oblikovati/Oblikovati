// SPDX-License-Identifier: GPL-2.0-only
//! Geometric congruence grouping (`brep.identicalBodies`) (#4217).
use super::TransientBrepRegistry;
use crate::body_queries::collect_unique_shapes;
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
        let tol = if tolerance > 0.0 && tolerance.is_finite() {
            tolerance
        } else {
            1e-6
        };
        let mut signatures = Vec::with_capacity(handles.len());
        for &h in handles {
            let shape = self.shape(h)?;
            signatures.push(BodySignature::compute(shape)?);
        }

        let mut assigned = vec![false; handles.len()];
        let mut groups: Vec<Option<Vec<i64>>> = Vec::new();
        for i in 0..handles.len() {
            if assigned[i] {
                continue;
            }
            assigned[i] = true;
            let mut group = vec![i as i64];
            for j in (i + 1)..handles.len() {
                if !assigned[j]
                    && signatures[i].matches(&signatures[j], tol, match_topology, match_reflection)
                {
                    assigned[j] = true;
                    group.push(j as i64);
                }
            }
            groups.push(Some(group));
        }
        Ok(BrepIdenticalBodiesResult {
            groups: (!groups.is_empty()).then_some(groups),
        })
    }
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
        let vertices_shapes = collect_unique_shapes(shape, ShapeEnum::Vertex, ShapeEnum::Shape)?;
        let vertices = vertices_shapes.len();

        let mut vprops = GProps::new();
        let volume = if BRepGProp::volume_properties(shape, &mut vprops, true, false, false).is_ok()
        {
            vprops.mass().abs()
        } else {
            0.0
        };
        let mut sprops = GProps::new();
        let area = if BRepGProp::surface_properties(shape, &mut sprops, true, false).is_ok() {
            sprops.mass().abs()
        } else {
            0.0
        };
        let mut obb = OrientedBoundingBox::default();
        let mut obb_extents = [0.0; 3];
        if BRepBndLib::add_obb(shape, &mut obb, false, false, true).is_ok() {
            let h = obb.half_sizes();
            obb_extents = [2.0 * h.x, 2.0 * h.y, 2.0 * h.z];
            obb_extents.sort_by(f64::total_cmp);
        }
        let cm = vprops.centre_of_mass();
        let c = [cm.x(), cm.y(), cm.z()];
        let mut pts = Vec::with_capacity(vertices_shapes.len());
        for vs in &vertices_shapes {
            if let Ok(v) = topods::vertex(vs)
                && let Ok(p) = BRepTool::pnt(&v)
            {
                pts.push([p.x() - c[0], p.y() - c[1], p.z() - c[2]]);
            }
        }
        let chirality = pts
            .windows(3)
            .map(|w| dot3(w[0], cross3(w[1], w[2])))
            .sum::<f64>();
        Ok(Self {
            volume,
            area,
            faces,
            edges,
            vertices,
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
        if match_topology
            && (self.faces != other.faces
                || self.edges != other.edges
                || self.vertices != other.vertices)
        {
            return false;
        }
        if !rel_eq(self.volume, other.volume, tol) || !rel_eq(self.area, other.area, tol) {
            return false;
        }
        for k in 0..3 {
            if !rel_eq(self.obb_extents[k], other.obb_extents[k], tol.max(1e-4)) {
                return false;
            }
        }
        if !match_reflection
            && self.chirality.abs() > tol
            && other.chirality.abs() > tol
            && self.chirality.signum() != other.chirality.signum()
        {
            return false;
        }
        true
    }
}

fn rel_eq(a: f64, b: f64, tol: f64) -> bool {
    let scale = a.abs().max(b.abs()).max(1.0);
    (a - b).abs() <= tol * scale
}

fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
