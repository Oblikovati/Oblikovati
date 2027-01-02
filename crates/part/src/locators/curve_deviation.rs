// SPDX-License-Identifier: GPL-2.0-only
//! The locator with the deviation from a curve, or from a chain of curves, to another one, and its
//! panel (#4405).

use super::{
    Locator, LocatorAnchor, LocatorKind, LocatorOptions,
    angular::CHAIN_SELECT,
    comb_density::with_density,
    continuity_verdict::joint_verdict,
    curve_chain::CurveChain,
    curve_continuity::{Joint, verdict},
    deviation::{COMB, comb_lines, limits_reading},
    gap::MODIFY_RANGE,
    list_field::CONNECTED,
    measurement::{LocatorReading, wrong_items},
    panel::{END, START, range_fields, reset_button, section, switch},
};
use crate::{
    eval::EvaluatedPart,
    kernel::body_queries::{
        deviation_range::{chain_deviation_comb, chain_deviation_range},
        deviation_target::DeviationTarget,
    },
};
use oblikovati_command_core::{PanelControlSpec, PanelSection, PropertyPanelSpec};

/// Check the continuity where the two sides are nearest to each other.
pub(super) const CONNECT: &str = "Connect";

fn is_on(options: &LocatorOptions, item: &str) -> bool {
    LocatorKind::CurveDeviation.shows(options, item)
}

/// The sections of the panel; `shown` has the mode and the switches of the values.
pub(super) fn curve_deviation_sections(
    options: &LocatorOptions,
    shown: Vec<PanelControlSpec>,
) -> Vec<PanelSection> {
    let own = |item: &str| switch(item, item, is_on(options, item));
    let mut range = vec![own(MODIFY_RANGE)];
    range.extend(range_fields(options));
    let chain = vec![
        own(CHAIN_SELECT),
        own(CONNECT),
        CONNECTED.radio(options),
        reset_button(),
    ];
    vec![
        section("options", "Options", shown),
        section("range", "Range", range),
        section("control", "Control Options", chain),
    ]
}

/// The range waits for its curve, and the check of the joint waits for the chain.
pub(super) fn disable_waiting_range(
    panel: &mut PropertyPanelSpec,
    options: &LocatorOptions,
    picked: usize,
) {
    let has_range = picked > 0 && is_on(options, MODIFY_RANGE);
    for field in [START, END] {
        panel.set_enabled(field, has_range);
    }
    for field in [CONNECT, CONNECTED.id] {
        panel.set_enabled(field, is_on(options, CHAIN_SELECT));
    }
}

/// What the browser tells about the options.
pub(super) fn curve_deviation_rows(options: &LocatorOptions) -> Vec<String> {
    match options.measured_part(LocatorKind::CurveDeviation) {
        [0.0, 1.0] => Vec::new(),
        [start, end] => vec![format!("Range: {start} to {end}")],
    }
}

fn measured_curves(locator: &Locator) -> Result<[&String; 2], String> {
    match locator.anchors.as_slice() {
        [LocatorAnchor::Edge(from), LocatorAnchor::Edge(to)] => Ok([from, to]),
        anchors => Err(wrong_items(locator.kind, anchors)),
    }
}

impl EvaluatedPart {
    pub(super) fn curve_deviation_reading(
        &self,
        locator: &Locator,
    ) -> Result<LocatorReading, String> {
        let options = &locator.options;
        let chains = self.measured_chains(measured_curves(locator)?, options)?;
        let parts = chains[0].parts(options.measured_part(locator.kind))?;
        let target = DeviationTarget::curves(&chains[1].edges(), options.projected_along)?;
        let mut found = chain_deviation_range(&parts, &target)?;
        let more = |count| chain_deviation_comb(&parts, &target, count);
        found.comb = with_density(options, found.comb, more)?;
        let mut reading = limits_reading(locator, &found);
        if is_on(options, COMB) {
            reading.needles = comb_lines(options, &found.comb, None)?;
        }
        if is_on(options, CHAIN_SELECT) {
            tell_chains(&mut reading, options, &chains);
        }
        Ok(reading)
    }

    /// A curve of the first chain is never in the second one.
    fn measured_chains(
        &self,
        [from, to]: [&String; 2],
        options: &LocatorOptions,
    ) -> Result<[CurveChain; 2], String> {
        if !is_on(options, CHAIN_SELECT) {
            return Ok([self.single_curve(from)?, self.single_curve(to)?]);
        }
        let level = CONNECTED.of(options);
        let first = self.curve_chain(from, std::slice::from_ref(to), level)?;
        let second = self.curve_chain(to, &first.keys(), level)?;
        Ok([first, second])
    }
}

/// The number of the curves in each chain, and the check where the chains are nearest.
fn tell_chains(reading: &mut LocatorReading, options: &LocatorOptions, chains: &[CurveChain; 2]) {
    let [from, to] = chains.each_ref().map(|chain| chain.keys().len());
    reading
        .notes
        .push(format!("Chain Select: {from} to {to} curves"));
    let [Some(from), Some(to)] = chains.each_ref().map(CurveChain::ends) else {
        return;
    };
    if !is_on(options, CONNECT) {
        return;
    }
    let (joint, level) = (Joint::nearest([from, to]), CONNECTED.of(options));
    let found = joint_verdict(&joint, level, options.limits());
    let text = format!("{CONNECT} G{level}: {}", verdict(found.miss.as_deref()));
    let (at, miss) = (found.at, found.miss.clone());
    reading.verdicts.push(found);
    reading.edges.push((at, text.clone(), miss.is_none()));
    reading.stations.push((at, miss));
    reading.notes.push(text);
}
