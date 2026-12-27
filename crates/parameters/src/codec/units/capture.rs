// SPDX-License-Identifier: GPL-2.0-only

use super::*;

pub(in crate::codec) fn capture_units(units: &UnitsOfMeasure) -> Result<Value, PackageCodecError> {
    let mut entries: BTreeMap<String, String> = CATEGORIES
        .iter()
        .map(|dim| {
            (
                category_name(*dim).into(),
                units.preferred_name(*dim).into(),
            )
        })
        .collect();
    insert_display_entries(&mut entries, units)?;
    if units.working_scale() != 1.0 {
        entries.insert("workingScale".into(), units.working_scale().to_string());
    }
    serde_yaml_ng::to_value(entries).map_err(codec_error)
}

fn insert_display_entries(
    entries: &mut BTreeMap<String, String>,
    units: &UnitsOfMeasure,
) -> Result<(), PackageCodecError> {
    let d = units.display_options();
    entries.insert("lengthPrecision".into(), d.length_precision.to_string());
    entries.insert("anglePrecision".into(), d.angle_precision.to_string());
    entries.insert("lengthFormat".into(), format_name(d.length_format)?.into());
    let angle = match d.angle_format {
        AngleFormat::Decimal => "decimal",
        AngleFormat::DegreesMinutesSeconds => "dms",
    };
    entries.insert("angleFormat".into(), angle.into());
    Ok(())
}

fn format_name(format: ParameterDisplayFormat) -> Result<&'static str, PackageCodecError> {
    match format {
        DISPLAY_FORMAT_DECIMAL => Ok("decimal"),
        DISPLAY_FORMAT_FRACTIONAL => Ok("fractional"),
        DISPLAY_FORMAT_ARCHITECTURAL => Ok("architectural"),
        _ => Err(invalid_unit(
            "lengthFormat",
            &format!("{format:?}"),
            "a supported length format",
        )),
    }
}
