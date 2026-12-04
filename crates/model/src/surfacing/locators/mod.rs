// SPDX-License-Identifier: GPL-2.0-only
//! Precision locators, deviation combs, parallel section slicing, and persistent
//! measurement registry for Class-A NURBS surfacing (Milestone M49 P3, #4256).

mod closest_point;
pub mod deviation;
pub mod measurements;
mod registry;

#[cfg(test)]
mod tests;

pub use deviation::{
    DeviationNeedle, DeviationReport, closest_point_on_curve, closest_point_on_surface,
    measure_curve_to_curve_deviation, measure_curve_to_surface_deviation,
    measure_surface_to_surface_deviation,
};
pub use measurements::{
    CurveRadiusMeasurement, LocatorDefinition, LocatorEntry, LocatorGeometryContext, LocatorKind,
    LocatorRegistry, LocatorValue, MinMaxDistanceMeasurement, SectionCurveSample,
    SectionSliceConfig, SurfaceSectionSlice, measure_curve_radius_at,
    measure_min_max_surface_distance, measure_point_to_point, measure_three_point_angle_deg,
    sample_surface_section_curves, sample_surface_section_curves_with_samples,
};

use std::fmt;

/// Error returned by M49 P3 surfacing deviation, measurement, and locator operations.
#[derive(Clone, Debug, PartialEq)]
pub enum LocatorError {
    InvalidInput(String),
    MissingGeometry(String),
    NotFound(String),
    DegenerateGeometry(String),
    EvaluationFailed(String),
}

impl fmt::Display for LocatorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput(msg) => write!(f, "invalid locator input: {msg}"),
            Self::MissingGeometry(msg) => write!(f, "missing referenced geometry: {msg}"),
            Self::NotFound(msg) => write!(f, "locator not found: {msg}"),
            Self::DegenerateGeometry(msg) => write!(f, "degenerate locator geometry: {msg}"),
            Self::EvaluationFailed(msg) => write!(f, "locator evaluation failed: {msg}"),
        }
    }
}

impl std::error::Error for LocatorError {}

pub(crate) fn validate_finite_point(p: [f64; 3], label: &str) -> Result<(), LocatorError> {
    if p.iter().any(|c| !c.is_finite()) {
        return Err(LocatorError::InvalidInput(format!(
            "{label} must have finite coordinates, got {p:?}"
        )));
    }
    Ok(())
}
