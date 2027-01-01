// SPDX-License-Identifier: GPL-2.0-only
//! Deviation Panel: what the view shows of the deviation locators (#4405).

use super::{
    LocatorKind, LocatorOptions,
    deviation::{MAX, MEAN, MIN},
    document::refused,
    measurement::SizedLine,
    number_field::{DEVIATION_SCALE, LEAST_SHOWN, MOST_SHOWN},
    panel::{button, section, switch},
    table_fields::{DENSITY, PRECISION},
};
use crate::document::PartDocument;
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::{DomainError, UnitsOfMeasure};

const ALL_COMBS: &str = "resetToInfinity";
const NO_LOCATOR: &str = "No deviation locators";

/// The lines of a comb inside the limits, and the grey ones outside them.
pub(super) fn divide_comb(
    options: &LocatorOptions,
    comb: Vec<SizedLine>,
) -> [Vec<Vec<[f64; 3]>>; 2] {
    let limits = LEAST_SHOWN.of(options)..=MOST_SHOWN.of(options);
    let (inside, outside): (Vec<_>, Vec<_>) = comb
        .into_iter()
        .partition(|(size, _)| limits.contains(size));
    [inside, outside].map(|lines| lines.into_iter().map(|(_, line)| line).collect())
}

/// The options with the changed `fields` of the panel. The view has no effect on them.
fn displayed(
    mut options: LocatorOptions,
    fields: &[(String, PanelValue)],
    units: &UnitsOfMeasure,
) -> Result<LocatorOptions, DomainError> {
    for field in fields {
        if field.0 == ALL_COMBS {
            for limit in [LEAST_SHOWN.id, MOST_SHOWN.id] {
                options.numbers.remove(limit);
            }
        } else {
            options = options.with(std::slice::from_ref(field), [0.0, 0.0, 1.0], units)?;
        }
    }
    with_ordered_limits(options)
}

fn with_ordered_limits(options: LocatorOptions) -> Result<LocatorOptions, DomainError> {
    let [least, most] = [&LEAST_SHOWN, &MOST_SHOWN].map(|limit| limit.of(&options));
    if least > most {
        let subject = format!("a display threshold from {least} cm to {most} cm");
        return Err(refused(
            subject,
            "a minimum that is not more than the maximum",
        ));
    }
    Ok(options)
}

/// A field that the user still types has no correct value for a moment, thus it changes nothing.
fn previewed(
    start: LocatorOptions,
    fields: &[(String, PanelValue)],
    units: &UnitsOfMeasure,
) -> LocatorOptions {
    fields.iter().fold(start, |options, field| {
        let next = displayed(options.clone(), std::slice::from_ref(field), units);
        next.unwrap_or(options)
    })
}

fn display_controls(
    kind: LocatorKind,
    shown: &LocatorOptions,
    units: &UnitsOfMeasure,
) -> Vec<PanelControlSpec> {
    let values = [MIN, MAX, MEAN].map(|item| switch(item, item, kind.shows(shown, item)));
    let numbers = [&DEVIATION_SCALE, &LEAST_SHOWN, &MOST_SHOWN];
    let numbers = numbers.map(|number| number.control(shown, units));
    let all = button(ALL_COMBS, "Reset To Infinity", true);
    let texts = [&PRECISION, &DENSITY].map(|number| number.control(shown, units));
    let values = values.into_iter().chain(numbers).chain([all]);
    values.chain(texts).collect()
}

impl PartDocument {
    /// The panel with what the view shows of the deviation locators, with the changed `fields`. It
    /// starts with the options of the first one.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let panel = doc.deviation_panel("Inspect.DeviationPanel", &[]);
    /// assert_eq!(panel.title, "Deviation Panel");
    /// ```
    pub fn deviation_panel(
        &self,
        command: &str,
        fields: &[(String, PanelValue)],
    ) -> PropertyPanelSpec {
        let units = self.parameters().units();
        let first = self.extras.locators.iter().find(|it| it.kind.has_range());
        let kind = first.map_or(LocatorKind::CurveDeviation, |it| it.kind);
        let start = first.map_or_else(LocatorOptions::default, |it| it.options.clone());
        let mut shown = previewed(start, fields, units);
        // Without a choice the texts have the digits of the document.
        let digits = units.display_options().length_precision as f64;
        shown.numbers.entry(PRECISION.id.into()).or_insert(digits);
        let controls = display_controls(kind, &shown, units);
        let mut panel = PropertyPanelSpec::new(command, "Deviation Panel");
        panel.sections = vec![section("display", "Display", controls)];
        panel
    }

    /// Give the changed `fields` of the panel to the `picked` locators, or to all when none of
    /// them has a smallest and a largest deviation. Return the number of the changed locators.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.set_deviation_display(&[], &[]).is_err(), "no locator");
    /// ```
    pub fn set_deviation_display(
        &mut self,
        fields: &[(String, PanelValue)],
        picked: &[u64],
    ) -> Result<usize, DomainError> {
        let units = self.parameters().units().clone();
        let scope = self.display_scope(picked);
        if scope.is_empty() {
            return Err(refused(NO_LOCATOR.into(), "a locator with a deviation"));
        }
        let mut changed = self.extras.locators.clone();
        for locator in changed.iter_mut().filter(|it| scope.contains(&it.id)) {
            locator.options = displayed(locator.options.clone(), fields, &units)?;
        }
        self.extras.locators = changed;
        self.bump_generation();
        Ok(scope.len())
    }

    fn display_scope(&self, picked: &[u64]) -> Vec<u64> {
        let locators = self.extras.locators.iter();
        let all = locators.filter(|it| it.kind.has_range()).map(|it| it.id);
        let (chosen, others): (Vec<_>, Vec<_>) = all.partition(|id| picked.contains(id));
        if chosen.is_empty() { others } else { chosen }
    }
}
