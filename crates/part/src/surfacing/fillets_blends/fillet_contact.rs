// SPDX-License-Identifier: GPL-2.0-only
//! The stations of a fillet that starts at a given contact line on its first surface (#4405).
//!
//! The contact line gives the size: at each of its points one ball touches the first surface there
//! and also touches the second surface. The sections and the surface through them are those of a
//! fillet with a radius.

use super::super::{
    NurbsCurve3D, primary_surfaces::NurbsSurfacePatch, trim_extend::cos::closest_point_on_patch,
};
use super::contact_line::ContactLine;
use super::fillet_ball::{BallDrive, BallProblem, solve_ball_station};
use super::fillet_solver::FilletStation;
use crate::{tolerances, vec3};
use serde::{Deserialize, Serialize};

/// The number of parts of the contact line in the search for the part that has a fillet.
const PROBES: usize = 64;
/// Each step divides the distance to the end of that part by two.
const END_STEPS: usize = 40;
/// tol:short-edge - 0.001 mm; a section with a smaller radius is a point.
const LEAST_RADIUS_CM: f64 = 1.0e-4;
/// tol:contact - 1e-4 cm; a point of the contact line is at most this far from its surface.
const ON_SURFACE_CM: f64 = tolerances::PLANARITY_SEW_TOL;

/// The contact line of a fillet and the options that only such a fillet has.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilletContact {
    /// Curves on the first surface that continue each other.
    pub curves: Vec<NurbsCurve3D>,
    /// Put the fillet on the opposite side of the first surface.
    pub flip: bool,
    /// The used part of the contact line, as fractions of its length.
    pub range: [f64; 2],
    /// The sections are at equal parameters of the contact line, not at equal distances.
    pub follows_line: bool,
    /// The user selected the curves as a chain.
    pub chain: bool,
}

impl FilletContact {
    /// The full length of `curves`, with the default of the other options.
    ///
    /// Example: `let contact = FilletContact::along(vec![line]);`
    pub fn along(curves: Vec<NurbsCurve3D>) -> Self {
        Self {
            curves,
            flip: false,
            range: [0.0, 1.0],
            follows_line: false,
            chain: false,
        }
    }
}

/// The part of the contact line that has a fillet, and the sides of the two surfaces.
#[derive(Clone, Copy, Debug)]
pub(super) struct ContactRun {
    /// Places on the line, see [`ContactLine`].
    pub ends: [f64; 2],
    pub signs: (f64, f64),
    /// The same part as fractions of the length of the line.
    pub part: [f64; 2],
}

type ContactFoot = ((f64, f64), [f64; 3], [f64; 3]);

/// The ball at one place of the contact line.
#[derive(Clone, Copy)]
struct ContactBall {
    sign_b: f64,
    station: FilletStation,
}

pub(super) struct ContactTrace<'a> {
    surfaces: [&'a NurbsSurfacePatch; 2],
    contact: &'a FilletContact,
    line: ContactLine<'a>,
    /// No ball between the two surfaces is larger.
    reach: f64,
}

