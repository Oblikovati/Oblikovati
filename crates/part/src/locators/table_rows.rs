// SPDX-License-Identifier: GPL-2.0-only
//! The rows of Deviation Table (#4405).

use super::{
    Locator, LocatorOptions,
    deviation::{MAX, MEAN, MIN},
    deviation_samples::{DeviationSample, failed_levels},
    deviation_table::MeasuredLocator,
    measurement::{LocatorReading, ValueUnit},
};
use oblikovati_foundation::UnitsOfMeasure;

const NO_VALUE: &str = "\u{2014}";
const PASSES: &str = "OK";
const NO_SAMPLES: &str = "No samples";

pub(super) const LOCATOR_COLUMNS: [&str; 7] = ["Name", "Type", MIN, MAX, MEAN, "Units", "Status"];
pub(super) const SAMPLE_COLUMNS: [&str; 11] = [
    "Name",
    "X1",
    "Y1",
    "Z1",
    "X2",
    "Y2",
    "Z2",
    "Gap G0",
    "Angle G1",
    "Curvature G2",
    "Status",
];
/// The unit of the differences of a sample.
const UNITS: [ValueUnit; 3] = [ValueUnit::Length, ValueUnit::Angle, ValueUnit::Percent];

/// A row with its identity. Each cell has its text, and whether it tells a problem.
pub(super) struct TableRow {
    pub(super) id: String,
    pub(super) cells: Vec<(String, bool)>,
}

impl TableRow {
    fn new(id: String, texts: impl IntoIterator<Item = (String, bool)>) -> Self {
        let cells = texts.into_iter().collect();
        Self { id, cells }
    }

    /// The cells without the units of the numbers.
    pub(super) fn file_cells(&self, has_units: bool) -> Vec<String> {
        let text = |(text, _): &(String, bool)| match number_of(text) {
            Some(number) if has_units => number.to_string(),
            _ => text.clone(),
        };
        self.cells.iter().map(text).collect()
    }
}

/// The number at the start of a text, such as 0.2 of "0.2 mm".
pub(super) fn number_of(text: &str) -> Option<f64> {
    let (number, unit) = text.split_once(' ').unwrap_or((text, ""));
    // "G0 fail" and a name such as "1 Left Side" are not numbers.
    (!unit.contains(' ')).then(|| number.parse().ok())?
}

fn good(text: impl Into<String>) -> (String, bool) {
    (text.into(), false)
}

impl MeasuredLocator {
    /// The row with the limits. A locator without a value tells the reason as its status.
    pub(super) fn value_row(&self, units: &UnitsOfMeasure) -> TableRow {
        let locator = &self.locator;
        let units = &*locator.options.units(units);
        let none = || [(); 4].map(|()| NO_VALUE.to_owned());
        let (texts, status) = match &self.reading {
            Ok(reading) => (
                value_texts(locator, reading, units),
                status(&reading.samples, &locator.options),
            ),
            Err(cause) => (none(), (cause.clone(), true)),
        };
        let names = [&*locator.name, locator.kind.tool().name].map(good);
        let cells = names.into_iter().chain(texts.map(good)).chain([status]);
        TableRow::new(locator.id.to_string(), cells)
    }

    /// A row for each place that the `bands` do not remove, or one row that tells why there is none.
    pub(super) fn sample_rows(&self, bands: &SampleBands, units: &UnitsOfMeasure) -> Vec<TableRow> {
        let units = &*self.locator.options.units(units);
        let samples = self.reading.as_ref().map(|it| it.samples.as_slice());
        match samples {
            Ok([]) => vec![self.empty_row(NO_SAMPLES, false)],
            Ok(samples) => {
                let shown = samples.iter().enumerate();
                let shown = shown.filter(|(_, it)| bands.shows(it));
                shown
                    .map(|(index, it)| self.sample_row(index, it, (bands, units)))
                    .collect()
            }
            Err(cause) => vec![self.empty_row(cause, true)],
        }
    }

    fn empty_row(&self, reason: &str, is_problem: bool) -> TableRow {
        let none = (0..SAMPLE_COLUMNS.len() - 2).map(|_| good(NO_VALUE));
        let status = (reason.to_owned(), is_problem);
        let cells = std::iter::once(good(&*self.locator.name));
        let id = format!("{}/none", self.locator.id);
        TableRow::new(id, cells.chain(none).chain([status]))
    }

    fn sample_row(
        &self,
        index: usize,
        sample: &DeviationSample,
        (bands, units): (&SampleBands, &UnitsOfMeasure),
    ) -> TableRow {
        let places = sample.ends.into_iter().flatten();
        let places = places.map(|at| good(without_unit(&ValueUnit::Length.text(at, units))));
        let differences = [0, 1, 2].map(|level| match sample.differences[level] {
            Some(found) => {
                let text = UNITS[level].text(found, units);
                (text, bands.limits.is_in_band(level, found))
            }
            None => good(NO_VALUE),
        });
        let status = status(std::slice::from_ref(sample), &self.locator.options);
        let cells = std::iter::once(good(&*self.locator.name)).chain(places);
        let id = format!("{}/{index}", self.locator.id);
        TableRow::new(id, cells.chain(differences).chain([status]))
    }
}

/// The limits of the bands, and whether the places outside all bands are absent.
#[derive(Default)]
pub(super) struct SampleBands {
    pub(super) limits: LocatorOptions,
    pub(super) is_clipped: bool,
}

impl SampleBands {
    fn shows(&self, sample: &DeviationSample) -> bool {
        let found = sample.differences.iter().enumerate();
        let mut found = found.filter_map(|(level, it)| Some((level, (*it)?)));
        !self.is_clipped || found.any(|(level, it)| self.limits.is_in_band(level, it))
    }
}

fn status(samples: &[DeviationSample], options: &LocatorOptions) -> (String, bool) {
    match failed_levels(samples, options) {
        Some(failed) => (failed, true),
        None => good(PASSES),
    }
}

/// The least, the largest, and the mean value, and their unit.
fn value_texts(locator: &Locator, reading: &LocatorReading, units: &UnitsOfMeasure) -> [String; 4] {
    let none = || NO_VALUE.to_owned();
    if locator.kind.is_continuity() {
        // Each difference of a check has its own unit.
        let texts = reading.values.iter().map(|it| it.row_text(units, locator));
        let largest = texts.collect::<Vec<_>>().join(", ");
        return [none(), largest, none(), none()];
    }
    divide_unit(limit_texts(reading, units))
}

/// The three numbers, and the unit that they have.
fn divide_unit(values: [String; 3]) -> [String; 4] {
    let unit = values.iter().find_map(|text| text.split_once(' '));
    let unit = unit.map_or(NO_VALUE, |(_, unit)| unit).to_owned();
    let [least, most, mean] = values.each_ref().map(|text| without_unit(text));
    [least, most, mean, unit]
}

fn without_unit(text: &str) -> String {
    text.split_once(' ').map_or(text, |(it, _)| it).to_owned()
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
