// SPDX-License-Identifier: GPL-2.0-only
//! The control cages of the freeform primitives (#4405).
//!
//! A freeform body is always the smooth surface of its cage. The cage of a round primitive is larger
//! than the primitive, thus the surface has the size that the user gave.
use crate::{
    document::FreeformCageEdits,
    feature::freeform::{
        FreeformBoxDirection, FreeformCylinderDirection, FreeformThickenType, ResolvedFreeform,
        ResolvedFreeformBox, ResolvedFreeformCylinder, ResolvedFreeformPlane,
        ResolvedFreeformPrimitive, ResolvedFreeformThicken, ResolvedFreeformTorus,
    },
    sketch::SketchPlane,
    surfacing::subd::{
        SubdCage, SubdError, ThickenBorder, canonical_edge, subd_cylinder_cage,
        subd_round_sphere_cage, subd_round_torus_cage,
    },
    vec3,
};

/// The cage of all primitives of a form, with the thickness that the form gives to them.
///
/// Example: `let cage = form_cage(&resolved)?;`
pub(crate) fn form_cage(form: &ResolvedFreeform) -> Result<SubdCage, String> {
    let cages = form
        .primitives
        .iter()
        .enumerate()
        .map(|(index, primitive)| {
            let cage = placed_cage(primitive)?;
            let mut thickens = form.thickens.iter().rev();
            match thickens.find(|thicken| thicken.body_index == index) {
                Some(thicken) => thickened(&cage, thicken),
                None => Ok(cage),
            }
        });
    let cages = cages.collect::<Result<Vec<_>, SubdError>>();
    let cage = SubdCage::joined(&cages.map_err(|cause| cause.to_string())?);
    cage.validate().map_err(|cause| cause.to_string())?;
    Ok(cage)
}

/// The number of vertices of each primitive of a form, without the thickness of the form.
///
/// Example: `let sizes = layer_sizes(&resolved)?;`
pub(crate) fn layer_sizes(form: &ResolvedFreeform) -> Result<Vec<usize>, String> {
    let sizes = form.primitives.iter().map(|primitive| {
        let cage = placed_cage(primitive).map_err(|cause| cause.to_string())?;
        Ok(cage.vertices.len())
    });
    sizes.collect()
}

/// The cage of a form with the changes of the user, and how often it is divided before each of its
/// faces becomes a patch. Beside a corner where other than four faces meet, a patch is only near the
/// surface, and the first division makes that area smaller. Without such a corner it would only make
/// four faces from each one.
///
/// Example: `let (cage, level) = edited_cage(form_cage(&resolved)?, edits);`
pub(crate) fn edited_cage(
    mut cage: SubdCage,
    edits: Option<&FreeformCageEdits>,
) -> (SubdCage, usize) {
    if let Some(edits) = edits {
        add_edits(&mut cage, edits);
    }
    let level = match edits.map_or(1, |edits| edits.level.clamp(1, 3)) {
        1 if cage.has_exact_patches() => 0,
        level => level as usize,
    };
    (cage, level)
}

/// Move the vertices and sharpen the edges that the user changed.
pub(super) fn add_edits(cage: &mut SubdCage, edits: &FreeformCageEdits) {
    for (vertex, offset) in &edits.vertex_offsets {
        if let Some(at) = cage.vertices.get_mut(*vertex) {
            *at = vec3::add(*at, *offset);
        }
    }
    let creases = edits.edge_creases.iter();
    let creases = creases.map(|(&[a, b], &sharpness)| (canonical_edge(a, b), sharpness));
    cage.edge_creases.extend(creases);
}

fn thickened(cage: &SubdCage, thicken: &ResolvedFreeformThicken) -> Result<SubdCage, SubdError> {
    let border = match thicken.thicken_type {
        FreeformThickenType::Sharp => ThickenBorder::Sharp,
        FreeformThickenType::Soft => ThickenBorder::Soft,
        FreeformThickenType::NoEdge => ThickenBorder::NoEdge,
    };
    let side = if thicken.reverse { -1.0 } else { 1.0 };
    cage.thickened(side * thicken.thickness_cm, thicken.axis_direction, border)
}

