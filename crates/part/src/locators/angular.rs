// SPDX-License-Identifier: GPL-2.0-only
//! The locator with the angle between two surfaces along a shared edge, and its panel (#4405).

use super::{
    Locator, LocatorAnchor, LocatorKind, LocatorOptions,
    angle_comb::AUTO_SCALE,
    continuity::{EDGE_LABELS, MAX_LABELS, NO_EDGES, shown_if, spacing_field},
    deviation::{COMB, MAX},
    list_field::SPACING,
    measurement::{LocatorReading, LocatorValue, ValueUnit, wrong_items},
    number_field::{ANGLE_LIMIT, ANGLE_STEP, COMB_SCALE},
    panel::{button, reset_button, section, switch},
};
use crate::{
    eval::EvaluatedPart,
    features::wire_continuity::shared::{EdgeSearch, EdgeSide, EdgeStation, SharedEdge},
    kernel::{
        NamedSolid,
        body_queries::{
            curve_ends::{CurveEnd, curve_ends},
            hex_key,
        },
    },
    surfacing::tool_contract::ClassAContinuityTolerances,
    tolerances::CONFUSION_TOL,
    vec3::{dist, scale},
};
use oblikovati_command_core::{PanelControlSpec, PanelSection, PropertyPanelSpec};
use oblikovati_foundation::UnitsOfMeasure;

/// The edges that continue the selected one without a corner are also measured.
pub(super) const CHAIN_SELECT: &str = "Chain Select";
/// The largest corner between two edges of a chain.
const CHAIN_DEGREES: f64 = 1.0; // tol:chain-angle
pub(super) const UNPICK: &str = "unpick";
pub(super) const NEXT: &str = "next";

/// The controls of the panel after `picked` clicks.
pub(super) fn angular_sections(
    options: &LocatorOptions,
    units: &UnitsOfMeasure,
    picked: usize,
) -> Vec<PanelSection> {
    let check = vec![
        SPACING.control(options),
        spacing_field(options, ANGLE_STEP).control(options, units),
        shown(options, CHAIN_SELECT, CHAIN_SELECT),
    ];
    vec![
        section("check", "Check", check),
        section("display", "Display", display_controls(options, units)),
        section("picks", "Selection", pick_buttons(picked)),
    ]
}

/// Reset, Unpick for the last one of the `picked` items, and Next for a new locator.
pub(super) fn pick_buttons(picked: usize) -> Vec<PanelControlSpec> {
    let unpick = button(UNPICK, "Unpick", picked > 0);
    vec![reset_button(), unpick, button(NEXT, "Next", true)]
}

fn display_controls(options: &LocatorOptions, units: &UnitsOfMeasure) -> Vec<PanelControlSpec> {
    vec![
        shown(options, MAX_LABELS, "Show Max. Labels"),
        shown(options, EDGE_LABELS, EDGE_LABELS),
        shown(options, COMB, "Show Comb"),
        shown(options, AUTO_SCALE, AUTO_SCALE),
        COMB_SCALE.control(options, units),
    ]
}

fn shown(options: &LocatorOptions, item: &str, label: &str) -> PanelControlSpec {
    let is_on = LocatorKind::AngularDeviation.shows(options, item);
    switch(item, label, is_on)
}

/// The labels wait for an edge, and the scale waits until it is not automatic.
pub(super) fn disable_waiting_fields(
    panel: &mut PropertyPanelSpec,
    options: &LocatorOptions,
    picked: usize,
) {
    let is_automatic = LocatorKind::AngularDeviation.shows(options, AUTO_SCALE);
    panel.set_enabled(EDGE_LABELS, picked > 0);
    panel.set_enabled(COMB_SCALE.id, !is_automatic);
}

/// What the browser tells about the options.
pub(super) fn angular_rows(options: &LocatorOptions, units: &UnitsOfMeasure) -> Vec<String> {
    let mut rows = vec![
        spacing_field(options, ANGLE_STEP).row(options, units),
        ANGLE_LIMIT.row(options, units),
    ];
    if !LocatorKind::AngularDeviation.shows(options, AUTO_SCALE) {
        rows.push(COMB_SCALE.row(options, units));
    }
    rows
}

impl EvaluatedPart {
    pub(super) fn angular_reading(&self, locator: &Locator) -> Result<LocatorReading, String> {
        let [LocatorAnchor::Edge(key)] = locator.anchors.as_slice() else {
            return Err(wrong_items(locator.kind, &locator.anchors));
        };
        self.locator_edge(key)?;
        let edges = self.measured_edges(key, locator)?;
        let mut reading = reading(locator, &edges);
        if locator.kind.shows(&locator.options, COMB) {
            reading.lines = self.angle_comb(locator, &edges)?;
        }
        Ok(reading)
    }