impl<'a> ContactTrace<'a> {
    pub(super) fn new(
        surfaces: [&'a NurbsSurfacePatch; 2],
        contact: &'a FilletContact,
    ) -> Result<Self, String> {
        let [start, end] = contact.range;
        if !(0.0 <= start && start < end && end <= 1.0) {
            return Err(format!(
                "range {start} to {end}: expected 0 <= rangeStart < rangeEnd <= 1"
            ));
        }
        let line = ContactLine::new(&contact.curves)?;
        let reach = 2.0 * size_of(surfaces);
        Ok(Self {
            surfaces,
            contact,
            line,
            reach,
        })
    }

    /// The default side is that of the normal of the first surface, when it has a fillet.
    pub(super) fn run(&self) -> Result<ContactRun, String> {
        let sides = [1.0, -1.0].map(|sign| self.longest_run(sign));
        let [front, back] = &sides;
        let (default, other) = match front.is_ok() {
            true => (front, back),
            false => (back, front),
        };
        let chosen = if self.contact.flip { other } else { default };
        chosen.clone()
    }

    /// `count` sections in the run at equal parts of it, and these parts.
    pub(super) fn stations(
        &self,
        run: &ContactRun,
        count: usize,
    ) -> Result<(Vec<f64>, Vec<FilletStation>), String> {
        let part = |i: usize| i as f64 / (count - 1) as f64;
        let parts: Vec<f64> = (0..count).map(part).collect();
        let stations = parts.iter().map(|part| self.station_at(run, *part));
        let stations = stations.collect::<Result<_, _>>()?;
        Ok((parts, stations))
    }

    /// The section at a part of the run, from 0 to 1.
    pub(super) fn station_at(&self, run: &ContactRun, part: f64) -> Result<FilletStation, String> {
        let ball = self.ball(self.place(run.ends, part), run.signs.0)?;
        Ok(ball.station)
    }

    /// The place at a part of the parameters, or at a part of the length.
    fn place(&self, [first, last]: [f64; 2], part: f64) -> f64 {
        let between = |a: f64, b: f64| a + part * (b - a);
        // The length has an error, and the ends are exact.
        match part {
            0.0 => first,
            1.0 => last,
            _ if self.contact.follows_line => between(first, last),
            _ => {
                let [from, to] = [first, last].map(|place| self.line.length_at(place));
                self.line.place_at(between(from, to))
            }
        }
    }

    fn longest_run(&self, sign_a: f64) -> Result<ContactRun, String> {
        let [from, to] = self.contact.range;
        let at = |i: usize| from + (to - from) * i as f64 / PROBES as f64;
        let places: Vec<f64> = (0..=PROBES).map(|i| self.line.place_at(at(i))).collect();
        let balls: Vec<_> = places.iter().map(|at| self.ball(*at, sign_a)).collect();
        let side = |ball: &Result<ContactBall, _>| ball.as_ref().ok().map(|ball| ball.sign_b);
        let sides: Vec<_> = balls.iter().map(side).collect();
        let Some((first, last)) = longest_equal(&sides) else {
            let middle = balls.into_iter().nth(PROBES / 2).and_then(Result::err);
            let unknown = || "the contact line has no part with a fillet".into();
            return Err(middle.unwrap_or_else(unknown));
        };
        let signs = (sign_a, sides[first].unwrap_or(1.0));
        Ok(self.run_between(&places, [first, last], signs))
    }

    /// The run with a ball from the place `first` to the place `last`.
    fn run_between(
        &self,
        places: &[f64],
        [first, last]: [usize; 2],
        signs: (f64, f64),
    ) -> ContactRun {
        // The first and the last place have no neighbor, thus the run ends there.
        let end = |good: usize, bad: Option<&f64>| match bad {
            Some(bad) => self.run_end([places[good], *bad], signs),
            None => places[good],
        };
        let before = first.checked_sub(1).and_then(|bad| places.get(bad));
        let ends = [end(first, before), end(last, places.get(last + 1))];
        ContactRun {
            ends,
            signs,
            part: ends.map(|place| self.line.length_at(place)),
        }
    }

    /// The last place with a ball between a place with one and a place without one.
    fn run_end(&self, [mut good, mut bad]: [f64; 2], (sign_a, sign_b): (f64, f64)) -> f64 {
        for _ in 0..END_STEPS {
            let middle = 0.5 * (good + bad);
            let ball = self.ball(middle, sign_a);
            match ball.is_ok_and(|ball| ball.sign_b == sign_b) {
                true => good = middle,
                false => bad = middle,
            }
        }
        good
    }

    /// The parameters, the point, and the normal of the first surface at `place` on the line.
    fn contact_foot(&self, place: f64) -> Result<ContactFoot, String> {
        let first = self.surfaces[0];
        let point = self.line.eval(place);
        let [ua, va] = closest_point_on_patch(first, point, None);
        let (foot, normal) = first
            .eval_point_and_normal(ua, va)
            .ok_or("the first surface has no normal at the contact line")?;
        let gap = vec3::dist(foot, point);
        if gap > ON_SURFACE_CM {
            return Err(format!(
                "the contact line is {gap:.3e} cm from the first surface: expected a line on it"
            ));
        }
        Ok(((ua, va), foot, normal))
    }

    fn ball(&self, place: f64, sign_a: f64) -> Result<ContactBall, String> {
        let [first, second] = self.surfaces;
        let (uv, foot, normal) = self.contact_foot(place)?;
        let inward = vec3::scale(normal, sign_a);
        let (sign_b, seed) = self.seed(foot, inward).ok_or_else(|| no_ball_text(foot))?;
        let reach = self.reach;
        let problem = BallProblem {
            sa: first,
            sb: second,
            sign_a,
            sign_b,
            drive: BallDrive::Contact { uv, reach },
        };
        let (_, station) = solve_ball_station(&problem, seed).map_err(|_| no_ball_text(foot))?;
        if station.radius < LEAST_RADIUS_CM {
            return Err(no_ball_text(foot));
        }
        Ok(ContactBall { sign_b, station })
    }

    /// The side of the second surface with the contact line, and the ball for its tangent plane.
    fn seed(&self, point: [f64; 3], inward: [f64; 3]) -> Option<(f64, [f64; 3])> {
        let second = self.surfaces[1];
        let mut near = closest_point_on_patch(second, point, None);
        let mut found = None;
        // The tangent plane at the first foot can be far from the one at the contact.
        for _ in 0..3 {
            let (foot, normal) = second.eval_point_and_normal(near[0], near[1])?;
            let height = vec3::dot(vec3::sub(point, foot), normal);
            let sign = if height < 0.0 { -1.0 } else { 1.0 };
            let opening = 1.0 - sign * vec3::dot(inward, normal);
            if opening < tolerances::GEOMETRIC_COINCIDENCE_TOL {
                return found;
            }
            let radius = (height.abs() / opening).min(self.reach);
            let center = vec3::add(point, vec3::scale(inward, radius));
            near = closest_point_on_patch(second, center, None);
            found = Some((sign, [radius / self.reach, near[0], near[1]]));
        }
        found
    }
}

fn no_ball_text(point: [f64; 3]) -> String {
    const MM_PER_CM: f64 = 10.0;
    let [x, y, z] = point.map(|at| at * MM_PER_CM);
    format!(
        "No fillet at the contact line near ({x:.1}, {y:.1}, {z:.1}) mm: no ball that touches the \
         first surface there also touches the second surface. Extend the second surface, or use \
         Flip Fillet."
    )
}

/// The diagonal of the box around the poles of both surfaces.
fn size_of(surfaces: [&NurbsSurfacePatch; 2]) -> f64 {
    let (mut low, mut high) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for pole in surfaces.iter().flat_map(|it| it.cv_grid.iter().flatten()) {
        for axis in 0..3 {
            low[axis] = low[axis].min(pole[axis]);
            high[axis] = high[axis].max(pole[axis]);
        }
    }
    vec3::dist(low, high)
}

/// The first and the last index of the longest row of equal values that are not `None`.
fn longest_equal(values: &[Option<f64>]) -> Option<(usize, usize)> {
    let mut best: Option<(usize, usize)> = None;
    let mut first = 0;
    for (at, value) in values.iter().enumerate() {
        if at > 0 && values[at - 1] != *value {
            first = at;
        }
        let is_longer = best.is_none_or(|(from, to)| at - first > to - from);
        // One place alone has no length.
        if value.is_some() && at > first && is_longer {
            best = Some((first, at));
        }
    }
    best
}

#[cfg(test)]
#[path = "fillet_contact_tests.rs"]
mod tests;