fn placed_cage(primitive: &ResolvedFreeformPrimitive) -> Result<SubdCage, SubdError> {
    use ResolvedFreeformPrimitive as P;
    let (plane, center_cm, cage) = match primitive {
        P::Box(s) => (&s.plane, s.center_cm, box_cage(s)?),
        P::Plane(s) => (&s.plane, s.center_cm, plane_cage(s)?),
        P::Cylinder(s) => (&s.plane, s.center_cm, cylinder_cage(s)?),
        P::Torus(s) => (&s.plane, s.center_cm, torus_cage(s)?),
        P::Sphere(s) => {
            let faces = (s.longitude / 4).max(2) as usize;
            let cage = subd_round_sphere_cage(s.radius_cm, faces)?;
            (&s.plane, s.center_cm, cage)
        }
        P::Quadball(s) => {
            let cage = subd_round_sphere_cage(s.radius_cm, (s.faces as usize).max(2))?;
            (&s.plane, s.center_cm, cage)
        }
    };
    Ok(on_plane(plane, center_cm, cage))
}

fn cylinder_cage(s: &ResolvedFreeformCylinder) -> Result<SubdCage, SubdError> {
    let low = match s.direction {
        FreeformCylinderDirection::OneSide => 0.0,
        FreeformCylinderDirection::Symmetric => -0.5 * s.height_cm,
    };
    let faces = [s.diameter_faces.max(6) as usize, s.height_faces as usize];
    subd_cylinder_cage(s.radius_cm, [low, low + s.height_cm], faces, s.capped)
}

fn torus_cage(s: &ResolvedFreeformTorus) -> Result<SubdCage, SubdError> {
    let faces = [s.radius_faces.max(6), s.ring_faces.max(4)].map(|count| count as usize);
    subd_round_torus_cage([s.radius_cm, s.ring_cm], faces)
}

fn box_cage(s: &ResolvedFreeformBox) -> Result<SubdCage, SubdError> {
    let (z0, z1) = match s.direction {
        FreeformBoxDirection::OneSide => (0.0, s.height_cm),
        FreeformBoxDirection::Symmetric => (-0.5 * s.height_cm, 0.5 * s.height_cm),
    };
    let counts = (
        (s.length_faces as usize).max(2),
        (s.width_faces as usize).max(2),
        (s.height_faces as usize).max(2),
    );
    box_subd_cage((s.length_cm, s.width_cm, z0, z1), counts)
}

fn plane_cage(s: &ResolvedFreeformPlane) -> Result<SubdCage, SubdError> {
    plane_subd_cage(
        s.length_cm,
        s.width_cm,
        (s.length_faces as usize).max(2),
        (s.width_faces as usize).max(2),
    )
}

fn on_plane(plane: &SketchPlane, center_cm: [f64; 2], mut cage: SubdCage) -> SubdCage {
    let (recipe, normal) = (plane.recipe(), plane.normal());
    let axes = [recipe.x_axis, recipe.y_axis, normal];
    for vertex in &mut cage.vertices {
        let local = [
            vertex[0] + center_cm[0],
            vertex[1] + center_cm[1],
            vertex[2],
        ];
        let parts = axes.iter().zip(local);
        *vertex = parts.fold(recipe.origin, |at, (axis, by)| {
            vec3::add(at, vec3::scale(*axis, by))
        });
    }
    cage
}

struct BoxGrid {
    dims: (f64, f64, f64, f64),
    counts: (usize, usize, usize),
    verts: Vec<[f64; 3]>,
    idx_map: std::collections::BTreeMap<(usize, usize, usize), usize>,
}

impl BoxGrid {
    fn vert(&mut self, ix: usize, iy: usize, iz: usize) -> usize {
        if let Some(&id) = self.idx_map.get(&(ix, iy, iz)) {
            return id;
        }
        let (lx, ly, z0, z1) = self.dims;
        let (nx, ny, nz) = self.counts;
        let id = self.verts.len();
        self.verts.push([
            -0.5 * lx + lx * (ix as f64 / nx as f64),
            -0.5 * ly + ly * (iy as f64 / ny as f64),
            z0 + (z1 - z0) * (iz as f64 / nz as f64),
        ]);
        self.idx_map.insert((ix, iy, iz), id);
        id
    }

