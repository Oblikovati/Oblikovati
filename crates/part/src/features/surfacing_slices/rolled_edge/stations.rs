// SPDX-License-Identifier: GPL-2.0-only
//! The values along the curve: one table for each size, and the choice of the table in the panel.
use super::{super::panel_parts::linked_name, chosen};
use crate::{
    features::{
        fillet::middle_of_largest_gap, list_field::RowSpec, panel_input::PanelInput,
        spec::prelude::*,
    },
    surfacing::fillets_blends::edge_roll::{RollLaw, RollSide, RollVariable},
};
use serde_json::{Value, json};

pub(super) const VARIABLE: &str = "variable";
/// Panel text and API name of each table, in the order of `LAWS` and `TABLES`.
pub(super) const VARIABLES: [(&str, &str); 4] = [
    ("Radius", "radius"),
    ("Length", "length"),
    ("Angle", "angle"),
    ("Wall Angle", "wallAngle"),
];
pub(super) const LAWS: [RollVariable; 4] = [
    RollVariable::Radius,
    RollVariable::Length,
    RollVariable::Angle,
    RollVariable::WallAngle,
];

/// The table of one size.
#[derive(Debug)]
pub(super) struct StationTable {
    /// The panel field, which is also the last step of the argument.
    pub(super) field: &'static str,
    /// The object that has the argument, with a slash; the wall angle is in no object.
    object: &'static str,
    /// The name of the value in each station of the argument.
    value: &'static str,
    dimension: Dimension,
    rows: RowSpec,
}

pub(super) static TABLES: [StationTable; 4] = [
    StationTable {
        field: "radiusStations",
        object: "section/",
        value: "radius",
        dimension: Dimension::Length,
        rows: table(&LENGTHS, |rows| middle_of_largest_gap(rows, "10 mm")),
    },
    StationTable {
        field: "lengthStations",
        object: "flange/",
        value: "value",
        dimension: Dimension::Length,
        rows: table(&LENGTHS, |rows| middle_of_largest_gap(rows, "10 mm")),
    },
    StationTable {
        field: "angleStations",
        object: "flange/",
        value: "value",
        dimension: Dimension::Angle,
        rows: table(&ANGLES, |rows| middle_of_largest_gap(rows, "90 deg")),
    },
    StationTable {
        field: "wallAngleStations",
        object: "",
        value: "value",
        dimension: Dimension::Angle,
        rows: table(&ANGLES, |rows| middle_of_largest_gap(rows, "0 deg")),
    },
];

type Columns = [(&'static str, Dimension); 2];
const LENGTHS: Columns = [
    ("Position", Dimension::Unitless),
    ("Value", Dimension::Length),
];
const ANGLES: Columns = [
    ("Position", Dimension::Unitless),
    ("Value", Dimension::Angle),
];

const fn table(columns: &'static Columns, new_row: fn(&[Vec<String>]) -> Vec<String>) -> RowSpec {
    RowSpec {
        columns,
        defaults: &[],
        add_label: "Add Station",
        new_row,
    }
}

/// The panel field of the table at this place.
pub(super) const fn rows_field(at: usize) -> FieldBlueprint {
    FieldBlueprint::Rows {
        id: TABLES[at].field,
        spec: &TABLES[at].rows,
    }
}

/// The panel shows only the table that the user chose. The other tables keep their rows, and they
/// have their effect.
pub(super) fn is_shown(field: &str, values: &InitialPanelValues) -> Option<bool> {
    let at = TABLES.iter().position(|table| table.field == field)?;
    Some(chosen(values, VARIABLE, VARIABLES[0].0) == VARIABLES[at].0)
}

/// Add the stations of the section and of the flange, whose constant sizes are in `args`.
pub(super) fn add_side_stations(
    input: &mut PanelInput<'_>,
    args: &mut Value,
) -> Result<(), DomainError> {
    for (table, size) in TABLES.iter().zip(["radius", "length", "angle"]) {
        let object = table.object.trim_end_matches('/');
        let constant = args[object][size].clone();
        let stations = table.args(input, &constant)?;
        if !stations.is_null() {
            args[object][table.field] = stations;
        }
    }
    Ok(())
}

/// The three tables of the section and of the flange.
pub(super) fn shown_side_stations(
    feature: (&PartFeatureDefinition, &PartDocument),
    side: &RollSide,
) -> InitialPanelValues {
    let laws = [&side.section.size, &side.flange.length, &side.flange.angle];
    let shown = TABLES.iter().zip(laws);
    shown
        .map(|(table, law)| (table.field.to_owned(), table.shown(feature, law)))
        .collect()
}

/// Put the stations in their order, with one at each end of the curve.
fn add_ends(found: &mut Vec<(f64, String)>, constant: &str) {
    for end in [0.0, 1.0] {
        if !found.iter().any(|(position, _)| *position == end) {
            found.push((end, constant.to_owned()));
        }
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
}

impl StationTable {
    /// The stations as an argument, in the order of their positions; null for an empty table. A
    /// table without a station at an end of the curve gets one with the constant size, because the
    /// contract gives no value to the curve before the first station and after the last one.
    pub(super) fn args(
        &self,
        input: &mut PanelInput<'_>,
        constant: &Value,
    ) -> Result<Value, DomainError> {
        let mut found = self.rows_of(input)?;
        if found.is_empty() {
            return Ok(Value::Null);
        }
        let no_size = || input.refuse(self.field, "no stations: the panel has no such size now");
        add_ends(&mut found, constant.as_str().ok_or_else(no_size)?);
        let station = |(at, size): (f64, String)| json!({ "position": at, (self.value): size });
        Ok(found.into_iter().map(station).collect())
    }

    fn rows_of(&self, input: &mut PanelInput<'_>) -> Result<Vec<(f64, String)>, DomainError> {
        let rows = input.rows(self.field, &self.rows);
        let read = |row: Vec<String>| match row.as_slice() {
            [position, size] => {
                let position = input.evaluate(self.field, position)?.value;
                Ok((position, self.with_unit(input.doc, size)))
            }
            _ => Err(input.refuse(self.field, "a position and a value in each row")),
        };
        rows.into_iter().map(read).collect()
    }

    /// A number without a unit has the unit of the document, as in the other fields.
    fn with_unit(&self, doc: &PartDocument, size: &str) -> String {
        let (parameters, size) = (doc.parameters(), size.trim());
        match parameters.find(size) {
            Some(_) => size.to_owned(),
            None => parameters.qualify_authored(size, self.dimension),
        }
    }

    /// The rows of the table. A size with a parameter shows the name of the parameter.
    pub(super) fn shown(
        &self,
        (def, doc): (&PartFeatureDefinition, &PartDocument),
        law: &RollLaw,
    ) -> PanelValue {
        let row = |(index, (position, size)): (usize, &(f64, f64))| {
            let place = format!("{}{}/{index}/{}", self.object, self.field, self.value);
            let size = linked_name(def, doc, &place).unwrap_or_else(|| self.size_text(*size));
            [position.to_string(), size]
        };
        let rows: Vec<_> = law.stations().iter().enumerate().map(row).collect();
        PanelValue::Text(json!(rows).to_string())
    }

    fn size_text(&self, size: f64) -> String {
        let unit = match self.dimension {
            Dimension::Length => "cm",
            _ => "deg",
        };
        match expr_val(size, unit) {
            PanelValue::Expression(text) => text,
            other => format!("{other:?}"),
        }
    }
}

#[cfg(test)]
#[path = "stations_tests.rs"]
mod tests;
