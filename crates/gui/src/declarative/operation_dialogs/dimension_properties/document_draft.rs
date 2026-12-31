// SPDX-License-Identifier: GPL-2.0-only
//! The values of the Document Settings page that the user did not apply yet.

use super::types::GuiDimensionProperties;
use oblikovati_api::wire::ParameterSettingsInfo;
use oblikovati_foundation::{StandardToleranceRow, ToleranceFormat};

/// One table of standard tolerances, for the lengths or for the angles.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct ToleranceTable {
    pub(super) rows: Vec<StandardToleranceRow>,
    pub(super) selected: Option<usize>,
}

impl ToleranceTable {
    fn of(rows: &str) -> Self {
        Self {
            rows: ToleranceFormat::parse_standard_tolerance_rows(rows),
            selected: None,
        }
    }

    pub(super) fn add(&mut self, precision: i64, unit: &str) {
        self.rows.push(StandardToleranceRow {
            precision,
            tolerance: format!("0 {unit}"),
        });
    }

    pub(super) fn delete_selected(&mut self) {
        let row = self.selected.take().filter(|row| *row < self.rows.len());
        if let Some(row) = row {
            self.rows.remove(row);
        }
    }

    /// A number without a unit gets the unit of the table.
    fn text(&self, unit: &str) -> String {
        let rows: Vec<_> = self.rows.iter().map(|row| with_unit(row, unit)).collect();
        ToleranceFormat::format_standard_tolerance_rows(&rows)
    }
}

fn with_unit(row: &StandardToleranceRow, unit: &str) -> StandardToleranceRow {
    let text = row.tolerance.trim().replace(',', ".");
    let tolerance = if text.parse::<f64>().is_ok() {
        format!("{text} {unit}")
    } else {
        text
    };
    StandardToleranceRow {
        precision: row.precision,
        tolerance,
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct DocumentDraft {
    pub(super) settings: ParameterSettingsInfo,
    pub(super) linear: ToleranceTable,
    pub(super) angular: ToleranceTable,
    pub(super) dirty: bool,
}

pub(super) const LINEAR_UNIT: &str = "mm";
pub(super) const ANGULAR_UNIT: &str = "deg";

impl DocumentDraft {
    pub(super) fn of(settings: &ParameterSettingsInfo) -> Self {
        Self {
            linear: ToleranceTable::of(&settings.linear_standard_tolerance),
            angular: ToleranceTable::of(&settings.angular_standard_tolerance),
            settings: settings.clone(),
            dirty: false,
        }
    }

    /// The settings of the document with the decimal sign of the user.
    pub(super) fn shown_in(window: &GuiDimensionProperties) -> Self {
        let mut draft = Self::of(&window.settings);
        if window.decimal_comma {
            let rows = draft.linear.rows.iter_mut().chain(&mut draft.angular.rows);
            rows.for_each(|row| row.tolerance = crate::with_decimal_comma(&row.tolerance));
        }
        draft
    }

    pub(super) fn change(&self) -> ParameterSettingsInfo {
        ParameterSettingsInfo {
            linear_standard_tolerance: self.linear.text(LINEAR_UNIT),
            angular_standard_tolerance: self.angular.text(ANGULAR_UNIT),
            ..self.settings.clone()
        }
    }
}
