// SPDX-License-Identifier: GPL-2.0-only
//! A sheet of plane triangles, as the mesh tools make it. The definition tells which triangles
//! share a side, thus the sheet needs no sewing, and the conditions that this module reads from the
//! definition are the ones that the shape checker looks for. For 12,800 triangles the general way
//! took 5.8 s, and a scan has many more (#4405).
use super::{
    face_order::FaceOrder,
    facet_groups::{Group, groups_of},
};
use crate::{
    feature::non_parametric_base::{BrepBodyModel, BrepEdgeModel, BrepFaceModel, BrepLoopModel},
    kernel::stl_shape::{attach_facet_meshes, facet_shape},
    surfacing::primary_surfaces::{vec_cross, vec_dist, vec_dot, vec_norm, vec_sub},
    tolerances::{COARSE_SOLVER_TOL, CONFUSION_TOL},
};
use martensite_tkbrep::{
    brep::BRepBuilder,
    topexp::Explorer,
    topods::{Compound, Shape, Shell},
};
use martensite_tkernel::standard::{Failure, Handle};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkmath::{
    gp::Point3,
    poly::{Triangle, Triangulation},
};

type Point = [f64; 3];

/// The general way sews with this length. A sheet with a detail that is shorter goes that way.
const SEWING_CM: f64 = COARSE_SOLVER_TOL;

/// One triangle at a side, and if it runs against the direction of the side.
type SideUse = (usize, bool);

struct FacetSheet {
    points: Vec<Point>,
    corners: Vec<[usize; 3]>,
    /// The sides of each triangle, in the order of its outline.
    sides: Vec<[usize; 3]>,
    /// The two ends of each side.
    ends: Vec<[usize; 2]>,
    uses: Vec<Vec<SideUse>>,
}

/// Build the shells of a definition that has only plane triangles with common sides. The faces and
/// the edges have the same order as in the general way, because their names come from it. No result
/// for a definition that needs the general way.
///
/// # Example
/// `if let Some((sheet, order)) = try_build_facet_sheet(&body)? { return Ok(sheet); }`
pub(crate) fn try_build_facet_sheet(
    def: &BrepBodyModel,
) -> Result<Option<(Shape, FaceOrder)>, String> {
    let sheet = FacetSheet::read(def).filter(FacetSheet::is_sound);
    let Some(sheet) = sheet else {
        return Ok(None);
    };
    let faces = facet_shape(&Handle::new(sheet.mesh().map_err(text)?))?;
    let faces: Vec<Shape> = Explorer::new(&faces, ShapeEnum::Face, ShapeEnum::Shape)
        .map_err(text)?
        .collect();
    if faces.len() != sheet.corners.len() {
        return Ok(None);
    }
    let groups = groups_of(&sheet.sides, sheet.ends.len());
    let shape = joined_shells(&groups, &faces).map_err(text)?;
    attach_facet_meshes(&shape)?;
    let members = groups.into_iter().flat_map(|group| group.members);
    Ok(Some((shape, FaceOrder::of(members.collect()))))
}

fn text(cause: Failure) -> String {
    format!("facet sheet: {cause}")
}

impl FacetSheet {
    fn read(def: &BrepBodyModel) -> Option<Self> {
        if def.solid || def.faces.len() < 2 || !has_one_shell(def) {
            return None;
        }
        let points = def
            .vertices
            .iter()
            .map(|at| at.position[..].try_into().ok());
        let mut sheet = Self {
            points: points.collect::<Option<_>>()?,
            corners: Vec::with_capacity(def.faces.len()),
            sides: Vec::with_capacity(def.faces.len()),
            ends: def.edges.iter().map(line_ends).collect::<Option<_>>()?,
            uses: vec![Vec::new(); def.edges.len()],
        };
        let mut faces = def.faces.iter();
        faces.try_for_each(|face| sheet.add_facet(face))?;
        Some(sheet)
    }

    fn add_facet(&mut self, face: &BrepFaceModel) -> Option<()> {
        let sides = plain_triangle(face)?;
        let (mut path, mut indices) = ([[0; 2]; 3], [0; 3]);
        for (step, side) in sides.uses.iter().enumerate() {
            let index = usize::try_from(side.edge).ok()?;
            let [start, end] = *self.ends.get(index)?;
            path[step] = if side.opposed {
                [end, start]
            } else {
                [start, end]
            };
            indices[step] = index;
            self.uses[index].push((self.corners.len(), side.opposed));
        }
        self.sides.push(indices);
        let is_closed = (0..3).all(|step| path[step][1] == path[(step + 1) % 3][0]);
        let corners = path.map(|[start, _]| start);
        let known = corners.iter().all(|corner| *corner < self.points.len());
        (is_closed && known && self.fits_plane(corners, face)).then(|| self.corners.push(corners))
    }

    fn at(&self, corners: [usize; 3]) -> [Point; 3] {
        corners.map(|corner| self.points[corner])
    }

    /// The triangle has a height that the sewing keeps, and it lies in its plane on the same side.
    fn fits_plane(&self, corners: [usize; 3], face: &BrepFaceModel) -> bool {
        let [a, b, c] = self.at(corners);
        let across = vec_cross(vec_sub(b, a), vec_sub(c, a));
        let longest = vec_dist(a, b).max(vec_dist(b, c)).max(vec_dist(c, a));
        let height = vec_norm(across) / longest;
        let vector = |given: &Option<Vec<f64>>| given.as_deref()?.try_into().ok();
        let plane: Option<(Point, Point)> =
            vector(&face.surface.origin).zip(vector(&face.surface.normal));
        let Some((origin, normal)) = plane else {
            return false;
        };
        let is_in_plane = |at: &Point| vec_dot(vec_sub(*at, origin), normal).abs() <= CONFUSION_TOL;
        height > SEWING_CM && vec_dot(across, normal) > 0.0 && [a, b, c].iter().all(is_in_plane)
    }

