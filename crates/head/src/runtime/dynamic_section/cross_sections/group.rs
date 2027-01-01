// SPDX-License-Identifier: GPL-2.0-only
//! A group of visual cross sections: which planes cut the bodies, and how the view shows the
//! sections (#4405).

use oblikovati_foundation::{Dimension, Vec3};
use serde::{Deserialize, Serialize};

/// A place on a plane in cm, and its normal.
pub(super) type Plane = [[f64; 3]; 2];
/// Gives the value of a typed text in cm or in radians.
pub(super) type ReadValue<'a> = &'a dyn Fn(&str, Dimension) -> Result<f64, String>;

/// The largest number of planes of one family.
const MOST_PLANES: f64 = 1000.0;
/// A plane nearer than this to a side of the box only touches the bodies. Size in cm.
const TOUCH_CM: f64 = 1.0e-4; // tol:approx
/// Two directions nearer than this, as a part of a half turn, are the same plane.
const SAME_TURN: f64 = 1.0e-9; // tol:angular
pub(super) const AXES: [&str; 3] = ["X", "Y", "Z"];

/// The planes that are square to one axis.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct AxisSections {
    pub(super) enabled: bool,
    pub(super) step: String,
    /// The box around the bodies gives the range, and the planes are at multiples of the step.
    pub(super) automatic: bool,
    pub(super) start: String,
    pub(super) end: String,
}

/// The planes that go through one axis.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RadialSections {
    pub(super) enabled: bool,
    /// The index of the direction in `AXES`.
    pub(super) axis: usize,
    pub(super) origin: [String; 3],
    pub(super) step: String,
    pub(super) start: String,
    pub(super) end: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct SectionGroup {
    pub(super) name: String,
    pub(super) axes: [AxisSections; 3],
    pub(super) uses_picked: bool,
    pub(super) picked: Vec<Plane>,
    pub(super) radial: RadialSections,
    pub(super) shows_curvature: bool,
    pub(super) curvature_scale: String,
    pub(super) curvature_samples: String,
    /// The keys of the bodies that the group cuts. Without a key it cuts each visible body.
    pub(super) bodies: Vec<String>,
    /// The view shows the sections. Clear takes them away, and the group stays.
    pub(super) is_applied: bool,
}

impl AxisSections {
    fn usual(axis: usize) -> Self {
        Self {
            enabled: axis == 0,
            step: "100 mm".into(),
            automatic: true,
            start: "0 mm".into(),
            end: "100 mm".into(),
        }
    }

    fn places(&self, [low, high]: [f64; 2], read: ReadValue) -> Result<Vec<f64>, String> {
        let step = positive(&self.step, Dimension::Length, read)?;
        if self.automatic {
            let first = ((low + TOUCH_CM) / step).ceil();
            let count = ((high - TOUCH_CM) / step).floor() - first + 1.0;
            return series(first * step, step, count);
        }
        let [start, end] = range([&self.start, &self.end], Dimension::Length, read)?;
        series(start, step, ((end - start + TOUCH_CM) / step).floor() + 1.0)
    }
}

/// Both values are parts of a half turn, thus 0 and 1 are the same.
fn is_same_turn(one: f64, other: f64) -> bool {
    let apart = (one - other).abs();
    apart.min(1.0 - apart) < SAME_TURN
}

impl RadialSections {
    fn usual() -> Self {
        Self {
            enabled: false,
            axis: 2,
            origin: std::array::from_fn(|_| "0 mm".into()),
            step: "30 deg".into(),
            start: "0 deg".into(),
            end: "360 deg".into(),
        }
    }

    /// A half turn gives the same plane again, thus each plane is in the result one time.
    fn planes(&self, read: ReadValue) -> Result<Vec<Plane>, String> {
        let step = positive(&self.step, Dimension::Angle, read)?;
        let [start, end] = range([&self.start, &self.end], Dimension::Angle, read)?;
        let count = ((end - start) / step + SAME_TURN).floor() + 1.0;
        let mut turns: Vec<f64> = Vec::new();
        for angle in series(start, step, count)? {
            let turn = (angle / std::f64::consts::PI).rem_euclid(1.0);
            if !turns.iter().any(|other| is_same_turn(turn, *other)) {
                turns.push(turn);
            }
        }
        let [x, y, z] = self.origin.each_ref().map(|at| read(at, Dimension::Length));
        let origin = [x?, y?, z?];
        let planes = turns.iter().map(|turn| [origin, self.normal(*turn)]);
        Ok(planes.collect())
    }

    /// The normal of the plane that is `turn` half turns away from the first one.
    fn normal(&self, turn: f64) -> [f64; 3] {
        let (sine, cosine) = (turn * std::f64::consts::PI).sin_cos();
        let mut normal = [0.0; 3];
        normal[(self.axis + 1) % 3] = -sine;
        normal[(self.axis + 2) % 3] = cosine;
        normal
    }
}

impl SectionGroup {
    /// X sections each 100 mm, as the window of a new document shows them.
    pub(super) fn named(name: String, bodies: Vec<String>) -> Self {
        Self {
            name,
            axes: [0, 1, 2].map(AxisSections::usual),
            uses_picked: false,
            picked: Vec::new(),
            radial: RadialSections::usual(),
            shows_curvature: false,
            curvature_scale: "1".into(),
            curvature_samples: "20".into(),
            bodies,
            is_applied: true,
        }
    }

