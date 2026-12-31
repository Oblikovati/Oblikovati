// SPDX-License-Identifier: GPL-2.0-only
//! What a deviation goes to, and the limits of the distance on a piece of the source (#4405).

use super::{
    bezier_pieces::{Piece, edge_pieces, face_pieces},
    deviation_range::Deviation,
    differential::edge_curve_and_range,
    locator_geometry::{edge_part_near, edge_place, nearest_place},
    nurbs_extract::edge_to_bspline_model,
};
use crate::{
    feature::non_parametric_base::BsplinePoint3,
    kernel::transient_brep::build_nurbs_edge,
    tolerances::SINGULARITY_TOL,
    vec3::{dist, dot, normalize, scale, sub},
};
use martensite_tkbrep::topods::{self, Shape};

type Vec3 = [f64; 3];

pub(crate) enum DeviationTarget {
    Shape(NearTarget),
    /// A place and the unit normal; the distance on the other side is negative.
    Plane([Vec3; 2]),
}

/// An edge or a face, in space or as the user sees it along a direction.
pub(crate) struct NearTarget {
    shape: Shape,
    /// The view direction, and the edge of the model whose shadow `shape` is.
    seen: Option<(Vec3, Shape)>,
    /// The target is in the hull of these points.
    hull: Vec<Vec3>,
}

impl DeviationTarget {
    pub(crate) fn shape(shape: &Shape) -> Result<Self, String> {
        Self::near(shape.clone(), None)
    }

    /// The deviation from an edge as the user sees it along the direction `along`.
    pub(crate) fn seen_edge(edge: &Shape, along: Vec3) -> Result<Self, String> {
        let along = normalize(along, SINGULARITY_TOL).ok_or("the view has no direction")?;
        let shadow = shadow_of(edge, along)?;
        Self::near(shadow, Some((along, edge.clone())))
    }

    fn near(shape: Shape, seen: Option<(Vec3, Shape)>) -> Result<Self, String> {
        let pieces = match topods::face(&shape) {
            Ok(_) => face_pieces(&shape)?,
            Err(_) => edge_pieces(&shape, [0.0, 1.0])?,
        };
        let hull = pieces.iter().flat_map(Piece::control_points).collect();
        Ok(Self::Shape(NearTarget { shape, seen, hull }))
    }

    pub(super) fn measure(&self, at: Vec3) -> Result<Deviation, String> {
        match self {
            Self::Shape(target) => {
                let from = target.seen(at);
                let foot = nearest_place(&target.shape, from)?;
                let distance = dist(from, foot);
                Ok(Deviation { distance, at, foot })
            }
            Self::Plane([origin, normal]) => {
                let distance = dot(sub(at, *origin), *normal);
                let foot = sub(at, scale(*normal, distance));
                Ok(Deviation { distance, at, foot })
            }
        }
    }

    /// The limits of the distance on `piece`. The distance to a plane is between the ones of the
    /// control points.
    pub(super) fn limits(&self, piece: &Piece, found: &Deviation, reach: f64) -> [f64; 2] {
        match self {
            Self::Shape(target) => target.limits(piece, found, reach),
            Self::Plane([origin, normal]) => {
                let points = piece.control_points();
                let distances = points.map(|point| dot(sub(point, *origin), *normal));
                distances.fold([f64::INFINITY, f64::NEG_INFINITY], |[low, high], it| {
                    [low.min(it), high.max(it)]
                })
            }
        }
    }

    /// The same deviation with its foot on the model and not on the shadow of the model.
    pub(super) fn on_model(&self, found: Deviation) -> Result<Deviation, String> {
        let Self::Shape(NearTarget {
            shape,
            seen: Some((_, edge)),
            ..
        }) = self
        else {
            return Ok(found);
        };
        let foot = edge_place(edge, edge_part_near(shape, found.foot)?)?;
        Ok(Deviation { foot, ..found })
    }
}

impl NearTarget {
    fn seen(&self, at: Vec3) -> Vec3 {
        let along = self.seen.as_ref().map(|(along, _)| *along);
        along.map_or(at, |along| shadow(at, along))
    }

    /// The distance is not more than the one to the known `foot`, and it changes not more than the
    /// place. It is also not less than the space between the two hulls.
    fn limits(&self, piece: &Piece, found: &Deviation, reach: f64) -> [f64; 2] {
        let points: Vec<_> = piece.control_points().map(|at| self.seen(at)).collect();
        let to_foot = points.iter().map(|point| dist(*point, found.foot));
        let high = to_foot.fold(0.0, f64::max);
        let low = (found.distance - reach).max(self.space_before(&points, found));
        [low.max(0.0), high]
    }

    /// The space between `points` and the hull of the target, along the known shortest line.
    fn space_before(&self, points: &[Vec3], found: &Deviation) -> f64 {
        let away = sub(self.seen(found.at), found.foot);
        let Some(away) = normalize(away, SINGULARITY_TOL) else {
            return 0.0;
        };
        let height = |at: &Vec3| dot(*at, away);
        let nearest = points.iter().map(height).fold(f64::INFINITY, f64::min);
        nearest
            - self
                .hull
                .iter()
                .map(height)
                .fold(f64::NEG_INFINITY, f64::max)
    }
}

/// The place on the plane of the origin that the view shows at the same pixel as `at`.
fn shadow(at: Vec3, along: Vec3) -> Vec3 {
    sub(at, scale(along, dot(at, along)))
}

/// The shadow of the control points is exact for the full curve, and it keeps the parameters.
fn shadow_of(edge: &Shape, along: Vec3) -> Result<Shape, String> {
    let (curve, start, end) = edge_curve_and_range(edge)?;
    let native = topods::edge(edge).map_err(|cause| cause.to_string())?;
    let mut model = edge_to_bspline_model(&native, &curve, start, end)?;
    for pole in &mut model.poles {
        let [x, y, z] = shadow([pole.x, pole.y, pole.z], along);
        *pole = BsplinePoint3 { x, y, z };
    }
    build_nurbs_edge(&model).map(Shape::from)
}