    /// Two triangles at most have a common side, and they run along it in opposite directions. No
    /// border is so near to another one that the sewing would join them.
    fn is_sound(&self) -> bool {
        let is_joint = |side: &Vec<SideUse>| match side[..] {
            [_] => true,
            [one, two] => one.1 != two.1,
            _ => false,
        };
        self.uses.iter().all(is_joint) && self.has_clear_border()
    }

    fn has_clear_border(&self) -> bool {
        let sides = self.ends.iter().zip(&self.uses);
        let border = sides.filter(|(_, side)| side.len() == 1);
        let border: Vec<[usize; 2]> = border.map(|(ends, _)| *ends).collect();
        let mut corners: Vec<usize> = border.iter().flatten().copied().collect();
        let x = |corner: &usize| self.points[*corner][0];
        corners.sort_unstable_by(|a, b| x(a).total_cmp(&x(b)).then(a.cmp(b)));
        corners.dedup();
        border.iter().all(|ends| self.is_clear(*ends, &corners))
    }

    /// No corner of the border is on this side. `corners` are in the order of their X, thus only
    /// the ones beside the side are compared.
    fn is_clear(&self, ends: [usize; 2], corners: &[usize]) -> bool {
        let x = |corner: &usize| self.points[*corner][0];
        let [low, high] = ends.map(|end| x(&end));
        let (low, high) = (low.min(high) - SEWING_CM, low.max(high) + SEWING_CM);
        let first = corners.partition_point(|corner| x(corner) < low);
        let near = corners[first..]
            .iter()
            .take_while(|corner| x(corner) <= high);
        let mut others = near.filter(|corner| !ends.contains(corner));
        others.all(|corner| self.gap(*corner, ends) > SEWING_CM)
    }

    /// Distance from a corner to a side.
    fn gap(&self, corner: usize, [start, end]: [usize; 2]) -> f64 {
        let [at, start, end] = self.at([corner, start, end]);
        let along = vec_sub(end, start);
        let share = vec_dot(vec_sub(at, start), along) / vec_dot(along, along);
        let share = share.clamp(0.0, 1.0);
        vec_dist(
            at,
            std::array::from_fn(|axis| start[axis] + along[axis] * share),
        )
    }

    fn mesh(&self) -> Result<Triangulation, Failure> {
        let count = |length: usize| i32::try_from(length).unwrap_or(i32::MAX);
        let sizes = [self.points.len(), self.corners.len()].map(count);
        let mesh = Triangulation::with_sizes(sizes[0], sizes[1], false, false)?;
        for (index, [x, y, z]) in (1..).zip(&self.points) {
            mesh.set_node(index, Point3::new(*x, *y, *z))?;
        }
        for (index, corners) in (1..).zip(&self.corners) {
            let [a, b, c] = corners.map(|corner| count(corner + 1));
            mesh.set_triangle(index, Triangle::new(a, b, c))?;
        }
        Ok(mesh)
    }
}

/// One shell for each group of triangles, or the face alone for a group of one, as the sewing does.
fn joined_shells(groups: &[Group], faces: &[Shape]) -> Result<Shape, Failure> {
    let pieces = groups.iter().map(|group| match &group.members[..] {
        [alone] => Ok(faces[*alone].clone()),
        _ => shell_of(group, faces),
    });
    let mut pieces: Vec<Shape> = pieces.collect::<Result<_, Failure>>()?;
    if pieces.len() == 1 {
        return Ok(pieces.remove(0));
    }
    let builder = BRepBuilder::default();
    let mut all = Compound::default();
    builder.make_compound(&mut all);
    pieces
        .iter()
        .try_for_each(|piece| builder.add(&mut all, piece))?;
    Ok(all.into())
}

fn shell_of(group: &Group, faces: &[Shape]) -> Result<Shape, Failure> {
    let builder = BRepBuilder::default();
    let mut shell = Shell::default();
    builder.make_shell(&mut shell);
    let mut members = group.members.iter();
    members.try_for_each(|member| builder.add(&mut shell, &faces[*member]))?;
    shell.set_closed(group.open_sides == 0)?;
    Ok(shell.into())
}

/// The two ends of a straight side.
fn line_ends(side: &BrepEdgeModel) -> Option<[usize; 2]> {
    let end = |index: i32| usize::try_from(index).ok();
    let ends = [end(side.start_vertex)?, end(side.end_vertex)?];
    (side.curve.kind == "lineSegment").then_some(ends)
}

/// The definition has one shell with all faces in their order, and no free wires.
fn has_one_shell(def: &BrepBodyModel) -> bool {
    let [lump] = &def.lumps[..] else {
        return false;
    };
    let [shell] = &lump.shells[..] else {
        return false;
    };
    let in_order = shell.faces.iter().copied().eq((0..).take(def.faces.len()));
    lump.wires.is_empty() && in_order
}

/// The outline of a plane triangle without trims and without curves on it.
fn plain_triangle(face: &BrepFaceModel) -> Option<&BrepLoopModel> {
    let [outline] = &face.loops[..] else {
        return None;
    };
    let is_plain = face.surface.kind == "plane"
        && !face.param_reversed
        && face.trim_stages.is_empty()
        && face.curves_on_surface.is_empty();
    let has_lines = outline.uses.iter().all(|side| side.pcurve.is_none());
    (is_plain && has_lines && outline.uses.len() == 3).then_some(outline)
}

#[cfg(test)]
#[path = "facet_sheet_tests.rs"]
mod tests;
