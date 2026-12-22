// SPDX-License-Identifier: GPL-2.0-only
//! The bore that lets a metric fastener through (ISO 273).
use crate::{
    feature::hole::{HoleFastenerFit, HoleFastenerSpec},
    features::wire_helpers::wire_err,
};
use oblikovati_api::wire::featureargs::HoleClearance;
use oblikovati_foundation::DomainError;

const STANDARD: &str = "ISO 273";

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

/// The fastener of a clearance hole and the diameter of its bore in cm.
pub(super) fn clearance_bore(
    request: &HoleClearance,
) -> Result<(HoleFastenerSpec, f64), DomainError> {
    let standard = request.standard.trim();
    if !standard.is_empty() && !standard.eq_ignore_ascii_case(STANDARD) {
        let subject = format!("hole clearance standard {standard:?}");
        return Err(wire_err(subject, STANDARD));
    }
    let (fit, column) = fit(&request.fit)?;
    // The pitch does not change the bore, so M6 and M6x1 are the same fastener here.
    let size = request.fastener.trim().split(['x', 'X']).next();
    let size = size.unwrap_or_default();
    let row = BORES.iter().find(|(name, _)| *name == size);
    let (size, bores) = row.ok_or_else(|| {
        let sizes: Vec<_> = BORES.iter().map(|(name, _)| *name).collect();
        let subject = format!("hole clearance fastener {:?}", request.fastener);
        wire_err(subject, format!("one of {}", sizes.join(", ")))
    })?;
    let fastener = HoleFastenerSpec {
        standard: STANDARD.into(),
        fastener_type: "Metric".into(),
        size: (*size).into(),
        fit,
    };
    Ok((fastener, bores[column] / 10.0))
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
