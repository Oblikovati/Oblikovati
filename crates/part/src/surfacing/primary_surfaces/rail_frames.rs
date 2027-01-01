// SPDX-License-Identifier: GPL-2.0-only
//! The frame that carries a generation curve along one rail or between two rails (#4251, #4405).

use super::{
    PrimarySurfaceError,
    rail_contacts::{Contact, RailPair},
    rail_shape::{RailTransformControl, SingleRail, SweepMode},
};
use crate::{
    surfacing::{curves::NurbsCurve3D, fit_axis::FitAxis, section_along_rail::weighted_place},
    tolerances::{DIRECTION_TOL, SOLVER_RELATIVE_TOL},
    vec3,
};

/// Steps of the frame along the rails. A frame turns from its step before it, thus the number is
/// constant and two evaluations of one place are equal.
const STEPS: usize = 256;

type Vector = [f64; 3];

/// A place on the first rail with three axes, and the size of a unit along each axis.
#[derive(Clone, Copy, Debug)]
pub(super) struct RailFrame {
    origin: Vector,
    axes: [Vector; 3],
    sizes: Vector,
}

impl RailFrame {
    pub(super) fn local(&self, point: Vector) -> Vector {
        let away = vec3::sub(point, self.origin);
        [0, 1, 2].map(|axis| vec3::dot(away, self.axes[axis]) / self.sizes[axis])
    }

    pub(super) fn world(&self, local: Vector) -> Vector {
        (0..3).fold(self.origin, |sum, axis| {
            let step = vec3::scale(self.axes[axis], local[axis] * self.sizes[axis]);
            vec3::add(sum, step)
        })
    }
}

/// The frames from the first contact to the last one.
pub(super) struct RailMotion {
    first: NurbsCurve3D,
    second: Option<(NurbsCurve3D, Pairing)>,
    control: RailTransformControl,
    single: SingleRail,
    contacts: Vec<f64>,
    range: [f64; 2],
    frames: Vec<RailFrame>,
}

impl RailMotion {
    pub(super) fn new(
        rails: &RailPair,
        contacts: &[Contact],
        control: RailTransformControl,
    ) -> Result<Self, PrimarySurfaceError> {
        let range = range_of(contacts);
        let second = paired(rails, contacts, range).map_err(PrimarySurfaceError::InvalidInput)?;
        let mut motion = Self {
            first: rails.first.clone(),
            second,
            control,
            single: rails.single,
            contacts: contacts.iter().map(|it| it.0).collect(),
            range,
            frames: Vec::with_capacity(STEPS),
        };
        let walked = motion.walk().map(|()| motion);
        walked.map_err(PrimarySurfaceError::DegenerateGeometry)
    }

    fn walk(&mut self) -> Result<(), String> {
        let [start, end] = self.range;
        let mut last = self.first_frame()?;
        self.frames.push(last);
        for step in 1..STEPS {
            last = self.next(&last, start + (end - start) * step as f64 / STEPS as f64)?;
            self.frames.push(last);
        }
        Ok(())
    }

    /// Whether the frames turn with the tangent of the rail.
    pub(super) fn follows_tangent(&self) -> bool {
        self.second.is_none() && self.single.mode != SweepMode::Parallel
    }

    /// The distance that a curve with a constant size must reach, and whether it ends there.
    pub(super) fn reach(&self, t: f64) -> Result<Option<(f64, bool)>, String> {
        if !self.control.turns() {
            return Ok(None);
        }
        let is_trimmed = self.control == RailTransformControl::RotateAndTrim;
        Ok(Some((self.across(t)?.1, is_trimmed)))
    }

    /// The contacts on the first rail.
    pub(super) fn contacts(&self) -> &[f64] {
        &self.contacts
    }

    pub(super) fn range(&self) -> [f64; 2] {
        self.range
    }

    /// The part of the range at `t`, from 0 to 1.
    pub(super) fn share(&self, t: f64) -> f64 {
        ((t - self.range[0]) / (self.range[1] - self.range[0])).clamp(0.0, 1.0)
    }

