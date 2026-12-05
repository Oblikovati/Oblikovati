// SPDX-License-Identifier: GPL-2.0-only
//! ISO 286 basic tolerance and fit band calculations for mechanical parameters.

use oblikovati_foundation::DomainError;
use serde::{Deserialize, Serialize};

/// Tolerance band attached to a dimensional parameter.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ToleranceSpec {
    pub upper_mm: f64,
    pub lower_mm: f64,
    pub fit_class: Option<String>,
}

/// ISO 286 hole/shaft fit lookup returning upper/lower deviations in mm.
pub fn resolve_iso_fit(nominal_mm: f64, fit_class: &str) -> Result<ToleranceSpec, DomainError> {
    if !nominal_mm.is_finite() || nominal_mm <= 0.0 || nominal_mm > 500.0 {
        return Err(DomainError::InvalidQuantity {
            operation: "iso_fit",
            detail: format!("nominal {nominal_mm} mm: expected (0, 500] mm"),
        });
    }
    let it = it_grade_mm(nominal_mm, fit_class)?;
    let (upper_mm, lower_mm) = match fit_class.trim() {
        "H7" | "H8" | "H9" => (it, 0.0),
        "g6" => (-0.009, -0.009 - it),
        "h6" | "h7" => (0.0, -it),
        "k6" => (0.002 + it, 0.002),
        "p6" => (0.018 + it, 0.018),
        other => {
            return Err(DomainError::InvalidUnit {
                unit: other.to_owned(),
                expected: "a supported ISO fit class (H7, H8, H9, g6, h6, h7, k6, p6)",
            });
        }
    };
    Ok(ToleranceSpec {
        upper_mm,
        lower_mm,
        fit_class: Some(fit_class.trim().to_owned()),
    })
}

fn it_grade_mm(nominal_mm: f64, fit_class: &str) -> Result<f64, DomainError> {
    let grade: u8 = fit_class
        .trim()
        .chars()
        .skip_while(|c| c.is_ascii_alphabetic())
        .collect::<String>()
        .parse()
        .map_err(|_| DomainError::InvalidUnit {
            unit: fit_class.to_owned(),
            expected: "ISO class with numeric IT grade (e.g. H7, g6)",
        })?;
    let i_um = 0.45 * nominal_mm.cbrt() + 0.001 * nominal_mm;
    let multiplier = match grade {
        6 => 10.0,
        7 => 16.0,
        8 => 25.0,
        9 => 40.0,
        _ => {
            return Err(DomainError::InvalidUnit {
                unit: fit_class.to_owned(),
                expected: "IT grade 6..=9",
            });
        }
    };
    Ok((i_um * multiplier) / 1000.0)
}
