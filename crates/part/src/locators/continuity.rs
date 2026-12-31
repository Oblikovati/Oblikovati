// SPDX-License-Identifier: GPL-2.0-only
//! The locator with the continuity of two surfaces along their shared edges, and its panel (#4405).

use super::{
    Locator, LocatorAnchor, LocatorKind, LocatorOptions,
    measurement::{LocatorReading, LocatorValue, wrong_items},
    number_field::{ANGLE_LIMIT, GAP_LIMIT, NumberField, PER_SPAN, RATIO_LIMIT, STEP},
    panel::{reset_button, section, switch},
};
use crate::{
    eval::EvaluatedPart,
    features::wire_continuity::shared::{EdgeSearch, EdgeSide, EdgeStation, SharedEdge},
    kernel::body_queries::edge_stations::Spacing,
    surfacing::tool_contract::ClassAContinuityTolerances,
};
use oblikovati_command_core::{PanelControlSpec, PanelSection};
use oblikovati_foundation::{Dimension, UnitsOfMeasure};

pub(super) const CONTINUITY: &str = "Inspect.SurfaceContinuity";
pub(super) const FIND: &str = "find";
pub(super) const SPACING: &str = "spacing";
pub(super) const PERSISTENCE: &str = "Locator Persistence";
pub(super) const MAX_LABELS: &str = "Show Max Labels";
pub(super) const EDGE_LABELS: &str = "Show Edge Labels";
const LEVELS: [&str; 3] = [
    "G0 Positional Continuity",
    "G1 Tangent Continuity",
    "G2 Curvature Continuity",
];
const SPACINGS: [&str; 2] = ["Arc Length", "# Per Span"];
/// The user must select two surfaces with a common border.
const NO_EDGES: &str = "No shared edges within tolerance";
const MM_PER_CM: f64 = 10.0;

fn choice(id: &str, label: &str, options: &[&str], selected: usize) -> PanelControlSpec {
    PanelControlSpec::EnumChoice {
        id: id.into(),
        label: label.into(),
        options: options.iter().map(|it| (*it).to_owned()).collect(),
        selected: options[selected].into(),
        radio: false,
    }
}

impl LocatorOptions {
    /// 0 is G0 and 2 is G2, which class-A work needs.
    fn level(&self) -> usize {
        self.chosen_index(FIND, &LEVELS, 2)
    }

    fn is_by_length(&self) -> bool {
        self.chosen_index(SPACING, &SPACINGS, 1) == 0
    }

    fn chosen_index(&self, id: &str, options: &[&str], usual: usize) -> usize {
        let chosen = self.choices.get(id);
        let index = chosen.and_then(|chosen| options.iter().position(|it| it == chosen));
        index.unwrap_or(usual)
    }

    fn check_spacing(&self) -> Spacing {
        match self.is_by_length() {
            true => Spacing::Length(STEP.of(self)),
            false => Spacing::PerSpan(PER_SPAN.of(self) as usize),
        }
    }

    fn limits(&self) -> ClassAContinuityTolerances {
        ClassAContinuityTolerances {
            position_mm: GAP_LIMIT.of(self) * MM_PER_CM,
            tangent_deg: ANGLE_LIMIT.of(self).to_degrees(),
            curvature_ratio: RATIO_LIMIT.of(self),
            ..ClassAContinuityTolerances::default()
        }
    }
}

/// Whether the panel has an option `value` for the list `id`.
pub(super) fn is_choice(id: &str, value: &str) -> bool {
    match id {
        FIND => LEVELS.contains(&value),
        SPACING => SPACINGS.contains(&value),
        _ => false,
    }
}

pub(super) fn continuity_sections(
    options: &LocatorOptions,
    units: &UnitsOfMeasure,
) -> Vec<PanelSection> {
    let by_count = usize::from(!options.is_by_length());
    let check = vec![
        choice(FIND, "Find", &LEVELS, options.level()),
        choice(SPACING, "Check Spacing By", &SPACINGS, by_count),
        spacing_field(options).control(options, units),
    ];
    let shows = |item: &str| LocatorKind::SurfaceContinuity.shows(options, item);
    let shown = |item: &str| switch(item, item, shows(item));
    let mut display = [PERSISTENCE, MAX_LABELS, EDGE_LABELS].map(shown).to_vec();
    display.push(reset_button());
    vec![
        section("check", "Check", check),
        section("display", "Display", display),
    ]
}

fn spacing_field(options: &LocatorOptions) -> NumberField {
    match options.is_by_length() {
        true => STEP,
        false => PER_SPAN,
    }
}

/// What the browser tells about the options of a check.
pub(super) fn continuity_rows(options: &LocatorOptions, units: &UnitsOfMeasure) -> Vec<String> {
    let limits = [GAP_LIMIT, ANGLE_LIMIT, RATIO_LIMIT].map(|field| field.row(options, units));
    let mut rows = vec![
        format!("Find: {}", LEVELS[options.level()]),
        spacing_field(options).row(options, units),
    ];
    rows.extend(limits);
    rows
}

