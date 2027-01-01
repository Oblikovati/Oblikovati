// SPDX-License-Identifier: GPL-2.0-only
//! Deviation Table and Deviation Panel: the values of all deviation locators in one table, and what
//! the view shows of them (#4405).

use super::{
    Locator, LocatorKind, LocatorOptions,
    cleanup::type_of,
    continuity::MAX_LABELS,
    deviation::{MAX, MEAN, MIN},
    document::refused,
    measurement::{LocatorReading, SizedLine},
    number_field::{DEVIATION_SCALE, LEAST_SHOWN, MOST_SHOWN},
    panel::{button, section, switch},
};
use crate::{document::PartDocument, eval::EvaluatedPart};
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::{DomainError, UnitsOfMeasure};

const ALL_COMBS: &str = "resetToInfinity";
const NO_LOCATOR: &str = "No deviation locators";
const NO_VALUE: &str = "\u{2014}";
const COLUMNS: [&str; 7] = ["Name", "Type", MIN, MAX, MEAN, "Units", "Status"];
/// The action of a row that selects its locator in the view.
const SELECT: &str = "Select";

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

fn is_listed(locator: &Locator) -> bool {
    // A map has a value at each place, thus a row cannot tell them.
    locator.kind != LocatorKind::DeviationMap
        && ["Deviation", "Continuity"].contains(&type_of(locator.kind))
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
    values.into_iter().chain(numbers).chain([all]).collect()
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
        let shown = previewed(start, fields, units);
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

impl EvaluatedPart {
    /// The table with the values that the deviation and continuity locators of `part` have now, also
    /// the ones that the view does not show. The action of a row has the identity of its locator.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// let table = evaluated.deviation_table(&part, "Inspect.DeviationTable");
    /// assert_eq!(table.title, "Deviation Table");
    /// ```
    pub fn deviation_table(&self, part: &PartDocument, command: &str) -> PropertyPanelSpec {
        let units = part.parameters().units();
        let locators = part.extras.locators.iter().filter(|it| is_listed(it));
        let rows: Vec<_> = locators.map(|it| self.table_row(part, it, units)).collect();
        let control = if rows.is_empty() {
            note("empty", NO_LOCATOR.into())
        } else {
            PanelControlSpec::Table {
                id: "deviations".into(),
                columns: COLUMNS.map(String::from).to_vec(),
                rows,
                row_actions: vec![SELECT.into()],
            }
        };
        let mut panel = PropertyPanelSpec::new(command, "Deviation Table");
        panel.sections = vec![section("values", "Values", vec![control])];
        panel
    }

    fn table_row(
        &self,
        part: &PartDocument,
        locator: &Locator,
        units: &UnitsOfMeasure,
    ) -> (String, Vec<PanelControlSpec>) {
        let mut full = locator.clone();
        for item in [MIN, MAX, MEAN, MAX_LABELS] {
            full.options.switched.insert(item.into(), true);
        }
        let reading = self
            .with_visible_surfaces(part, &full)
            .and_then(|it| self.read_locator(&it));
        let cells = row_texts(locator, reading, units);
        let cells = cells.into_iter().zip(COLUMNS);
        let cells = cells.map(|(text, column)| note(&format!("{}/{column}", locator.id), text));
        (locator.id.to_string(), cells.collect())
    }
}

fn note(id: &str, text: String) -> PanelControlSpec {
    PanelControlSpec::Note {
        id: id.into(),
        text,
    }
}

/// The texts of the columns. A locator without a value tells the reason as its status.
fn row_texts(
    locator: &Locator,
    reading: Result<LocatorReading, String>,
    units: &UnitsOfMeasure,
) -> [String; 7] {
    let none = || NO_VALUE.to_owned();
    let (name, tool) = (locator.name.clone(), locator.kind.tool().name.to_owned());
    let ([least, most, mean, unit], status) = match reading {
        Ok(reading) if locator.kind.is_continuity() => {
            // Each difference of a check has its own unit.
            let texts = reading.values.iter().map(|it| it.row_text(units, locator));
            let largest = texts.collect::<Vec<_>>().join(", ");
            ([none(), largest, none(), none()], "OK".to_owned())
        }
        Ok(reading) => (divide_unit(limit_texts(&reading, units)), "OK".to_owned()),
        Err(cause) => ([(); 4].map(|()| none()), cause),
    };
    [name, tool, least, most, mean, unit, status]
}

/// The three numbers, and the unit that they have.
fn divide_unit(values: [String; 3]) -> [String; 4] {
    let unit = values.iter().find_map(|text| text.split_once(' '));
    let unit = unit.map_or(NO_VALUE, |(_, unit)| unit).to_owned();
    let number = |text: &String| {
        text.split_once(' ')
            .map_or(&**text, |(it, _)| it)
            .to_owned()
    };
    let [least, most, mean] = values.each_ref().map(number);
    [least, most, mean, unit]
}

/// The least, the largest, and the mean value. A deviation at one place is all three.
fn limit_texts(reading: &LocatorReading, units: &UnitsOfMeasure) -> [String; 3] {
    let values = &reading.values;
    let text = |name: &str| {
        let named = values.iter().find(|value| value.name == name);
        let only = values.first().filter(|_| values.len() == 1);
        let found = named.or(only).and_then(|it| Some((it.amount?, it.unit)));
        found.map_or(NO_VALUE.into(), |(amount, unit)| unit.text(amount, units))
    };
    [MIN, MAX, MEAN].map(text)
}
