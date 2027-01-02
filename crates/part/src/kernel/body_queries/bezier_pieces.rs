// SPDX-License-Identifier: GPL-2.0-only
//! An edge or a face as exact rational Bezier pieces (#4405).
//!
//! A piece is in the hull of its control points. Thus the control points limit each value that a
//! search did not sample, and a narrow peak between two samples cannot stay hidden.

#[path = "bernstein_net.rs"]
pub(super) mod bernstein_net;

use super::{
    differential::edge_curve_and_range,
    nurbs_extract::{clamped_edge_spline, face_to_bspline_model},
};
use crate::{
    feature::non_parametric_base::BsplinePoint3,
    surfacing::primary_surfaces::NurbsSurfacePatch,
    tolerances::SINGULARITY_TOL,
    vec3::{dist, scale},
};
use bernstein_net::Net;
use martensite_tkbrep::{
    brep_adaptor::{BRepAdaptorCurve, BRepAdaptorSurface},
    topods::{self, Shape},
};

type Vec3 = [f64; 3];
type Homogeneous = [f64; 4];

/// A curve has one row of control points, and a patch has more.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Piece {
    rows: Vec<Vec<Homogeneous>>,
}

impl Piece {
    pub(crate) fn is_patch(&self) -> bool {
        self.rows.len() > 1
    }

    /// The homogeneous coordinates as polynomials.
    pub(super) fn nets(&self) -> [Net; 4] {
        std::array::from_fn(|axis| {
            let row = |row: &Vec<Homogeneous>| row.iter().map(|point| point[axis]).collect();
            Net::new(self.rows.iter().map(row).collect())
        })
    }

    /// The piece as a patch with the parameters 0 to 1. `u` goes from row to row.
    pub(super) fn patch(&self) -> NurbsSurfacePatch {
        let weights = |row: &Vec<Homogeneous>| row.iter().map(|point| point[3]).collect();
        let points = |row: &Vec<Homogeneous>| row.iter().map(place).collect();
        let [u_degree, v_degree] = [self.rows.len(), self.rows[0].len()].map(|count| count - 1);
        let knots = |degree| [vec![0.0; degree + 1], vec![1.0; degree + 1]].concat();
        NurbsSurfacePatch {
            u_degree,
            v_degree,
            u_knots: knots(u_degree),
            v_knots: knots(v_degree),
            cv_grid: self.rows.iter().map(points).collect(),
            weights: Some(self.rows.iter().map(weights).collect()),
        }
    }

    pub(crate) fn middle(&self) -> Vec3 {
        let columns: Vec<_> = self.rows.iter().map(|row| halves(row).1[0]).collect();
        place(&halves(&columns).1[0])
    }

    pub(crate) fn control_points(&self) -> impl Iterator<Item = Vec3> {
        self.rows.iter().flatten().map(place)
    }

    /// No place of the piece is farther from `from` than this.
    pub(crate) fn reach(&self, from: Vec3) -> f64 {
        let far = self.control_points().map(|point| dist(point, from));
        far.fold(0.0, f64::max)
    }

    /// Two parts of the piece, across its longer side.
    pub(crate) fn split(&self) -> [Self; 2] {
        let across = self.column_lengths();
        if self.is_patch() && across > self.row_lengths() {
            return self.turned().split_rows().map(|half| half.turned());
        }
        self.split_rows()
    }

    /// The length of a curve or the area of a patch, for a mean value of small pieces.
    pub(crate) fn size(&self) -> f64 {
        match self.is_patch() {
            true => self.row_lengths() * self.column_lengths(),
            false => self.row_lengths(),
        }
    }

    fn split_rows(&self) -> [Self; 2] {
        let (left, right) = self.rows.iter().map(|row| halves(row)).unzip();
        [Self { rows: left }, Self { rows: right }]
    }

    pub(super) fn turned(&self) -> Self {
        let column = |at: usize| self.rows.iter().map(|row| row[at]).collect();
        let rows = (0..self.rows[0].len()).map(column).collect();
        Self { rows }
    }

    /// The mean length of the rows of control points.
    fn row_lengths(&self) -> f64 {
        let length = |row: &Vec<Homogeneous>| -> f64 {
            let steps = row
                .windows(2)
                .map(|ends| dist(place(&ends[0]), place(&ends[1])));
            steps.sum()
        };
        self.rows.iter().map(length).sum::<f64>() / self.rows.len() as f64
    }

    fn column_lengths(&self) -> f64 {
        self.turned().row_lengths()
    }
}

/// The pieces of the part `range` (0 to 1) of an edge.
pub(crate) fn edge_pieces(edge: &Shape, range: [f64; 2]) -> Result<Vec<Piece>, String> {
    let (curve, start, end) = edge_curve_and_range(edge)?;
    let pieces = ranged_pieces(&curve, [start, end], range)?;
    Ok(pieces.into_iter().map(|(_, piece)| piece).collect())
}

/// The pieces of the full curve, each with its two ends in the parameters of the spline.
pub(super) fn curve_pieces(
    curve: &BRepAdaptorCurve,
    ends: [f64; 2],
) -> Result<Vec<([f64; 2], Piece)>, String> {
    ranged_pieces(curve, ends, [0.0, 1.0])
}

