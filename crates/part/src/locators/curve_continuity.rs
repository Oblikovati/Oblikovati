// SPDX-License-Identifier: GPL-2.0-only
//! The locator with the continuity of two curves at their joint, and its panel (#4405).

use super::{
    Locator,
    LocatorAnchor::OnEdge,
    LocatorKind, LocatorOptions,
    continuity::{MM_PER_CM, PERSISTENCE, limit_rows},
    continuity_verdict::joint_verdict,
    deviation_samples::joint_sample,
    list_field::DISPLAY,
    measurement::{LocatorReading, LocatorValue, ValueUnit, angle_between, wrong_items},
    number_field::{CURVATURE_SCALE, TANGENCY_SCALE},
    panel::{reset_button, section, switch},
};
use crate::{
    eval::EvaluatedPart,
    kernel::body_queries::curve_ends::{CurveEnd, curve_ends},
    surfacing::tool_contract::ClassAContinuityTolerances,
    tolerances::SINGULARITY_TOL,
    vec3::{add, dist, norm, scale, sub},
};
use oblikovati_command_core::PanelSection;
use oblikovati_foundation::UnitsOfMeasure;

/// Only the marks for a pass and a fail, without the bars.
pub(super) const SIMPLE: &str = "Simple Display";
/// Two ends are a joint up to this distance: ten times the usual tolerance of G0, thus the user also
/// sees a gap that is too large.
const JOINT_REACH_CM: f64 = 0.01; // tol:sew

pub(super) fn curve_continuity_sections(
    options: &LocatorOptions,
    units: &UnitsOfMeasure,
) -> Vec<PanelSection> {
    let is_on = |item: &str| LocatorKind::CurveContinuity.shows(options, item);
    let shown = |item: &str| switch(item, item, is_on(item));
    let controls = vec![
        TANGENCY_SCALE.control(options, units),
        CURVATURE_SCALE.control(options, units),
        shown(PERSISTENCE),
        shown(SIMPLE),
        DISPLAY.control(options),
        reset_button(),
    ];
    vec![section("options", "Options", controls)]
}

/// What the browser tells about the options of a check.
pub(super) fn curve_continuity_rows(
    options: &LocatorOptions,
    units: &UnitsOfMeasure,
) -> Vec<String> {
    let mut rows = vec![
        DISPLAY.row(options),
        TANGENCY_SCALE.row(options, units),
        CURVATURE_SCALE.row(options, units),
    ];
    rows.extend(limit_rows(options, units));
    rows
}

/// The two ends that meet.
pub(super) struct Joint(pub(super) [CurveEnd; 2]);

impl Joint {
    /// The two ends, one of each curve, that are nearest to each other.
    pub(super) fn nearest([from, to]: [[CurveEnd; 2]; 2]) -> Self {
        let others = [[from[0], to[1]], [from[1], to[0]], [from[1], to[1]]];
        let others = others.into_iter().map(Self);
        others.fold(Self([from[0], to[0]]), |best, it| {
            if it.gap() < best.gap() { it } else { best }
        })
    }

    /// Whether the difference of the continuity `level` alone is small enough.
    pub(super) fn passes(&self, level: usize, limits: ClassAContinuityTolerances) -> bool {
        self.misses(limits)[level].is_none()
    }

    /// Each difference that is too large, with its unit.
    pub(super) fn misses(&self, limits: ClassAContinuityTolerances) -> [Option<String>; 3] {
        let [gap, angle, ratio] = [0, 1, 2].map(|level| self.difference(level));
        let (gap, angle) = (gap * MM_PER_CM, angle.to_degrees());
        [
            (!limits.passes_g0(gap)).then(|| format!("{gap:.3} mm")),
            (!limits.passes_g1(angle)).then(|| format!("{angle:.2} deg")),
            (!limits.passes_g2(ratio)).then(|| format!("{:.1} %", 100.0 * ratio)),
        ]
    }

    fn gap(&self) -> f64 {
        dist(self.0[0].at, self.0[1].at)
    }

    /// The second curve goes away from the joint where the first one arrives. A smooth joint has 0.
    fn angle(&self) -> f64 {
        let [a, b] = self.0;
        angle_between([a.outward, scale(b.outward, -1.0)])
    }

    /// The bar from the direction of the first curve to the one of the second curve.
    fn direction_change(&self) -> [f64; 3] {
        let [a, b] = self.0;
        scale(add(a.outward, b.outward), -1.0)
    }

