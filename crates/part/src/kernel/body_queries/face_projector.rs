// SPDX-License-Identifier: GPL-2.0-only
//! The nearest places of one face to many points (#4405).
//!
//! The search of the kernel between two shapes makes the boxes and the sample grid of the face again
//! for each point. A map has 20,000 points, thus the projector keeps them. The nearest place of the
//! full surface is also the one of the face when it is inside the borders and no border is nearer.
//! Each other point gets the full search, thus the result is the same.

use super::{
    bezier_pieces::{Piece, edge_pieces},
    collect_unique_shapes,
    differential_helpers::eval_face_curvature_at,
    face_region::FaceRegion,
    face_samples::{FacePlace, face_place_on},
    locator_geometry::{nearest_place, text},
    mesh_triangles::{distance_to_box, nearest_on_side},
};
use crate::{tolerances::CONFUSION_TOL, vec3::dist};
use martensite_tkbrep::{
    brep::BRepTool,
    brep_adaptor::BRepAdaptorSurface,
    topods::{self, Shape},
};
use martensite_tkernel::{precision::p_confusion, standard::Handle};
use martensite_tkg3d::{
    adaptor3d::Adaptor3dSurface,
    top_abs::{Orientation, ShapeEnum},
};
use martensite_tkgeombase::extrema::{ExtAlgo, ExtFlag, ExtPS};
use martensite_tkmath::gp::Point3;
use std::sync::{Mutex, PoisonError};

type Vec3 = [f64; 3];
type Uv = [f64; 2];

/// A border is not farther from its line than this, in cm. A point with a border that is as near as
/// its place gets the full search, thus the value has no effect on the result.
const FLAT: f64 = 1.0e-4; // tol:chord-deviation
/// The lines in one part of the borders.
const LINES: usize = 16;

/// The place of a face that is nearest to a point.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FaceFoot {
    pub(crate) at: Vec3,
    /// `None` after the full search.
    uv: Option<Uv>,
}

/// Lines along the borders that are beside each other, and the box around them. A corner is a line
/// without a length.
struct BorderPart {
    limits: [Vec3; 2],
    lines: Vec<[Vec3; 2]>,
}

pub(crate) struct FaceProjector {
    shape: Shape,
    region: FaceRegion,
    border: Vec<BorderPart>,
    /// The searches that no thread uses now.
    searches: Mutex<Vec<ExtPS<'static>>>,
}

impl BorderPart {
    fn new(lines: &[[Vec3; 2]]) -> Self {
        let limit = |choose: fn(f64, f64) -> f64, start: f64| {
            std::array::from_fn(|axis| {
                lines
                    .iter()
                    .flatten()
                    .map(|at| at[axis])
                    .fold(start, choose)
            })
        };
        Self {
            limits: [
                limit(f64::min, f64::INFINITY),
                limit(f64::max, f64::NEG_INFINITY),
            ],
            lines: lines.to_vec(),
        }
    }

    fn is_within(&self, reach: f64, at: Vec3) -> bool {
        let is_near = |line: &[Vec3; 2]| dist(nearest_on_side(at, *line), at) <= reach;
        distance_to_box(at, self.limits) <= reach && self.lines.iter().any(is_near)
    }
}

impl FaceProjector {
    /// # Example
    /// `let foot = FaceProjector::new(&face)?.foot([0.0, 0.0, 1.0])?.at;`
    pub(crate) fn new(face: &Shape) -> Result<Self, String> {
        Ok(Self {
            shape: face.clone(),
            region: FaceRegion::new(face)?,
            border: border_lines(face)?
                .chunks(LINES)
                .map(BorderPart::new)
                .collect(),
            searches: Mutex::default(),
        })
    }

    /// The place inside the borders that is nearest to `at`.
    pub(crate) fn foot(&self, at: Vec3) -> Result<FaceFoot, String> {
        if let Some(foot) = self.foot_inside(at)? {
            return Ok(foot);
        }
        let at = nearest_place(&self.shape, at)?;
        Ok(FaceFoot { at, uv: None })
    }

    /// The shape of the surface at `foot`.
    pub(crate) fn place_on(&self, foot: &FaceFoot) -> Result<FacePlace, String> {
        let Some([u, v]) = foot.uv else {
            return face_place_on(&self.shape, foot.at);
        };
        let is_turned = self.shape.orientation() == Orientation::Reversed;
        let (_, normal, shape) = eval_face_curvature_at(&self.region.surface, is_turned, u, v)?;
        Ok(FacePlace::new(foot.at, normal, &shape))
    }

    /// The place inside the borders that is nearest to `at`, with the shape of the surface there.
    pub(crate) fn place_near(&self, at: Vec3) -> Result<FacePlace, String> {
        self.place_on(&self.foot(at)?)
    }