fn ranged_pieces(
    curve: &BRepAdaptorCurve,
    [start, end]: [f64; 2],
    range: [f64; 2],
) -> Result<Vec<([f64; 2], Piece)>, String> {
    let model = clamped_edge_spline(&curve.edge(), curve, start, end)?;
    let row = homogeneous(&model.poles, model.weights.as_deref());
    let knots = Knots::new(&model.knots, model.degree, row.len())?;
    let spans = knots.spans(range).into_iter().map(|(_, ends)| ends);
    let pieces = knots.pieces(&Piece { rows: vec![row] }, range);
    Ok(spans.zip(pieces).collect())
}

/// The pieces of the full surface of a face, also outside its borders.
pub(crate) fn face_pieces(face: &Shape) -> Result<Vec<Piece>, String> {
    Ok(face_strips(face)?.concat())
}

/// The pieces of [`face_pieces`]: a strip for each span along `v`, with a piece for each span along
/// `u`.
pub(super) fn face_strips(face: &Shape) -> Result<Vec<Vec<Piece>>, String> {
    let face = topods::face(face).map_err(|cause| cause.to_string())?;
    let surface = BRepAdaptorSurface::with_face(&face, true).map_err(|cause| cause.to_string())?;
    let model = face_to_bspline_model(&face, &surface)?;
    let points = homogeneous(&model.poles, model.weights.as_deref());
    let [count_u, count_v] = [model.poles_u, model.poles_v].map(|count| count.max(1) as usize);
    let along_u = Knots::new(&model.knots_u, model.degree_u, count_u)?;
    let along_v = Knots::new(&model.knots_v, model.degree_v, count_v)?;
    let grid = Piece {
        rows: points.chunks(count_v).map(<[_]>::to_vec).collect(),
    };
    let strips = along_v.pieces(&grid, [0.0, 1.0]);
    let strips = strips.iter().map(Piece::turned);
    Ok(strips.map(|it| along_u.pieces(&it, [0.0, 1.0])).collect())
}

struct Knots<'a> {
    knots: &'a [f64],
    degree: usize,
}

impl<'a> Knots<'a> {
    fn new(knots: &'a [f64], degree: i32, count: usize) -> Result<Self, String> {
        let degree = usize::try_from(degree).unwrap_or_default();
        if degree == 0 || knots.len() != count + degree + 1 {
            return Err(format!(
                "spline of degree {degree} with {count} poles and {} knots: expected {} knots",
                knots.len(),
                count + degree + 1
            ));
        }
        Ok(Self { knots, degree })
    }

    /// Each row of `grid` has the control points of a spline with these knots.
    fn pieces(&self, grid: &Piece, range: [f64; 2]) -> Vec<Piece> {
        let piece = |span| Piece {
            rows: grid.rows.iter().map(|row| self.bezier(row, span)).collect(),
        };
        self.spans(range).into_iter().map(piece).collect()
    }

    /// The index and the two ends of each knot span in the part `range` of the curve.
    fn spans(&self, range: [f64; 2]) -> Vec<(usize, [f64; 2])> {
        let last = self.knots.len() - self.degree - 1;
        let (start, end) = (self.knots[self.degree], self.knots[last]);
        let [low, high] = range.map(|part| start + (end - start) * part);
        let smallest = SINGULARITY_TOL * (end - start);
        let cut = |at: usize| [self.knots[at].max(low), self.knots[at + 1].min(high)];
        let spans = (self.degree..last).map(|at| (at, cut(at)));
        spans.filter(|(_, [a, b])| b - a > smallest).collect()
    }

    /// The Bezier control points of the interval `[a, b]` in the knot span `at`: the blossom of
    /// the spline at a mix of the two ends.
    fn bezier(&self, poles: &[Homogeneous], (at, [a, b]): (usize, [f64; 2])) -> Vec<Homogeneous> {
        let point = |ends: usize| {
            let mut local = poles[at - self.degree..=at].to_vec();
            for level in 1..=self.degree {
                let to = if level <= ends { b } else { a };
                for index in (level..=self.degree).rev() {
                    let low = self.knots[at - self.degree + index];
                    let high = self.knots[at + 1 + index - level];
                    let part = (to - low) / (high - low);
                    local[index] = mix(&local[index - 1], &local[index], part);
                }
            }
            local[self.degree]
        };
        (0..=self.degree).map(point).collect()
    }
}

fn homogeneous(points: &[BsplinePoint3], weights: Option<&[f64]>) -> Vec<Homogeneous> {
    let weight = |index: usize| weights.map_or(1.0, |weights| weights[index]);
    let points = points.iter().enumerate();
    points
        .map(|(index, p)| {
            let w = weight(index);
            [p.x * w, p.y * w, p.z * w, w]
        })
        .collect()
}

fn place(&[x, y, z, w]: &Homogeneous) -> Vec3 {
    scale([x, y, z], w.recip())
}

fn mix(from: &Homogeneous, to: &Homogeneous, part: f64) -> Homogeneous {
    std::array::from_fn(|axis| from[axis] + (to[axis] - from[axis]) * part)
}

/// The control points of the two halves (de Casteljau).
fn halves(points: &[Homogeneous]) -> (Vec<Homogeneous>, Vec<Homogeneous>) {
    let mut level = points.to_vec();
    let (mut left, mut right) = (vec![level[0]], vec![level[level.len() - 1]]);
    while level.len() > 1 {
        level = level
            .windows(2)
            .map(|ends| mix(&ends[0], &ends[1], 0.5))
            .collect();
        left.push(level[0]);
        right.push(level[level.len() - 1]);
    }
    right.reverse();
    (left, right)
}