    fn push_quad(&mut self, faces: &mut Vec<Vec<usize>>, corners: [(usize, usize, usize); 4]) {
        faces.push(corners.map(|(x, y, z)| self.vert(x, y, z)).to_vec());
    }

    fn push_quad_pair(
        &mut self,
        faces: &mut Vec<Vec<usize>>,
        a: [(usize, usize, usize); 4],
        b: [(usize, usize, usize); 4],
    ) {
        self.push_quad(faces, a);
        self.push_quad(faces, b);
    }
}

fn box_subd_cage(
    dims: (f64, f64, f64, f64),
    counts: (usize, usize, usize),
) -> Result<SubdCage, SubdError> {
    let mut g = BoxGrid {
        dims,
        counts,
        verts: Vec::new(),
        idx_map: Default::default(),
    };
    let mut faces = Vec::new();
    push_box_z_faces(&mut g, &mut faces);
    push_box_xz_faces(&mut g, &mut faces);
    push_box_yz_faces(&mut g, &mut faces);
    SubdCage::new(g.verts, faces)
}

fn push_box_z_faces(g: &mut BoxGrid, faces: &mut Vec<Vec<usize>>) {
    let (nx, ny, nz) = g.counts;
    for iy in 0..ny {
        for ix in 0..nx {
            let bot = [
                (ix, iy, 0),
                (ix, iy + 1, 0),
                (ix + 1, iy + 1, 0),
                (ix + 1, iy, 0),
            ];
            let top = [
                (ix, iy, nz),
                (ix + 1, iy, nz),
                (ix + 1, iy + 1, nz),
                (ix, iy + 1, nz),
            ];
            g.push_quad_pair(faces, bot, top);
        }
    }
}

fn push_box_xz_faces(g: &mut BoxGrid, faces: &mut Vec<Vec<usize>>) {
    let (nx, ny, nz) = g.counts;
    for iz in 0..nz {
        for ix in 0..nx {
            let a = [
                (ix, 0, iz),
                (ix + 1, 0, iz),
                (ix + 1, 0, iz + 1),
                (ix, 0, iz + 1),
            ];
            let b = [
                (ix, ny, iz),
                (ix, ny, iz + 1),
                (ix + 1, ny, iz + 1),
                (ix + 1, ny, iz),
            ];
            g.push_quad_pair(faces, a, b);
        }
    }
}

fn push_box_yz_faces(g: &mut BoxGrid, faces: &mut Vec<Vec<usize>>) {
    let (nx, ny, nz) = g.counts;
    for iz in 0..nz {
        for iy in 0..ny {
            let a = [
                (0, iy, iz),
                (0, iy, iz + 1),
                (0, iy + 1, iz + 1),
                (0, iy + 1, iz),
            ];
            let b = [
                (nx, iy, iz),
                (nx, iy + 1, iz),
                (nx, iy + 1, iz + 1),
                (nx, iy, iz + 1),
            ];
            g.push_quad_pair(faces, a, b);
        }
    }
}

fn plane_subd_cage(lx: f64, ly: f64, nx: usize, ny: usize) -> Result<SubdCage, SubdError> {
    let mut verts = Vec::with_capacity((nx + 1) * (ny + 1));
    for iy in 0..=ny {
        let y = -0.5 * ly + ly * (iy as f64 / ny as f64);
        for ix in 0..=nx {
            verts.push([-0.5 * lx + lx * (ix as f64 / nx as f64), y, 0.0]);
        }
    }
    let mut faces = Vec::with_capacity(nx * ny);
    for iy in 0..ny {
        for ix in 0..nx {
            let a = iy * (nx + 1) + ix;
            faces.push(vec![a, a + 1, a + nx + 2, a + nx + 1]);
        }
    }
    SubdCage::new(verts, faces)
}

#[cfg(test)]
#[path = "primitive_cages_tests.rs"]
mod tests;
