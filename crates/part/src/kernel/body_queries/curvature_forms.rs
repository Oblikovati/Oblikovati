// SPDX-License-Identifier: GPL-2.0-only
//! The curvature of an exact Bezier patch as polynomials, and its limits on a piece (#4405).
//!
//! With the homogeneous patch `(A, w)`, the normal of the surface is `C / w^3`, where `C` is a
//! polynomial. The mean curvature is `w R / (2 |C|^3)` and the Gaussian one is `w^4 Q / |C|^4`, where
//! `R` and `Q` are also polynomials. Thus the Bernstein coefficients limit the curvature between all
//! samples.

use crate::{
    kernel::body_queries::{
        bezier_pieces::{
            Piece,
            bernstein_net::{Along, Net},
        },
        differential::{FaceCurvatureSample, compute_surface_curvature},
    },
    tolerances::{CONFUSION_TOL, SINGULARITY_TOL},
    vec3::{add, cross as across, dist, norm, normalize, scale, sub},
};

/// A vector as three polynomials.
type Nets = [Net; 3];

/// Which curvature of a surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CurvatureType {
    Mean,
    Gaussian,
    /// The principal curvature that is nearer to zero.
    PrincipalMin,
    /// The principal curvature that is farther from zero.
    PrincipalMax,
}

impl CurvatureType {
    pub(crate) fn of(self, sample: &FaceCurvatureSample) -> f64 {
        let (k1, k2) = (sample.k1, sample.k2);
        let [near, far] = if k1.abs() < k2.abs() {
            [k1, k2]
        } else {
            [k2, k1]
        };
        match self {
            Self::Mean => sample.mean,
            Self::Gaussian => sample.gaussian,
            Self::PrincipalMin => near,
            Self::PrincipalMax => far,
        }
    }
}

/// The smallest and the largest possible mean and Gaussian curvature.
#[derive(Clone, Copy, Debug)]
struct Limits {
    mean: [f64; 2],
    gaussian: [f64; 2],
}

/// The polynomials of one piece: the patch, its weight, and the parts of its curvatures.
#[derive(Clone, Debug)]
pub(super) struct CurvatureForms {
    /// A place near the piece. The differences of large coordinates would lose digits.
    origin: [f64; 3],
    /// The coordinates from the origin, each times the weight.
    place: Nets,
    weight: Net,
    /// The square of the length of the normal `C`.
    normal: Net,
    mean: Net,
    gaussian: Net,
    /// A smaller square of the length of the normal is not known well enough for a limit.
    least_normal: f64,
}

/// The normal of a place without a tangent plane, as a part of the largest one.
const NO_NORMAL: f64 = 1.0e-5; // tol:singular-normal

impl CurvatureForms {
    pub(super) fn new(piece: &Piece) -> Self {
        let origin = piece.control_points().next().unwrap_or_default();
        let [x, y, z, weight] = piece.nets().map(Net::with_second_degree);
        let moved = |net: Net, axis: usize| net.plus(-origin[axis], &weight);
        let place = [moved(x, 0), moved(y, 1), moved(z, 2)];
        let [normal, mean, gaussian] = curvature_nets(&place, &weight);
        let least_normal = NO_NORMAL.powi(2) * normal.limits()[1];
        Self {
            origin,
            place,
            weight,
            normal,
            mean,
            gaussian,
            least_normal,
        }
    }

    pub(super) fn split(&self, along: Along) -> [Self; 2] {
        let nets = self.nets().map(|net| net.split(along));
        [0, 1].map(|side| self.with_nets(std::array::from_fn(|at| nets[at][side].clone())))
    }

    fn with_nets(&self, [x, y, z, weight, normal, mean, gaussian]: [Net; 7]) -> Self {
        let (origin, least_normal) = (self.origin, self.least_normal);
        let place = [x, y, z];
        Self {
            origin,
            place,
            weight,
            normal,
            mean,
            gaussian,
            least_normal,
        }
    }