    fn measured_edges(&self, key: &str, locator: &Locator) -> Result<Vec<SharedEdge>, String> {
        let options = &locator.options;
        let chain = match locator.kind.shows(options, CHAIN_SELECT) {
            true => self.chained_edges(key)?,
            false => vec![key.to_owned()],
        };
        let is_chosen = |[_, edge]: EdgeSide<'_>| chain.iter().any(|key| key == edge);
        let found = self.find_shared_edges(&EdgeSearch {
            wants: &|sides| sides.into_iter().any(is_chosen),
            spacing: options.check_spacing(&ANGLE_STEP),
        });
        if found.edges.is_empty() {
            let problem = found.problems.into_iter().next();
            return Err(problem.unwrap_or_else(|| NO_EDGES.into()));
        }
        Ok(found.edges)
    }

    /// The edge `key` and the edges of its body that continue it on its two sides.
    fn chained_edges(&self, key: &str) -> Result<Vec<String>, String> {
        let bodies = self.evaluation().ordered_bodies();
        for solid in bodies.filter(|body| body.is_surface()) {
            let keys = self.edge_keys(solid)?;
            if keys.iter().any(|it| it == key) {
                return Ok(self.chain_in(key, keys));
            }
        }
        Ok(vec![key.to_owned()])
    }

    fn edge_keys(&self, solid: &NamedSolid) -> Result<Vec<String>, String> {
        let keys = solid.edge_reference_keys(self.scope(), self.document_guid())?;
        Ok(keys.iter().map(|key| hex_key(key)).collect())
    }

    /// An edge without a direction at its end, such as the one at the top of a cone, continues
    /// nothing.
    fn chain_in(&self, key: &str, keys: Vec<String>) -> Vec<String> {
        let ends = |key: &String| {
            self.locator_edge(key)
                .and_then(|edge| curve_ends(&edge))
                .ok()
        };
        let edges = keys.into_iter().filter_map(|key| Some((ends(&key)?, key)));
        let (mut chain, mut rest): (Vec<_>, Vec<_>) = edges.partition(|(_, it)| it == key);
        let mut next = 0;
        while next < chain.len() {
            let last = chain[next].0;
            let (joined, left) = rest
                .into_iter()
                .partition(|(ends, _)| continues(&last, ends));
            chain.extend::<Vec<_>>(joined);
            rest = left;
            next += 1;
        }
        chain.into_iter().map(|(_, key)| key).collect()
    }
}

fn continues(a: &[CurveEnd; 2], b: &[CurveEnd; 2]) -> bool {
    let is_smooth = |a: &CurveEnd, b: &CurveEnd| {
        let corner = super::angle_between([a.outward, scale(b.outward, -1.0)]);
        dist(a.at, b.at) <= CONFUSION_TOL && corner.to_degrees() <= CHAIN_DEGREES
    };
    a.iter().any(|a| b.iter().any(|b| is_smooth(a, b)))
}

fn reading(locator: &Locator, edges: &[SharedEdge]) -> LocatorReading {
    let is_on = |item: &str| locator.kind.shows(&locator.options, item);
    let stations: Vec<_> = edges.iter().flat_map(|edge| &edge.stations).collect();
    let results = results(&stations, locator.options.limits());
    let failed = results.iter().filter(|(_, _, passes)| !passes).count();
    let largest = largest(&stations).filter(|_| is_on(MAX_LABELS));
    LocatorReading {
        values: largest.into_iter().collect(),
        notes: vec![format!(
            "Too large at {failed} of {} stations",
            results.len()
        )],
        stations: results
            .iter()
            .map(|(at, text, passes)| (*at, (!passes).then(|| text.clone())))
            .collect(),
        edges: shown_if(is_on(EDGE_LABELS), results),
        ..LocatorReading::default()
    }
}

/// The place, the angle, and whether it is small enough, of each station.
fn results(
    stations: &[&EdgeStation],
    limits: ClassAContinuityTolerances,
) -> Vec<([f64; 3], String, bool)> {
    let result = |it: &&EdgeStation| {
        let passes = limits.passes_g1(it.angle_deg);
        (it.at, format!("{:.2} deg", it.angle_deg), passes)
    };
    stations.iter().map(result).collect()
}

/// The first one of equal angles counts.
fn largest(stations: &[&EdgeStation]) -> Option<LocatorValue> {
    let by_angle = |a: &&&EdgeStation, b: &&&EdgeStation| a.angle_deg.total_cmp(&b.angle_deg);
    let worst = stations.iter().rev().max_by(by_angle)?;
    Some(LocatorValue {
        name: MAX,
        amount: Some(worst.angle_deg.to_radians()),
        unit: ValueUnit::Angle,
        at: worst.at,
        is_tie: false,
    })
}
