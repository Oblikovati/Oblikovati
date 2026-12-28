// SPDX-License-Identifier: GPL-2.0-only
//! The bore that lets a fastener through (ISO 273 for metric sizes, ASME B18.2.8 for inch sizes).
use crate::{
    feature::hole::{HoleFastenerFit, HoleFastenerSpec},
    features::wire_helpers::wire_err,
};
use oblikovati_api::wire::featureargs::HoleClearance;
use oblikovati_foundation::DomainError;

const METRIC: &str = "ISO 273";
const INCH: &str = "ASME B18.2.8";

/// The nominal size, and the bore in inches for a close, a medium, and a free fit.
const INCH_BORES: &[(&str, [f64; 3])] = &[
    ("#2", [0.094, 0.102, 0.116]),
    ("#4", [0.120, 0.129, 0.144]),
    ("#6", [0.154, 0.170, 0.185]),
    ("#8", [0.180, 0.196, 0.213]),
    ("#10", [0.206, 0.221, 0.238]),
    ("1/4", [0.266, 0.281, 0.297]),
    ("5/16", [0.328, 0.344, 0.359]),
    ("3/8", [0.391, 0.406, 0.422]),
    ("1/2", [0.531, 0.562, 0.609]),
];

/// The nominal size, and the bore in mm for a close, a medium, and a free fit.
const BORES: &[(&str, [f64; 3])] = &[
    ("M1.6", [1.7, 1.8, 2.0]),
    ("M2", [2.2, 2.4, 2.6]),
    ("M2.5", [2.7, 2.9, 3.1]),
    ("M3", [3.2, 3.4, 3.6]),
    ("M4", [4.3, 4.5, 4.8]),
    ("M5", [5.3, 5.5, 5.8]),
    ("M6", [6.4, 6.6, 7.0]),
    ("M8", [8.4, 9.0, 10.0]),
    ("M10", [10.5, 11.0, 12.0]),
    ("M12", [13.0, 13.5, 14.5]),
    ("M14", [15.0, 15.5, 16.5]),
    ("M16", [17.0, 17.5, 18.5]),
    ("M18", [19.0, 20.0, 21.0]),
    ("M20", [21.0, 22.0, 24.0]),
    ("M22", [23.0, 24.0, 26.0]),
    ("M24", [25.0, 26.0, 28.0]),
    ("M27", [28.0, 30.0, 32.0]),
    ("M30", [31.0, 33.0, 35.0]),
    ("M33", [34.0, 36.0, 38.0]),
    ("M36", [37.0, 39.0, 42.0]),
    ("M39", [40.0, 42.0, 45.0]),
    ("M42", [43.0, 45.0, 48.0]),
    ("M45", [46.0, 48.0, 52.0]),
    ("M48", [50.0, 52.0, 56.0]),
    ("M52", [54.0, 56.0, 62.0]),
    ("M56", [58.0, 62.0, 66.0]),
    ("M60", [62.0, 66.0, 70.0]),
    ("M64", [66.0, 70.0, 74.0]),
];

fn check_clearance_standard(given: &str, standard: &str, size: &str) -> Result<(), DomainError> {
    let given = given.trim();
    if !given.is_empty() && !given.eq_ignore_ascii_case(standard) {
        return Err(wire_err(
            format!("hole clearance standard {given:?} of {size}"),
            standard,
        ));
    }
    Ok(())
}

/// The fastener of a clearance hole and the diameter of its bore in cm.
pub(crate) fn clearance_bore(
    request: &HoleClearance,
) -> Result<(HoleFastenerSpec, f64), DomainError> {
    let (fit, column) = fit(&request.fit)?;
    let (size, bores, is_metric) =
        size_row(&request.fastener).ok_or_else(|| unknown_fastener_err(&request.fastener))?;
    let (standard, fastener_type) = if is_metric {
        (METRIC, "Metric")
    } else {
        (INCH, "Inch")
    };
    check_clearance_standard(&request.standard, standard, size)?;
    let fastener = HoleFastenerSpec {
        standard: standard.into(),
        fastener_type: fastener_type.into(),
        size: size.into(),
        fit,
    };
    Ok((fastener, bores[column]))
}

fn unknown_fastener_err(fastener: &str) -> DomainError {
    let sizes: Vec<_> = BORES
        .iter()
        .chain(INCH_BORES)
        .map(|(name, _)| *name)
        .collect();
    wire_err(
        format!("hole clearance fastener {fastener:?}"),
        format!("one of {}", sizes.join(", ")),
    )
}

/// The name of a size, its bores in cm, and if it is a metric size.
fn size_row(fastener: &str) -> Option<(&'static str, [f64; 3], bool)> {
    // The pitch does not change the bore, so M6 and M6x1 are the same fastener here.
    let size = fastener.trim().split(['x', 'X']).next().unwrap_or_default();
    let find = |rows: &'static [(&'static str, [f64; 3])], unit: f64| {
        let row = rows.iter().find(|(name, _)| *name == size)?;
        Some((row.0, row.1.map(|bore| bore * unit)))
    };
    let metric = find(BORES, 0.1).map(|(name, bores)| (name, bores, true));
    metric.or_else(|| find(INCH_BORES, 2.54).map(|(name, bores)| (name, bores, false)))
}

/// The bore in cm for a size and a fit of the panel.
pub(super) fn clearance_size(size: &str, fit: &str) -> Option<f64> {
    let column = match fit {
        "Close" => 0,
        "Loose" => 2,
        _ => 1,
    };
    size_row(size).map(|(_, bores, _)| bores[column])
}

fn fit(text: &str) -> Result<(HoleFastenerFit, usize), DomainError> {
    match text.trim() {
        "close" => Ok((HoleFastenerFit::Close, 0)),
        "" | "medium" => Ok((HoleFastenerFit::Normal, 1)),
        "free" => Ok((HoleFastenerFit::Loose, 2)),
        other => Err(wire_err(
            format!("hole clearance fit {other:?}"),
            "close, medium, or free",
        )),
    }
}