    fn nets(&self) -> [&Net; 7] {
        let [x, y, z] = &self.place;
        [
            x,
            y,
            z,
            &self.weight,
            &self.normal,
            &self.mean,
            &self.gaussian,
        ]
    }

    pub(super) fn corner_places(&self) -> [[f64; 3]; 4] {
        let weights = self.weight.corners();
        let place = self.place.each_ref().map(Net::corners);
        std::array::from_fn(|corner| {
            let from_origin = place.map(|values| values[corner] / weights[corner]);
            add(self.origin, from_origin)
        })
    }

    /// The piece is not farther from its first corner than this.
    pub(super) fn reach(&self) -> f64 {
        let weights: Vec<f64> = self.weight.coefficients().collect();
        let place = self
            .place
            .each_ref()
            .map(|net| net.coefficients().zip(&weights));
        let [x, y, z] = place.map(|axis| axis.map(|(value, weight)| value / weight));
        let points: Vec<_> = x.zip(y).zip(z).map(|((x, y), z)| [x, y, z]).collect();
        points
            .iter()
            .map(|point| dist(*point, points[0]))
            .fold(0.0, f64::max)
    }

    /// The curvature at the four corners; `None` where the surface has no tangent plane. The
    /// derivatives of the piece itself have more correct digits than the polynomials of the limits.
    pub(super) fn corner_values(&self, kind: CurvatureType) -> [Option<f64>; 4] {
        self.corner_frames().map(|frame| Some(kind.of(&frame?.0)))
    }

    /// The curvature and the unit normal at each corner.
    fn corner_frames(&self) -> [Option<(FaceCurvatureSample, [f64; 3])>; 4] {
        let at = Slope {
            place: self.place.clone(),
            weight: self.weight.clone(),
        };
        let first = [Along::U, Along::V].map(|along| at.again(along));
        let second = second_slopes(&first).map(|slope| slope.corners());
        let (at, first) = (at.corners(), first.map(|slope| slope.corners()));
        let ends: [_; 4] = std::array::from_fn(|corner| {
            let (first, second) = (first.map(|it| it[corner]), second.map(|it| it[corner]));
            SurfaceEnd::new(at[corner], first, second)
        });
        let size = |axis: usize| ends.iter().map(move |end| norm(end.first[axis]));
        let largest = [0, 1].map(|axis| size(axis).fold(0.0, f64::max));
        ends.map(|end| end.curvature(largest))
    }

    /// The center and the square of the radius of the sphere that touches the first good corner.
    pub(super) fn touching_sphere(&self) -> Option<([f64; 3], f64)> {
        let mut corners = self.corner_frames().into_iter().zip(self.corner_places());
        let (sample, normal, at) =
            corners.find_map(|(frame, at)| frame.map(|(it, n)| (it, n, at)))?;
        let radius = Some(sample.mean.recip()).filter(|radius| radius.is_finite())?;
        Some((add(at, scale(normal, radius)), radius * radius))
    }

    /// Whether the full piece is on a sphere. The coefficients prove it, and no samples.
    pub(super) fn is_on_sphere(&self, (center, square): ([f64; 3], f64)) -> bool {
        let center = sub(center, self.origin);
        let [x, y, z] =
            std::array::from_fn(|axis| self.place[axis].clone().plus(-center[axis], &self.weight));
        let from_center = [x, y, z];
        let error = dot(&from_center, &from_center)
            .plus(-square, &self.weight.times(&self.weight))
            .limits();
        let largest = self.weight.limits()[1].powi(2) * 2.0 * square.sqrt() * CONFUSION_TOL;
        error[0].abs().max(error[1].abs()) <= largest
    }

    /// No place of the piece has a curvature outside these limits.
    pub(super) fn limits(&self, kind: CurvatureType) -> [f64; 2] {
        let nets = [&self.weight, &self.normal, &self.mean, &self.gaussian];
        let nets = nets.map(Net::limits);
        let limits = Limits::of(nets).filter(|_| nets[1][0] > self.least_normal);
        limits.map_or([f64::NEG_INFINITY, f64::INFINITY], |limits| {
            limits.range_of(kind)
        })
    }
}