    fn curvature_change(&self) -> [f64; 3] {
        let [a, b] = self.0;
        sub(b.curvature, a.curvature)
    }

    /// The change of the curvature as a part of the larger one. The vectors also tell a different
    /// direction of two equal curvatures.
    fn curvature_ratio(&self) -> f64 {
        let change = norm(self.curvature_change());
        let [a, b] = self.0.map(|end| norm(end.curvature));
        match a.max(b) {
            larger if larger <= SINGULARITY_TOL => 0.0,
            larger => change / larger,
        }
    }

    /// The difference that belongs to the continuity `level`.
    pub(super) fn difference(&self, level: usize) -> f64 {
        [Self::gap, Self::angle, Self::curvature_ratio][level](self)
    }

    fn value(&self, level: usize) -> LocatorValue {
        let (name, unit) = DIFFERENCES[level];
        LocatorValue {
            name,
            amount: Some(self.difference(level)),
            unit,
            at: self.0[0].at,
            is_tie: false,
        }
    }
}

/// The name of each difference.
const DIFFERENCES: [(&str, ValueUnit); 3] = [
    ("Gap", ValueUnit::Length),
    ("Tangent", ValueUnit::Angle),
    ("Curvature", ValueUnit::Percent),
];

impl EvaluatedPart {
    pub(super) fn curve_continuity_reading(
        &self,
        locator: &Locator,
    ) -> Result<LocatorReading, String> {
        let [OnEdge(a, near_a), OnEdge(b, near_b)] = locator.anchors.as_slice() else {
            return Err(wrong_items(locator.kind, &locator.anchors));
        };
        let ends = [
            curve_ends(&self.locator_edge(a)?)?,
            curve_ends(&self.locator_edge(b)?)?,
        ];
        let joint = joint_of(ends, [*near_a, *near_b], a == b)?;
        Ok(reading(&locator.options, &joint))
    }
}

/// The joint that is nearest to the two places that the user selected. A closed curve has its joint
/// at its own seam.
fn joint_of(ends: [[CurveEnd; 2]; 2], near: [f64; 2], is_one: bool) -> Result<Joint, String> {
    let pairs = [(0, 0), (0, 1), (1, 0), (1, 1)].into_iter();
    let pairs = pairs.filter(|(a, b)| !is_one || a < b);
    let joints = pairs.map(|(a, b)| {
        let away = (near[0] - a as f64).abs() + (near[1] - b as f64).abs();
        (away, Joint([ends[0][a], ends[1][b]]))
    });
    let met = joints.filter(|(_, joint)| joint.gap() <= JOINT_REACH_CM);
    let nearest = met.min_by(|(a, _), (b, _)| a.total_cmp(b));
    nearest
        .map(|(_, joint)| joint)
        .ok_or_else(|| "Curves do not meet".into())
}

fn reading(options: &LocatorOptions, joint: &Joint) -> LocatorReading {
    let level = DISPLAY.of(options);
    let misses = joint.misses(options.limits());
    let at = joint.0[0].at;
    let verdict = |level: usize| format!("G{level}: {}", verdict(misses[level].as_deref()));
    LocatorReading {
        values: vec![joint.value(level)],
        lines: bars(options, joint),
        marks: joint.0.map(|end| end.at).to_vec(),
        notes: (0..=level).map(verdict).collect(),
        stations: vec![(at, misses[..=level].iter().flatten().next().cloned())],
        samples: vec![joint_sample(joint, level)],
        verdicts: vec![joint_verdict(joint, level, options.limits())],
        ..LocatorReading::default()
    }
}

pub(super) fn verdict(miss: Option<&str>) -> String {
    miss.map_or_else(|| "pass".into(), |miss| format!("fail with {miss}"))
}

/// The bar of the difference that the user wants to see.
fn bars(options: &LocatorOptions, joint: &Joint) -> Vec<Vec<[f64; 3]>> {
    if LocatorKind::CurveContinuity.shows(options, SIMPLE) {
        return Vec::new();
    }
    let from = joint.0[0].at;
    let along = |change, factor| add(from, scale(change, factor));
    let to = match DISPLAY.of(options) {
        0 => joint.0[1].at,
        1 => along(joint.direction_change(), TANGENCY_SCALE.of(options)),
        _ => along(joint.curvature_change(), CURVATURE_SCALE.of(options)),
    };
    vec![vec![from, to]]
}
