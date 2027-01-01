// SPDX-License-Identifier: GPL-2.0-only
//! Deviation Table: the values of all deviation and continuity locators, or each place that they
//! measured, with a filter, a sequence, and the lines of a file (#4405).

use super::{
    Locator, LocatorKind, LocatorOptions,
    cleanup::type_of,
    continuity::MAX_LABELS,
    deviation::{MAX, MEAN, MIN},
    measurement::LocatorReading,
    table_rows::{LOCATOR_COLUMNS, SAMPLE_COLUMNS, TableRow},
    table_view::TableView,
};
use crate::{document::PartDocument, eval::EvaluatedPart};
use oblikovati_command_core::{PanelValue, PropertyPanelSpec};
use oblikovati_foundation::UnitsOfMeasure;

/// A locator with the result of its last measurement.
pub(super) struct MeasuredLocator {
    pub(super) locator: Locator,
    pub(super) reading: Result<LocatorReading, String>,
}

/// The measured locators of a part. The part keeps the measurements, thus a filter or another
/// sequence measures nothing again.
pub struct DeviationTable {
    pub(super) measured: Vec<MeasuredLocator>,
    units: UnitsOfMeasure,
}

fn is_listed(locator: &Locator) -> bool {
    // A map has a value at each place, thus a row cannot tell them.
    locator.kind != LocatorKind::DeviationMap
        && ["Deviation", "Continuity"].contains(&type_of(locator.kind))
}

impl EvaluatedPart {
    /// Measure the deviation and continuity locators of `part`, also the ones that the view does not
    /// show.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// let table = evaluated.deviation_table(&part);
    /// assert_eq!(table.panel("Inspect.DeviationTable", &[]).title, "Deviation Table");
    /// ```
    pub fn deviation_table(&self, part: &PartDocument) -> DeviationTable {
        let locators = part.extras.locators.iter().filter(|it| is_listed(it));
        DeviationTable {
            measured: locators.map(|it| self.measured(part, it)).collect(),
            units: part.parameters().units().clone(),
        }
    }

    fn measured(&self, part: &PartDocument, locator: &Locator) -> MeasuredLocator {
        let mut full = locator.clone();
        for item in [MIN, MAX, MEAN, MAX_LABELS] {
            full.options.switched.insert(item.into(), true);
        }
        let full = self.with_visible_surfaces(part, &full);
        MeasuredLocator {
            locator: locator.clone(),
            reading: full.and_then(|it| self.locator_cache().read_for_table(self, &it)),
        }
    }
}

impl DeviationTable {
    /// The window of the table with the changed `fields`. The action of a row has the identity of its
    /// locator before the first "/".
    ///
    /// # Example
    /// See `EvaluatedPart::deviation_table`.
    pub fn panel(&self, command: &str, fields: &[(String, PanelValue)]) -> PropertyPanelSpec {
        let view = TableView::of(fields, &self.units);
        view.panel(command, self, &self.rows(&view), &self.units)
    }

    /// The titles and the rows that the window shows, as cells for a file. A number has no unit; its
    /// title, or the column "Units", tells it.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// let lines = evaluated.deviation_table(&part).lines(&[]);
    /// assert_eq!(lines[0][..2], ["Name", "Type"]);
    /// ```
    pub fn lines(&self, fields: &[(String, PanelValue)]) -> Vec<Vec<String>> {
        let view = TableView::of(fields, &self.units);
        let rows = self.rows(&view);
        let rows = rows.iter().map(|row| row.file_cells(view.shows_samples));
        std::iter::once(view.titles(&self.units))
            .chain(rows)
            .collect()
    }

    fn rows(&self, view: &TableView) -> Vec<TableRow> {
        let listed = self.measured.iter().filter(|it| view.lists(&it.locator));
        let mut rows: Vec<TableRow> = match view.shows_samples {
            true => listed
                .flat_map(|it| it.sample_rows(&view.bands, &self.units))
                .collect(),
            false => listed.map(|it| it.value_row(&self.units)).collect(),
        };
        view.sort(&mut rows);
        rows
    }
}

impl TableView {
    pub(super) fn columns(&self) -> &'static [&'static str] {
        match self.shows_samples {
            true => &SAMPLE_COLUMNS,
            false => &LOCATOR_COLUMNS,
        }
    }
}

impl LocatorOptions {
    /// Whether a value is in the band of the continuity `level`.
    pub(super) fn is_in_band(&self, level: usize, found: f64) -> bool {
        let [least, most] = super::table_fields::BANDS[level].map(|field| field.of(self));
        // A value on the lower limit passes the tolerance.
        found.abs() > least && found.abs() <= most
    }
}