/// The squared length of the normal, then `R` and `Q` of the two curvatures.
fn curvature_nets(place: &Nets, weight: &Net) -> [Net; 3] {
    let first = [Along::U, Along::V].map(|along| Slope::new(place, weight, along));
    let plane = tangent_plane(&(place, weight), &first);
    let [second_u, mixed, second_v] = second_slopes(&first).map(|slope| on_plane(&plane, &slope));
    let [along_u, along_v] = first.map(|slope| slope.of_surface(place, weight));
    let mean = dot(&along_u, &along_u)
        .times(&second_v)
        .plus(-2.0, &dot(&along_u, &along_v).times(&mixed))
        .plus(1.0, &dot(&along_v, &along_v).times(&second_u));
    let gaussian = second_u.times(&second_v).plus(-1.0, &mixed.times(&mixed));
    [dot(&plane.0, &plane.0), mean, gaussian]
}

/// The derivatives along `uu`, `uv`, and `vv`.
fn second_slopes([along_u, along_v]: &[Slope; 2]) -> [Slope; 3] {
    [
        along_u.again(Along::U),
        along_u.again(Along::V),
        along_v.again(Along::V),
    ]
}

impl Limits {
    fn of([weight, normal, mean, gaussian]: [[f64; 2]; 4]) -> Option<Self> {
        if normal[0] <= f64::MIN_POSITIVE || weight[0] <= 0.0 {
            return None;
        }
        let inverse = [1.0 / normal[1], 1.0 / normal[0]];
        let of_normal = |power: f64| inverse.map(|it| it.powf(power));
        let mean = product(product(weight, mean), of_normal(1.5));
        let fourth = weight.map(|it| it.powi(4));
        Some(Self {
            mean: mean.map(|it| 0.5 * it),
            gaussian: product(product(fourth, gaussian), of_normal(2.0)),
        })
    }

    fn range_of(&self, kind: CurvatureType) -> [f64; 2] {
        match kind {
            CurvatureType::Mean => self.mean,
            CurvatureType::Gaussian => self.gaussian,
            CurvatureType::PrincipalMin => self.principal(-1.0),
            CurvatureType::PrincipalMax => self.principal(1.0),
        }
    }

    /// The principal curvature with the larger size (`side` 1) has the sign of the mean curvature.
    fn principal(&self, side: f64) -> [f64; 2] {
        let [low, high] = self.mean;
        let size = [low.abs().min(high.abs()), low.abs().max(high.abs())];
        let least = if low * high <= 0.0 { 0.0 } else { size[0] };
        let square = [least * least, size[1] * size[1]];
        let [near, far] = [square[0] - self.gaussian[1], square[1] - self.gaussian[0]]
            .map(|it| it.max(0.0).sqrt());
        let sized = match side > 0.0 {
            true => [least + near, size[1] + far],
            false => [least - far, size[1] - near],
        };
        match (low >= 0.0, high <= 0.0) {
            (true, _) => sized,
            (_, true) => [-sized[1], -sized[0]],
            _ => {
                let most = sized[0].abs().max(sized[1].abs());
                [-most, most]
            }
        }
    }
}

/// The limits of a product of two values.
fn product(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    let all = [a[0] * b[0], a[0] * b[1], a[1] * b[0], a[1] * b[1]];
    [
        all.into_iter().fold(f64::INFINITY, f64::min),
        all.into_iter().fold(f64::NEG_INFINITY, f64::max),
    ]
}

/// The derivative of the homogeneous patch in one direction.
struct Slope {
    place: Nets,
    weight: Net,
}

impl Slope {
    fn new(place: &Nets, weight: &Net, along: Along) -> Self {
        Self {
            place: place.each_ref().map(|net| net.derivative(along)),
            weight: weight.derivative(along),
        }
    }