    pub(super) fn shares(&self) -> Vec<f64> {
        self.contacts.iter().map(|at| self.share(*at)).collect()
    }

    pub(super) fn frame(&self, t: f64) -> Result<RailFrame, String> {
        let step = (self.share(t) * STEPS as f64) as usize;
        let frame = self.next(&self.frames[step.min(STEPS - 1)], t)?;
        Ok(match self.second {
            Some(_) => frame,
            None => self.turned_and_scaled(frame, self.share(t)),
        })
    }

    /// The turn and the size that grow along one rail. The first contact has none of them, thus
    /// the generation curve stays on the surface.
    fn turned_and_scaled(&self, frame: RailFrame, share: f64) -> RailFrame {
        let start = self.share(self.contacts[0]);
        let (sine, cosine) = (self.single.rotation_rad * (share - start)).sin_cos();
        let size = |at: f64| 1.0 + (self.single.scale - 1.0) * at;
        let [main, side, up] = frame.axes;
        let mixed = |a, b| vec3::add(vec3::scale(side, a), vec3::scale(up, b));
        RailFrame {
            axes: [main, mixed(cosine, sine), mixed(-sine, cosine)],
            sizes: frame.sizes.map(|it| it * size(share) / size(start)),
            ..frame
        }
    }

    /// The tangent of one rail is the first axis. The line between two rails is the first axis.
    fn first_frame(&self) -> Result<RailFrame, String> {
        let start = self.range[0];
        let tangent = self.first.d1(start);
        let Some((second, pairing)) = &self.second else {
            let along = unit(tangent).ok_or_else(|| no_direction("tangent of the rail", start))?;
            if self.single.mode == SweepMode::View {
                return self.upright(start);
            }
            return Ok(self.framed(start, along, 1.0, super::orthogonal_unit(along)));
        };
        let (across, length) = self.across(start)?;
        let both = vec3::add(tangent, second.d1(pairing.at(start)));
        let up = unit(vec3::cross(across, both)).unwrap_or_else(|| super::orthogonal_unit(across));
        Ok(self.framed(start, across, length, up))
    }

    fn next(&self, last: &RailFrame, t: f64) -> Result<RailFrame, String> {
        let [from, _, up] = last.axes;
        if self.second.is_some() {
            let (across, length) = self.across(t)?;
            return Ok(self.framed(t, across, length, square_to(up, across)));
        }
        match self.single.mode {
            SweepMode::Natural => {}
            SweepMode::View => return self.upright(t),
            SweepMode::Parallel => return Ok(self.framed(t, from, 1.0, up)),
        }
        let along = unit(self.first.d1(t)).unwrap_or(from);
        let turned = turned_with(up, from, along);
        Ok(self.framed(t, along, 1.0, square_to(turned, along)))
    }

    /// The frame whose third axis is the view direction.
    fn upright(&self, t: f64) -> Result<RailFrame, String> {
        let up = unit(self.single.view).ok_or_else(|| no_direction("view direction", t))?;
        let tangent = self.first.d1(t);
        let flat = vec3::sub(tangent, vec3::scale(up, vec3::dot(tangent, up)));
        let is_seen = vec3::norm(flat) > DIRECTION_TOL * vec3::norm(tangent);
        match unit(flat).filter(|_| is_seen) {
            Some(along) => Ok(self.framed(t, along, 1.0, up)),
            None => Err(format!(
                "the rail at {t:.4} is parallel to the view direction {up:?}: expected a \
                 direction across it"
            )),
        }
    }

    fn framed(&self, t: f64, main: Vector, length: f64, up: Vector) -> RailFrame {
        let (length, height) = match self.control {
            RailTransformControl::Proportional => (length, length),
            RailTransformControl::NonProportional => (length, 1.0),
            RailTransformControl::RotateNoTrim | RailTransformControl::RotateAndTrim => (1.0, 1.0),
        };
        RailFrame {
            origin: self.first.eval(t),
            axes: [main, vec3::cross(up, main), up],
            sizes: [length, height, height],
        }
    }