    fn foot_inside(&self, at: Vec3) -> Result<Option<FaceFoot>, String> {
        let Some((foot, uv)) = self.foot_on_surface(at)? else {
            return Ok(None);
        };
        let reach = dist(foot, at) + FLAT;
        let is_near = |part: &BorderPart| part.is_within(reach, at);
        let is_inside = self.region.contains(uv)? && !self.border.iter().any(is_near);
        Ok(is_inside.then_some(FaceFoot {
            at: foot,
            uv: Some(uv),
        }))
    }

    /// The nearest place of the full surface that is square to `at`.
    fn foot_on_surface(&self, at: Vec3) -> Result<Option<(Vec3, Uv)>, String> {
        let idle = self
            .searches
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .pop();
        let mut search = match idle {
            Some(search) => search,
            None => self.new_search()?,
        };
        let found = nearest_extremum(&mut search, at);
        let mut idle = self.searches.lock().unwrap_or_else(PoisonError::into_inner);
        idle.push(search);
        found
    }

    /// The same search as the one of the kernel for a point and a face.
    fn new_search(&self) -> Result<ExtPS<'static>, String> {
        let (surface, steps) = surface_with_steps(&self.shape)?;
        let ([u0, v0], [u1, v1]) = (
            self.region.at_parts([0.0; 2]),
            self.region.at_parts([1.0; 2]),
        );
        let mut search = ExtPS::new();
        // The farthest places need the same time again, and nobody reads them.
        search.set_flag(ExtFlag::Min);
        search.set_algo(ExtAlgo::Grad);
        let made = search.initialize_shared(&surface, (u0, u1), (v0, v1), steps);
        made.map_err(text)?;
        Ok(search)
    }
}

/// A surface, and the least steps of a search on its parameters.
type SearchedSurface = (Handle<dyn Adaptor3dSurface>, (f64, f64));

fn surface_with_steps(face: &Shape) -> Result<SearchedSurface, String> {
    let face = topods::face(face).map_err(text)?;
    let surface = BRepAdaptorSurface::with_face(&face, false).map_err(text)?;
    let size = BRepTool::face_tolerance(&face).map_err(text)?;
    let size = size.min(CONFUSION_TOL);
    let steps = (
        surface.u_resolution(size).map_err(text)?.max(p_confusion()),
        surface.v_resolution(size).map_err(text)?.max(p_confusion()),
    );
    Ok((Handle::new(surface).cast(), steps))
}

fn nearest_extremum(search: &mut ExtPS<'_>, [x, y, z]: Vec3) -> Result<Option<(Vec3, Uv)>, String> {
    search.perform(Point3::new(x, y, z)).map_err(text)?;
    if !search.is_done() {
        return Ok(None);
    }
    let mut best: Option<(f64, i32)> = None;
    for index in 1..=search.nb_ext().map_err(text)? {
        let distance = search.square_distance(index).map_err(text)?;
        if best.is_none_or(|(least, _)| distance < least) {
            best = Some((distance, index));
        }
    }
    let Some((_, index)) = best else {
        return Ok(None);
    };
    let found = search.point(index).map_err(text)?;
    let ((u, v), at) = (found.parameter(), found.value());
    Ok(Some(([at.x(), at.y(), at.z()], [u, v])))
}

fn border_lines(face: &Shape) -> Result<Vec<[Vec3; 2]>, String> {
    let mut lines = Vec::new();
    for corner in collect_unique_shapes(face, ShapeEnum::Vertex, ShapeEnum::Shape)? {
        let corner = topods::vertex(&corner).map_err(text)?;
        lines.push([*BRepTool::pnt(&corner).map_err(text)?.coordinates(); 2]);
    }
    for edge in collect_unique_shapes(face, ShapeEnum::Edge, ShapeEnum::Shape)? {
        let native = topods::edge(&edge).map_err(text)?;
        if !BRepTool::degenerated(&native).map_err(text)? {
            lines.extend(flat_lines(edge_pieces(&edge, [0.0, 1.0])?));
        }
    }
    Ok(lines)
}

/// A piece is in the hull of its control points, thus it is as near to its line as they are.
fn flat_lines(mut open: Vec<Piece>) -> Vec<[Vec3; 2]> {
    let mut lines = Vec::new();
    while let Some(piece) = open.pop() {
        let points: Vec<_> = piece.control_points().collect();
        let line = [points[0], points[points.len() - 1]];
        let is_flat = |at: &Vec3| dist(nearest_on_side(*at, line), *at) <= FLAT;
        if points.iter().all(is_flat) {
            lines.push(line);
        } else {
            open.extend(piece.split());
        }
    }
    lines
}

#[cfg(test)]
#[path = "face_projector_tests.rs"]
mod tests;