    /// The homogeneous vector at each corner.
    fn corners(&self) -> [[f64; 4]; 4] {
        let [x, y, z] = self.place.each_ref().map(Net::corners);
        let weight = self.weight.corners();
        std::array::from_fn(|at| [x[at], y[at], z[at], weight[at]])
    }

    fn again(&self, along: Along) -> Self {
        Self::new(&self.place, &self.weight, along)
    }

    /// The derivative of the surface times the square of the weight.
    fn of_surface(&self, place: &Nets, weight: &Net) -> Nets {
        std::array::from_fn(|axis| {
            let along = self.place[axis].times(weight);
            along.plus(-1.0, &place[axis].times(&self.weight))
        })
    }
}

/// The derivatives of the surface at a corner.
struct SurfaceEnd {
    first: [[f64; 3]; 2],
    second: [[f64; 3]; 3],
}

impl SurfaceEnd {
    /// The quotient rule for the homogeneous derivatives along `u` and `v`, and along `uu`, `uv`, and
    /// `vv`.
    fn new(at: [f64; 4], first: [[f64; 4]; 2], second: [[f64; 4]; 3]) -> Self {
        let place = |[x, y, z, _]: [f64; 4]| scale([x, y, z], 1.0 / at[3]);
        let less =
            |from: [f64; 3], weight: f64, part: [f64; 3]| sub(from, scale(part, weight / at[3]));
        let slopes = first.map(|it| less(place(it), it[3], place(at)));
        let again = |index: usize, [a, b]: [usize; 2]| {
            let value = less(place(second[index]), second[index][3], place(at));
            less(less(value, first[a][3], slopes[b]), first[b][3], slopes[a])
        };
        Self {
            first: slopes,
            second: [again(0, [0, 0]), again(1, [0, 1]), again(2, [1, 1])],
        }
    }

    fn curvature(self, largest: [f64; 2]) -> Option<(FaceCurvatureSample, [f64; 3])> {
        let [du, dv] = self.first;
        let is_flat = |axis: usize| norm(self.first[axis]) <= NO_NORMAL * largest[axis];
        if is_flat(0) || is_flat(1) {
            return None;
        }
        let units = [normalize(du, 0.0)?, normalize(dv, 0.0)?];
        let normal = normalize(across(units[0], units[1]), SINGULARITY_TOL)?;
        let [duu, duv, dvv] = self.second;
        Some((
            compute_surface_curvature(du, dv, duu, duv, dvv, normal),
            normal,
        ))
    }
}

/// The tangent plane at each place: a normal and a height. A homogeneous point on it gives zero.
fn tangent_plane((at, weight): &(&Nets, &Net), [u, v]: &[Slope; 2]) -> (Nets, Net) {
    let normal = scaled(&cross(&u.place, &v.place), weight);
    let normal = added(normal, &scaled(&cross(&v.place, at), &u.weight));
    let normal = added(normal, &scaled(&cross(at, &u.place), &v.weight));
    let height = dot(at, &cross(&u.place, &v.place));
    (normal, height)
}

fn on_plane((normal, height): &(Nets, Net), slope: &Slope) -> Net {
    dot(normal, &slope.place).plus(-1.0, &height.times(&slope.weight))
}

fn scaled(vector: &Nets, factor: &Net) -> Nets {
    vector.each_ref().map(|net| net.times(factor))
}

fn added(vector: Nets, other: &Nets) -> Nets {
    let mut others = other.iter();
    vector.map(|net| {
        others
            .next()
            .map_or(net.clone(), |other| net.plus(1.0, other))
    })
}

fn cross(a: &Nets, b: &Nets) -> Nets {
    [(1, 2), (2, 0), (0, 1)].map(|(p, q)| a[p].times(&b[q]).plus(-1.0, &a[q].times(&b[p])))
}

fn dot(a: &Nets, b: &Nets) -> Net {
    let [x, y, z] = std::array::from_fn(|axis| a[axis].times(&b[axis]));
    x.plus(1.0, &y).plus(1.0, &z)
}
