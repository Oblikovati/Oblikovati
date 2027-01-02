// SPDX-License-Identifier: GPL-2.0-only
//! Mesh Reduce in the Edit Mesh panel: the limit is a deviation, a part of the triangles, or their
//! number (#4405).
use super::{result_map, wire_add::above_zero};
use crate::{
    feature::surfacing_feature::MeasuredMesh,
    features::{
        field::{choice, note, quantity, size},
        panel_input::PanelInput,
        spec::{InitialPanelValues, prelude::*},
        surfacing_slices::{panel_parts::number, source_args::SourceArgs},
        wire_helpers::wire_err,
    },
    surfacing::mesh::{TriangleMesh, mesh_deviation},
};
use serde_json::{Value, json};

const MODE: &str = "reduceMode";
pub(super) const DEVIATION: &str = "maxDeviation";
const PERCENT: &str = "percent";
const TRIANGLES: &str = "triangles";
const CHORDAL: &str = "Chordal deviation";
const FRACTION: &str = "Fraction";
const COUNT: &str = "Number of triangles";
const DEFAULT_CM: f64 = 0.005;

pub(super) const FIELDS: &[&str] = &[
    "numTriangles",
    "numVertices",
    "reachedDeviation",
    MODE,
    DEVIATION,
    PERCENT,
    TRIANGLES,
    result_map::SHOW,
    result_map::AUTO_RAMP,
    result_map::RAMP,
    result_map::ACCEPTABLE,
];
/// The fields that the host writes, and then those that have an effect only with a map.
const DISABLED: [&str; 6] = [
    "numTriangles",
    "numVertices",
    "reachedDeviation",
    result_map::AUTO_RAMP,
    result_map::RAMP,
    result_map::ACCEPTABLE,
];
const RESULTS: usize = 3;

pub(super) const ROWS: &[FieldBlueprint] = &[
    note("numTriangles", "Num Triangles"),
    note("numVertices", "Num Vertices"),
    note("reachedDeviation", "Deviation"),
    choice(MODE, "Mode", &[CHORDAL, FRACTION, COUNT], CHORDAL),
    size(DEVIATION, "Max Deviation", Dimension::Length, "0.05 mm"),
    quantity(PERCENT, "Reduction %", Dimension::Unitless, "50"),
    quantity(TRIANGLES, "Triangles", Dimension::Unitless, "100"),
];

/// How far a reduction goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum ReduceLimit {
    Deviation(f64),
    /// The part of the triangles that stays, in percent, when the deviation in cm permits it.
    Percent(u32, f64),
    Triangles(u32),
}

fn mode(name: &str) -> PanelValue {
    PanelValue::Choice(name.into())
}

/// The mode in the panel. A number of triangles without a mode is the limit, as before the modes.
fn chosen_mode(values: &InitialPanelValues) -> &str {
    match values.get(MODE) {
        Some(PanelValue::Choice(name)) => name,
        _ if values.contains_key(TRIANGLES) => COUNT,
        _ => CHORDAL,
    }
}

pub(super) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    match field {
        PERCENT => chosen_mode(values) == FRACTION,
        TRIANGLES => chosen_mode(values) == COUNT,
        DEVIATION => chosen_mode(values) != COUNT,
        _ => true,
    }
}

/// The results, and the settings of the map while the panel shows no map.
pub(super) fn disabled(values: &InitialPanelValues) -> &'static [&'static str] {
    match result_map::is_on(values) {
        true => DISABLED.split_at(RESULTS).0,
        false => &DISABLED,
    }
}

/// A typed limit selects its mode, thus the number that the user typed is the number in use.
///
/// Example: `follow_edit("triangles", values)` selects "Number of triangles".
pub(crate) fn follow_edit(field: &str, values: &mut InitialPanelValues) {
    let name = match field {
        TRIANGLES => COUNT,
        PERCENT => FRACTION,
        _ => return,
    };
    values.insert(MODE.into(), mode(name));
}

/// Write the limit of the selected mode into the arguments of the feature.
pub(super) fn add_limit(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    input.choice(MODE)?;
    let mode = chosen_mode(input.values()).to_owned();
    if mode == COUNT {
        args[TRIANGLES] = json!(input.count(TRIANGLES)?);
        return Ok(());
    }
    args["deviation"] = json!(input.expression(DEVIATION)?);
    if mode == FRACTION {
        args[PERCENT] = json!(input.count(PERCENT)?);
    }
    Ok(())
}

/// A recipe from before has only the number of triangles.
pub(super) fn limit(
    doc: &PartDocument,
    source: SourceArgs<'_>,
) -> Result<ReduceLimit, DomainError> {
    let percent = u32::try_from(source.count(PERCENT, 0)?).unwrap_or(u32::MAX);
    if percent > 99 {
        let label = format!("{} {percent}", source.label(PERCENT));
        return Err(wire_err(label, "1 to 99"));
    }
    if percent == 0 && source.text("deviation").is_none() {
        let count = source.count(TRIANGLES, 100)?;
        let count = u32::try_from(count).map_err(|cause| wire_err(source.label(TRIANGLES), cause));
        return count.map(ReduceLimit::Triangles);
    }
    let deviation = above_zero(doc, source, ("deviation", DEFAULT_CM))?;
    Ok(match percent {
        0 => ReduceLimit::Deviation(deviation),
        _ => ReduceLimit::Percent(percent, deviation),
    })
}

/// The limit of a feature that exists.
pub(super) fn shown((count, deviation): (u32, f64), percent: u32) -> InitialPanelValues {
    let number = |value: u32| number(f64::from(value));
    if deviation <= 0.0 {
        return panel_map([(MODE, mode(COUNT)), (TRIANGLES, number(count))]);
    }
    let deviation = (DEVIATION, expr_val(deviation, "cm"));
    match percent {
        0 => panel_map([(MODE, mode(CHORDAL)), deviation]),
        _ => panel_map([
            (MODE, mode(FRACTION)),
            deviation,
            (PERCENT, number(percent)),
        ]),
    }
}

/// The size of the reduced mesh, and its largest distance in cm from `source`, which is measured here
/// when the reduction did not do it.
///
/// Example: `result_lines(&source, (reduced, None))[0]` is "Num Triangles: 26".
pub(super) fn result_lines(source: &TriangleMesh, made: &MeasuredMesh) -> Vec<String> {
    let reduced = &made.mesh;
    let measured = made.deviation;
    let deviation = 10.0 * measured.unwrap_or_else(|| mesh_deviation(source, reduced));
    vec![
        format!("Num Triangles: {}", reduced.triangles.len()),
        format!("Num Vertices: {}", reduced.vertices.len()),
        format!("Deviation: {deviation:.4} mm"),
    ]
}

#[cfg(test)]
#[path = "reduce_tests.rs"]
mod tests;