    /// The direction from the first rail to the second one, and the distance.
    fn across(&self, t: f64) -> Result<(Vector, f64), String> {
        let second = self.second.as_ref();
        let far = second.map_or([0.0; 3], |(rail, pairing)| rail.eval(pairing.at(t)));
        let line = vec3::sub(far, self.first.eval(t));
        let direction = unit(line).ok_or_else(|| no_direction("line between the rails", t))?;
        Ok((direction, vec3::norm(line)))
    }
}

/// One generation curve moves along the complete rail.
fn range_of(contacts: &[Contact]) -> [f64; 2] {
    match contacts {
        [_] => [0.0, 1.0],
        many => [many[0].0, many[many.len() - 1].0],
    }
}

fn paired(
    rails: &RailPair,
    contacts: &[Contact],
    range: [f64; 2],
) -> Result<Option<(NurbsCurve3D, Pairing)>, String> {
    let second = rails.second.clone();
    let second = second.map(|rail| Ok((rail, Pairing::new(contacts, range)?)));
    second.transpose()
}

/// The place on the second rail that belongs to a place on the first one.
struct Pairing {
    axis: FitAxis,
    poles: Vec<[f64; 4]>,
    range: [f64; 2],
}

impl Pairing {
    fn new(contacts: &[Contact], [start, end]: [f64; 2]) -> Result<Self, String> {
        let share = |at: f64| (at - start) / (end - start);
        let mut pairs: Vec<[f64; 2]> = contacts
            .iter()
            .map(|(first, second)| [share(*first), second.unwrap_or(*first)])
            .collect();
        if pairs[0][0] > DIRECTION_TOL {
            pairs.insert(0, [0.0, 0.0]);
        }
        if pairs[pairs.len() - 1][0] < 1.0 - DIRECTION_TOL {
            pairs.push([1.0, 1.0]);
        }
        let axis = FitAxis::through(pairs.iter().map(|pair| pair[0]).collect());
        let places = pairs.iter().map(|pair| [pair[1], 0.0, 0.0, 1.0]).collect();
        let poles = axis.solve_rows(vec![places])?.remove(0);
        let range = [start, end];
        Self { axis, poles, range }.rising()
    }

    /// A curve through the contacts that turns back would fold the surface.
    fn rising(self) -> Result<Self, String> {
        let [start, end] = self.range;
        let at = |step: usize| self.at(start + (end - start) * step as f64 / STEPS as f64);
        match (0..STEPS).all(|step| at(step + 1) > at(step)) {
            true => Ok(self),
            false => Err(
                "the contacts of the generation curves have very different distances on \
                 the two rails: expected places that rise together"
                    .into(),
            ),
        }
    }

    fn at(&self, t: f64) -> f64 {
        let share = (t - self.range[0]) / (self.range[1] - self.range[0]);
        weighted_place(&self.axis, &self.poles, share.clamp(0.0, 1.0))[0]
    }
}

fn unit(vector: Vector) -> Option<Vector> {
    let length = vec3::norm(vector);
    (length > DIRECTION_TOL).then(|| vec3::scale(vector, 1.0 / length))
}

fn no_direction(what: &str, t: f64) -> String {
    format!("{what} at {t:.4}: expected a length larger than zero")
}

/// The part of `vector` that is square to `main`.
fn square_to(vector: Vector, main: Vector) -> Vector {
    let along = vec3::scale(main, vec3::dot(vector, main));
    unit(vec3::sub(vector, along)).unwrap_or_else(|| super::orthogonal_unit(main))
}

/// `vector` after the smallest turn that moves `from` to `to`.
pub(super) fn turned_with(vector: Vector, from: Vector, to: Vector) -> Vector {
    let axis = vec3::cross(from, to);
    let sine = vec3::norm(axis);
    if sine <= SOLVER_RELATIVE_TOL {
        return vector;
    }
    let axis = vec3::scale(axis, 1.0 / sine);
    let cosine = vec3::dot(from, to);
    let along = vec3::scale(axis, vec3::dot(axis, vector) * (1.0 - cosine));
    let across = vec3::scale(vec3::cross(axis, vector), sine);
    vec3::add(vec3::add(vec3::scale(vector, cosine), across), along)
}
