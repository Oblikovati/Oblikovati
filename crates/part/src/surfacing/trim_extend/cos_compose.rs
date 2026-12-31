// SPDX-License-Identifier: GPL-2.0-only
//! The space curve of a curve in the parameters of a surface (#4405).
use super::cos::{CurveOnSurface2D, RESIDUAL_LIMIT, closest_point_on_patch};
use crate::{
    surfacing::{
        curves::NurbsCurve3D,
        curves_math::{basis_funs_ders, find_span},
        primary_surfaces::NurbsSurfacePatch,
    },
    tolerances::FINE_NUMERIC_TOL,
    vec3,
};

type Vec3 = [f64; 3];

/// The space curve is cubic.
const DEGREE: usize = 3;
/// Each round halves a segment, and the error of a cubic segment then falls by 16.
const MAX_ROUNDS: usize = 14;
const CHECKS: [f64; 3] = [0.25, 0.5, 0.75];

/// The space curve of `on`, and its largest distance in cm from the surface.
///
/// Each segment is the cubic with the ends and the tangents of the exact curve. A segment does not
/// cross a knot, thus a corner of the curve stays a corner.
///
/// # Example
/// `let (curve, distance) = space_curve(&uv_curve, &patch)?;`
pub(crate) fn space_curve(
    on: &CurveOnSurface2D,
    patch: &NurbsSurfacePatch,
) -> Result<(NurbsCurve3D, f64), String> {
    let mut made = Composition {
        on,
        patch,
        ends: Vec::new(),
        poles: Vec::new(),
        worst: 0.0,
    };
    let (start, end) = on.domain();
    let mut knots = on.knots.clone();
    knots.retain(|knot| (start..=end).contains(knot));
    knots.dedup();
    for pair in knots.windows(2) {
        made.add([pair[0], pair[1]], MAX_ROUNDS)?;
    }
    made.join()
}

/// The parameters of the place on `patch` that is nearest to `point`, and their distance in cm.
///
/// # Example
/// `let (uv, distance) = foot_on_patch(&patch, [1.0, 2.0, 0.0]);`
pub(crate) fn foot_on_patch(patch: &NurbsSurfacePatch, point: Vec3) -> ([f64; 2], f64) {
    let uv = closest_point_on_patch(patch, point, None);
    (uv, vec3::dist(patch.eval(uv[0], uv[1]), point))
}

struct Composition<'a> {
    on: &'a CurveOnSurface2D,
    patch: &'a NurbsSurfacePatch,
    ends: Vec<f64>,
    poles: Vec<Vec3>,
    worst: f64,
}

impl Composition<'_> {
    fn add(&mut self, [from, to]: [f64; 2], rounds: usize) -> Result<(), String> {
        let middle = 0.5 * (from + to);
        let count = self.on.control_points.len();
        let span = find_span(count - 1, self.on.degree, middle, &self.on.knots);
        let segment = self.segment([from, to], span)?;
        let error = self.error(&segment, [from, to], span)?;
        if error > RESIDUAL_LIMIT && rounds > 0 {
            self.add([from, middle], rounds - 1)?;
            return self.add([middle, to], rounds - 1);
        }
        if error > RESIDUAL_LIMIT {
            return Err(format!(
                "the curve is {error} cm from its surface, expected {RESIDUAL_LIMIT} or less"
            ));
        }
        self.worst = self.worst.max(error);
        self.ends.push(from);
        self.poles.extend(&segment[..DEGREE]);
        Ok(())
    }

    fn segment(&self, [from, to]: [f64; 2], span: usize) -> Result<[Vec3; 4], String> {
        let (start, leave) = self.at(from, span)?;
        let (end, arrive) = self.at(to, span)?;
        let third = (to - from) / DEGREE as f64;
        Ok([
            start,
            vec3::add(start, vec3::scale(leave, third)),
            vec3::sub(end, vec3::scale(arrive, third)),
            end,
        ])
    }

    fn error(&self, segment: &[Vec3; 4], [from, to]: [f64; 2], span: usize) -> Result<f64, String> {
        let mut worst = 0.0_f64;
        for part in CHECKS {
            let (exact, _) = self.at(from + part * (to - from), span)?;
            worst = worst.max(vec3::dist(exact, bezier(segment, part)));
        }
        Ok(worst)
    }

    /// The place and the derivative at `t` of the polynomial piece `span`. At a knot, the two
    /// pieces can have different derivatives.
    fn at(&self, t: f64, span: usize) -> Result<(Vec3, Vec3), String> {
        let degree = self.on.degree;
        let basis = basis_funs_ders(span, t, degree, 1, &self.on.knots);
        let poles = &self.on.control_points[span - degree..=span];
        let sum = |order: usize| {
            let terms = basis[order].iter().zip(poles);
            terms.fold([0.0; 2], |[u, v], (n, pole)| {
                [u + n * pole[0], v + n * pole[1]]
            })
        };
        let ([u, v], [du, dv]) = (sum(0), sum(1));
        self.refuse_outside([u, v])?;
        let (point, along_u, along_v) = self.patch.eval_with_partials(u, v);
        let slope = vec3::add(vec3::scale(along_u, du), vec3::scale(along_v, dv));
        Ok((point, slope))
    }

    fn refuse_outside(&self, uv: [f64; 2]) -> Result<(), String> {
        let domain = [self.patch.u_domain(), self.patch.v_domain()];
        let is_in = |(at, (low, high)): (f64, (f64, f64))| {
            let margin = FINE_NUMERIC_TOL * (high - low);
            (low - margin..=high + margin).contains(&at)
        };
        if uv.into_iter().zip(domain).all(is_in) {
            return Ok(());
        }
        Err(format!(
            "the curve leaves the surface at the parameters {uv:?}, expected {domain:?}"
        ))
    }

    fn join(mut self) -> Result<(NurbsCurve3D, f64), String> {
        let (_, end) = self.on.domain();
        let span = self.on.control_points.len() - 1;
        self.poles.push(self.at(end, span)?.0);
        self.ends.push(end);
        let last = self.ends.len() - 1;
        let times = |place: usize| DEGREE + usize::from(place == 0 || place == last);
        let ends = self.ends.iter().enumerate();
        let knots = ends.flat_map(|(place, end)| std::iter::repeat_n(*end, times(place)));
        let curve = NurbsCurve3D::from_explicit(DEGREE, self.poles, None, knots.collect())?;
        Ok((curve, self.worst))
    }
}

fn bezier(poles: &[Vec3; 4], t: f64) -> Vec3 {
    let s = 1.0 - t;
    let weights = [s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t];
    let mut terms = poles.iter().zip(weights);
    terms.by_ref().fold([0.0; 3], |sum, (pole, weight)| {
        vec3::add(sum, vec3::scale(*pole, weight))
    })
}