/// A file keeps the tolerances with which the user made the locator.
pub(super) fn keep_limits(options: &mut LocatorOptions) {
    for field in [GAP_LIMIT, ANGLE_LIMIT, RATIO_LIMIT] {
        let limit = field.of(options);
        options.numbers.insert(field.id.to_owned(), limit);
    }
}

impl EvaluatedPart {
    pub(super) fn continuity_reading(&self, locator: &Locator) -> Result<LocatorReading, String> {
        let [a, b] = &self.sides_of(locator)?;
        let wants = |[p, q]: [EdgeSide<'_>; 2]| {
            (is_side(a, p) && is_side(b, q)) || (is_side(a, q) && is_side(b, p))
        };
        let found = self.find_shared_edges(&EdgeSearch {
            wants: &wants,
            spacing: locator.options.check_spacing(),
        });
        match (found.edges.is_empty(), found.problems.first()) {
            (true, Some(problem)) => Err(problem.clone()),
            (true, None) => Err(NO_EDGES.into()),
            _ => Ok(reading(&locator.options, &found.edges)),
        }
    }

    /// A side that is not in the model now has a different reason than two sides without an edge.
    fn sides_of(&self, locator: &Locator) -> Result<[LocatorAnchor; 2], String> {
        let [a, b] = locator.anchors.as_slice() else {
            return Err(wrong_items(locator.kind, &locator.anchors));
        };
        for anchor in [a, b] {
            self.resolve(anchor)?;
        }
        Ok([a, b].map(|anchor| self.current_anchor(anchor)))
    }
}

fn is_side(anchor: &LocatorAnchor, [face, edge]: EdgeSide<'_>) -> bool {
    match anchor {
        LocatorAnchor::Face(key) => key == face,
        LocatorAnchor::Edge(key) => key == edge,
        _ => false,
    }
}

fn shown_if<Item>(is_on: bool, items: Vec<Item>) -> Vec<Item> {
    if is_on { items } else { Vec::new() }
}

fn reading(options: &LocatorOptions, edges: &[SharedEdge]) -> LocatorReading {
    let (level, limits) = (options.level(), options.limits());
    let is_on = |item| LocatorKind::SurfaceContinuity.shows(options, item);
    let summaries = edges.iter().map(|edge| summary(edge, level, limits));
    let summaries: Vec<_> = summaries.collect();
    let mut notes = verdicts(edges, level, limits);
    let numbered = summaries.iter().enumerate();
    notes.extend(numbered.map(|(index, (_, text, _))| format!("Edge {}: {text}", index + 1)));
    let stations = edges.iter().flat_map(|edge| &edge.stations);
    let stations = stations.map(|it| (it.at, it.miss_with(level, limits)));
    let values = shown_if(is_on(MAX_LABELS), largest(edges, level));
    let edges = shown_if(is_on(EDGE_LABELS), summaries);
    LocatorReading {
        values,
        notes,
        stations: stations.collect(),
        edges,
        ..LocatorReading::default()
    }
}

/// The place of an edge, "G1 met" or the first difference that is too large, and whether it passes.
fn summary(
    edge: &SharedEdge,
    level: usize,
    limits: ClassAContinuityTolerances,
) -> ([f64; 3], String, bool) {
    let worst = edge.worst();
    match worst.miss_with(level, limits) {
        Some(miss) => (worst.at, format!("misses G{level}: {miss}"), false),
        None => (worst.at, format!("G{level} met"), true),
    }
}

/// How to read one difference of a station, with the name of its largest value.
type Difference = (&'static str, Dimension, fn(&EdgeStation) -> f64);

const DIFFERENCES: [Difference; 3] = [
    ("Largest Gap", Dimension::Length, |it| it.gap_mm / MM_PER_CM),
    ("Largest Angle", Dimension::Angle, |it| {
        it.angle_deg.to_radians()
    }),
    ("Largest Curvature Difference", Dimension::Unitless, |it| {
        it.curvature_ratio
    }),
];

/// The station with the largest value of each checked difference. The first one of equal values counts.
fn largest(edges: &[SharedEdge], level: usize) -> Vec<LocatorValue> {
    let stations: Vec<_> = edges.iter().flat_map(|edge| &edge.stations).collect();
    let value = |&(name, dimension, read): &Difference| {
        let by_value = |a: &&&EdgeStation, b: &&&EdgeStation| read(a).total_cmp(&read(b));
        let worst = stations.iter().rev().max_by(by_value)?;
        Some(LocatorValue {
            name,
            amount: Some(read(worst)),
            dimension,
            at: worst.at,
            is_tie: false,
        })
    };
    DIFFERENCES[..=level].iter().filter_map(value).collect()
}

/// One row for each checked level.
fn verdicts(edges: &[SharedEdge], level: usize, limits: ClassAContinuityTolerances) -> Vec<String> {
    let stations: Vec<_> = edges.iter().flat_map(|edge| &edge.stations).collect();
    let row = |level: usize| {
        let failed = stations
            .iter()
            .filter(|it| it.miss_with(level, limits).is_some())
            .count();
        match failed {
            0 => format!("G{level}: pass"),
            _ => format!("G{level}: fail at {failed} of {} stations", stations.len()),
        }
    };
    (0..=level).map(row).collect()
}
