// SPDX-License-Identifier: GPL-2.0-only

//! A locator with its present values, as the reply to a request (#4405).

use super::option_report::reported_options;
use crate::{
    PartDocument,
    eval::EvaluatedPart,
    locators::{
        Locator, LocatorAnchor, LocatorKind,
        continuity_verdict::ContinuityVerdict,
        deviation::COMB,
        deviation_samples::DeviationSample,
        measurement::{LocatorReading, LocatorValue, ValueUnit},
        number_field::{LEAST_SHOWN, MOST_SHOWN},
    },
};
use oblikovati_api::wire;
use oblikovati_foundation::DomainError;
use std::collections::BTreeMap;

/// The ends of the range of a deviation are in the values, and then the needles come.
const LIMIT_SAMPLES: usize = 2;
const LEVELS: [&str; 3] = ["g0", "g1", "g2"];

impl EvaluatedPart {
    /// The value of a locator now, or why it has none.
    pub(super) fn requested_reading(
        &self,
        doc: &PartDocument,
        locator: &Locator,
    ) -> Result<LocatorReading, String> {
        let measured = self.with_visible_surfaces(doc, locator)?;
        self.locator_cache().read(self, &measured)
    }

    pub(super) fn locator_info(
        &self,
        doc: &PartDocument,
        locator: &Locator,
    ) -> Result<wire::LocatorInfo, DomainError> {
        let reading = self.requested_reading(doc, locator);
        Ok(wire::LocatorInfo {
            id: locator.id,
            name: locator.name.clone(),
            kind: locator.kind.word(),
            anchors: Some(self.anchor_texts(locator)),
            options: reported_options(locator, doc.parameters().units())?,
            visible: !locator.hidden,
            label_offsets: label_offsets(locator),
            healthy: reading.is_ok(),
            reason: reading.as_ref().err().cloned().unwrap_or_default(),
            reading: reading.ok().map(|it| Box::new(wire_reading(locator, &it))),
        })
    }

    /// A lost edge has no range, thus its marker stays a part of the length.
    fn anchor_texts(&self, locator: &Locator) -> Vec<String> {
        let text = |anchor: &LocatorAnchor| match locator.kind {
            LocatorKind::ArcLength => {
                let in_range = self.in_edge_range(anchor);
                in_range.unwrap_or_else(|_| anchor.clone()).to_string()
            }
            _ => anchor.to_string(),
        };
        locator.anchors.iter().map(text).collect()
    }
}

/// The name of a value in a request: "Partial Length" is "partialLength".
pub(super) fn label_word(name: &str) -> String {
    let words = name.split_whitespace().enumerate();
    let cased = words.map(|(index, word)| {
        let (first, rest) = word.split_at(word.len().min(1));
        match index {
            0 => format!("{}{rest}", first.to_lowercase()),
            _ => format!("{}{rest}", first.to_uppercase()),
        }
    });
    cased.collect()
}

fn label_offsets(locator: &Locator) -> Option<BTreeMap<String, [f64; 3]>> {
    let offsets = locator.label_offsets.iter();
    let offsets: BTreeMap<_, _> = offsets.map(|(name, by)| (label_word(name), *by)).collect();
    (!offsets.is_empty()).then_some(offsets)
}

fn wire_reading(locator: &Locator, reading: &LocatorReading) -> wire::LocatorReading {
    let values = reading.values.iter();
    let stations = match reading.curve_needles.as_slice() {
        [] => sample_stations(locator, reading),
        needles => needles.iter().map(curve_station).collect(),
    };
    wire::LocatorReading {
        values: Some(values.map(|it| wire_value(it, reading)).collect()),
        stations: Some(stations),
        checks: Some(reading.verdicts.iter().map(wire_check).collect()),
        notes: Some(reading.notes.clone()),
    }
}

fn wire_value(value: &LocatorValue, reading: &LocatorReading) -> wire::LocatorValue {
    let ends = ends_of(value, reading);
    let (unit, factor) = match value.unit {
        ValueUnit::Length => ("cm", 1.0),
        ValueUnit::Angle => ("rad", 1.0),
        ValueUnit::Percent => ("percent", 100.0),
        ValueUnit::Curvature => ("1/cm", 1.0),
        ValueUnit::GaussianCurvature => ("1/cm2", 1.0),
    };
    wire::LocatorValue {
        label: label_word(value.name),
        value: value.amount.map(|amount| Box::new(factor * amount)),
        unit: unit.into(),
        at: ends.map_or(value.at, |[at, _]| at),
        foot: ends.map(|[_, foot]| Box::new(foot)),
        tie: value.is_tie,
    }
}

/// The two places of a distance. A single length has them at the ends of its only line.
fn ends_of(value: &LocatorValue, reading: &LocatorReading) -> Option<[[f64; 3]; 2]> {
    let mut spans = reading.spans.iter();
    if let Some((_, ends)) = spans.find(|(name, _)| *name == value.name) {
        return Some(*ends);
    }
    let is_single = value.unit == ValueUnit::Length && reading.values.len() == 1;
    match reading.lines.as_slice() {
        [line] if is_single && reading.spans.is_empty() => line.as_slice().try_into().ok(),
        _ => None,
    }
}

fn curve_station(&(at, end, value): &([f64; 3], [f64; 3], f64)) -> wire::LocatorStation {
    wire::LocatorStation {
        at,
        end,
        value,
        passes: true,
    }
}

/// The places of a check, or the comb of a deviation inside its two thresholds.
fn sample_stations(locator: &Locator, reading: &LocatorReading) -> Vec<wire::LocatorStation> {
    let (kind, options) = (locator.kind, &locator.options);
    if kind.is_continuity() || kind == LocatorKind::GapCheck {
        let samples = reading.samples.iter();
        return samples.map(|it| check_station(locator, it)).collect();
    }
    if !kind.shows(options, COMB) {
        return Vec::new();
    }
    let shown = LEAST_SHOWN.of(options)..=MOST_SHOWN.of(options);
    let comb = reading.samples.iter().skip(LIMIT_SAMPLES);
    let comb = comb.map(|it| check_station(locator, it));
    comb.filter(|it| shown.contains(&it.value)).collect()
}

/// The value is the difference of the highest continuity that the locator checks.
fn check_station(locator: &Locator, sample: &DeviationSample) -> wire::LocatorStation {
    let level = sample.differences.iter().rposition(Option::is_some);
    let level = level.unwrap_or_default();
    let limits = locator.options.limits();
    let is_checked = locator.kind.is_continuity();
    let percent = if level == 2 { 100.0 } else { 1.0 };
    wire::LocatorStation {
        at: sample.ends[0],
        end: sample.ends[1],
        value: percent * sample.differences[level].unwrap_or_default(),
        passes: !is_checked || !(0..=level).any(|level| sample.fails(level, limits)),
    }
}

fn wire_check(found: &ContinuityVerdict) -> wire::LocatorCheck {
    wire::LocatorCheck {
        level: found.reached.map_or("none", |level| LEVELS[level]).into(),
        passes: found.miss.is_none(),
        miss: found.miss.clone().unwrap_or_default(),
        at: Some(Box::new(found.at)),
    }
}
