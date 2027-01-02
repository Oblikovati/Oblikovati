// SPDX-License-Identifier: GPL-2.0-only
//! The curve in space that two views show, such as a plan and an elevation (#4405).
//!
//! Each curve goes along its direction, and the result is where the two sheets meet. Along the line that is
//! square to both directions, the two curves and the result have the same place.
use super::{
    math::{GEOM_EPS, plane_through},
    sample_fit::fit_through,
};
use crate::{
    surfacing::curves::NurbsCurve3D,
    tolerances::CONFUSION_TOL,
    vec3::{add, cross, dot, normalize, scale, sub},
};

type Vec3 = [f64; 3];

/// Places on a curve in the search for its plane and for its turns.
const PLACES: usize = 128;
/// Halvings of a range of parameters: the last one is smaller than the rounding error.
const HALVINGS: usize = 54;
const NO_OVERLAP: &str = "projections do not overlap";

/// The curve that looks like `first` along its direction and like `second` along its direction. Without
/// `directions`, each one is square to the plane of its curve.
///
/// # Example
/// ```ignore
/// let rail = combine_projections([&plan, &elevation], None)?;
/// ```
pub fn combine_projections(
    curves: [&NurbsCurve3D; 2],
    directions: Option<[Vec3; 2]>,
) -> Result<NurbsCurve3D, String> {
    let [first, second] = match directions {
        Some(given) => given,
        None => [square_to(curves[0])?, square_to(curves[1])?],
    };
    let along = shared_line([first, second])?;
    let views = [(curves[0], first), (curves[1], second)];
    let views = views.map(|(curve, direction)| View::new(curve, direction, along));
    // A curve that turns back has two places at one height, thus the other one must follow it.
    match views {
        [guide, follower] if follower.is_rising_or_falling() => meet(&guide, &follower),
        [follower, guide] if follower.is_rising_or_falling() => meet(&guide, &follower),
        _ => Err(
            "both curves turn back along their common direction: expected one that does not".into(),
        ),
    }
}

fn square_to(curve: &NurbsCurve3D) -> Result<Vec3, String> {
    let points: Vec<Vec3> = places(curve).map(|at| curve.eval(at)).collect();
    let (origin, normal) = plane_through(&points)
        .map_err(|_| "a straight curve has no plane: set the direction of each curve")?;
    let off = points.iter().map(|at| dot(sub(*at, origin), normal).abs());
    let off = off.fold(0.0, f64::max);
    if off > CONFUSION_TOL {
        return Err(format!(
            "a curve is {off:e} cm out of its plane: expected a planar curve, or a direction for each curve"
        ));
    }
    Ok(normal)
}

fn shared_line([a, b]: [Vec3; 2]) -> Result<Vec3, String> {
    let unit = |v: Vec3| normalize(v, GEOM_EPS);
    let line = unit(a).zip(unit(b)).map(|(a, b)| cross(a, b));
    let line = line.and_then(|line| normalize(line, crate::tolerances::SINGULARITY_TOL));
    line.ok_or_else(|| format!("directions {a:?} and {b:?}: expected two that are not parallel"))
}

fn places(curve: &NurbsCurve3D) -> impl Iterator<Item = f64> {
    let (start, end) = curve.domain();
    (0..=PLACES).map(move |i| start + (end - start) * i as f64 / PLACES as f64)
}

/// A curve, the direction in which it is seen, and the line that both views share.
struct View<'a> {
    curve: &'a NurbsCurve3D,
    direction: Vec3,
    along: Vec3,
}

impl<'a> View<'a> {
    fn new(curve: &'a NurbsCurve3D, direction: Vec3, along: Vec3) -> Self {
        Self {
            curve,
            direction,
            along,
        }
    }

    fn height(&self, at: f64) -> f64 {
        dot(self.curve.eval(at), self.along)
    }

    fn heights(&self) -> Vec<f64> {
        places(self.curve).map(|at| self.height(at)).collect()
    }

    fn is_rising_or_falling(&self) -> bool {
        let heights = self.heights();
        let rises = |pair: &[f64]| pair[1] > pair[0];
        let first = rises(&heights[..2]);
        let steps = heights.windows(2);
        steps
            .into_iter()
            .all(|pair| rises(pair) == first && pair[0] != pair[1])
    }

    /// The lowest and the highest place along the shared line.
    fn range(&self) -> [f64; 2] {
        let heights = self.heights().into_iter();
        heights.fold([f64::INFINITY, f64::NEG_INFINITY], |[low, high], it| {
            [low.min(it), high.max(it)]
        })
    }

    /// The parameter at `height` of a curve that does not turn back.
    fn at_height(&self, height: f64) -> f64 {
        let (mut low, mut high) = self.curve.domain();
        let rises = self.height(high) > self.height(low);
        for _ in 0..HALVINGS {
            let middle = 0.5 * (low + high);
            match (self.height(middle) < height) == rises {
                true => low = middle,
                false => high = middle,
            }
        }
        0.5 * (low + high)
    }
}

fn meet(guide: &View<'_>, follower: &View<'_>) -> Result<NurbsCurve3D, String> {
    let [start, end] = shared_part(guide, follower)?;
    // The rest of the direction of the follower that the shared line does not have.
    let out = cross(follower.direction, guide.along);
    let slope = dot(guide.direction, out);
    fit_through(|part| {
        let at = start + part * (end - start);
        let from = guide.curve.eval(at);
        let to = follower.curve.eval(follower.at_height(guide.height(at)));
        let way = dot(sub(to, from), out) / slope;
        Ok(add(from, scale(guide.direction, way)))
    })
}

/// The parameters of the guide between which the follower has the same heights.
fn shared_part(guide: &View<'_>, follower: &View<'_>) -> Result<[f64; 2], String> {
    let ([low, high], [least, most]) = (guide.range(), follower.range());
    let (from, to) = (low.max(least), high.min(most));
    if to - from <= CONFUSION_TOL {
        return Err(NO_OVERLAP.into());
    }
    let (start, end) = guide.curve.domain();
    if low >= least - CONFUSION_TOL && high <= most + CONFUSION_TOL {
        return Ok([start, end]);
    }
    if !guide.is_rising_or_falling() {
        return Err(format!(
            "the curve that turns back is {low} to {high} cm along the common direction: expected it inside {least} to {most} cm"
        ));
    }
    let mut part = [guide.at_height(from), guide.at_height(to)];
    part.sort_by(f64::total_cmp);
    Ok(part)
}