    /// All planes of the group for bodies in the box `limits`.
    pub(super) fn planes(
        &self,
        limits: [[f64; 3]; 2],
        read: ReadValue,
    ) -> Result<Vec<Plane>, String> {
        let mut planes = Vec::new();
        for (axis, sections) in self.axes.iter().enumerate().filter(|(_, it)| it.enabled) {
            let places = sections.places(limits.map(|corner| corner[axis]), read);
            let places = places.map_err(|cause| format!("{} Sections: {cause}", AXES[axis]))?;
            planes.extend(places.into_iter().map(|at| square_to(axis, at)));
        }
        if self.uses_picked {
            planes.extend(&self.picked);
        }
        if self.radial.enabled {
            let radial = self.radial.planes(read);
            planes.extend(radial.map_err(|cause| format!("Radial Planes: {cause}"))?);
        }
        Ok(planes)
    }

    /// The scale and the number of the curvature lines, when the view shows them.
    pub(super) fn comb(&self) -> Result<Option<(f64, usize)>, String> {
        let scale = self.curvature_scale.trim().parse::<f64>().ok();
        let scale = scale.filter(|it| it.is_finite() && *it > 0.0);
        let refused = || {
            let text = &self.curvature_scale;
            format!("Curvature Scale {text:?}: expected a number above 0")
        };
        let samples = self.curvature_samples.trim().parse::<usize>().ok();
        let samples = samples.filter(|it| (2..=1000).contains(it));
        let too_many = || {
            let text = &self.curvature_samples;
            format!("Curvature Samples {text:?}: expected 2 to 1000")
        };
        let comb = (scale.ok_or_else(refused)?, samples.ok_or_else(too_many)?);
        Ok(self.shows_curvature.then_some(comb))
    }

    /// Add a picked plane, or take it away when the group has it already.
    pub(super) fn pick(&mut self, plane: Plane) {
        let is_same = |other: &Plane| {
            let apart = |at: usize| Vec3::norm(Vec3::sub(other[at], plane[at]));
            apart(0).max(apart(1)) < TOUCH_CM
        };
        match self.picked.iter().position(is_same) {
            Some(index) => drop(self.picked.remove(index)),
            None => self.picked.push(plane),
        }
        self.uses_picked = true;
    }
}

fn square_to(axis: usize, at: f64) -> Plane {
    let unit = |size: f64| std::array::from_fn(|own| if own == axis { size } else { 0.0 });
    [unit(at), unit(1.0)]
}

fn positive(text: &str, dimension: Dimension, read: ReadValue) -> Result<f64, String> {
    let step = read(text, dimension)?;
    let refused = || format!("step {text:?}: expected a value above 0");
    (step > 0.0).then_some(step).ok_or_else(refused)
}

fn range(ends: [&String; 2], dimension: Dimension, read: ReadValue) -> Result<[f64; 2], String> {
    let [start, end] = [read(ends[0], dimension)?, read(ends[1], dimension)?];
    let refused = || format!("range {ends:?}: expected an end after the start");
    (end >= start).then_some([start, end]).ok_or_else(refused)
}

fn series(first: f64, step: f64, count: f64) -> Result<Vec<f64>, String> {
    if count > MOST_PLANES {
        return Err(format!("{count} planes: expected {MOST_PLANES} or less"));
    }
    let count = count.max(0.0) as usize;
    Ok((0..count)
        .map(|index| first + step * index as f64)
        .collect())
}

/// The groups in the text of the document; no groups without a text.
pub(super) fn read_groups(text: &str) -> Result<Vec<SectionGroup>, String> {
    serde_json::from_str(text).map_err(|cause| format!("cross sections of the document: {cause}"))
}

/// The text for the document; `None` without a group.
pub(super) fn text_of_groups(groups: &[SectionGroup]) -> Result<Option<String>, String> {
    if groups.is_empty() {
        return Ok(None);
    }
    let text = serde_json::to_string(groups);
    text.map(Some)
        .map_err(|cause| format!("cross sections: {cause}"))
}

/// Each name is there one time and is not empty.
pub(super) fn check_names(groups: &[SectionGroup]) -> Result<(), String> {
    for (index, group) in groups.iter().enumerate() {
        let name = group.name.trim();
        let is_used = groups[..index].iter().any(|it| it.name.trim() == name);
        if name.is_empty() || is_used {
            return Err(format!(
                "Name {name:?}: expected a new name that is not empty"
            ));
        }
    }
    Ok(())
}

/// "Section Group 1", or the first number that no group has.
pub(super) fn free_name(groups: &[SectionGroup]) -> String {
    let named = |number: usize| format!("Section Group {number}");
    let is_free = |name: &String| groups.iter().all(|group| group.name != *name);
    let mut names = (1..=groups.len() + 1).map(named);
    names.find(is_free).unwrap_or_default()
}

#[cfg(test)]
#[path = "group_tests.rs"]
mod tests;
