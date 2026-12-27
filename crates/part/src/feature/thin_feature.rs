// SPDX-License-Identifier: GPL-2.0-only
//! Shared authored and resolved thin-feature wall specification for Extrude and Revolve (#4361).
use crate::feature::{FeatureReadKey, work_geometry::DatumLength};
use oblikovati_parameters::ParameterSheet;
use std::collections::BTreeSet;

/// Wall-offset direction for a Thin-Feature extrude or revolve (#4361).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThinFeatureDirection {
    /// Offset outward (closed) or to the left (open) by `+thickness`.
    #[default]
    OneSide,
    /// Offset inward (closed) or to the right (open) by `-thickness`.
    Reverse,
    /// Offset symmetrically by `[-thickness/2, +thickness/2]`.
    MidPlane,
    /// Offset independently on both sides by `[-thickness2, +thickness]`.
    TwoSides,
}

impl ThinFeatureDirection {
    /// Parse a wire direction keyword for thin features.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::thin_feature::ThinFeatureDirection;
    /// assert_eq!(
    ///     ThinFeatureDirection::parse("mid-plane").unwrap(),
    ///     ThinFeatureDirection::MidPlane
    /// );
    /// ```
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "" | "one-side" | "oneside" | "outside" => Ok(Self::OneSide),
            "reverse" | "inside" => Ok(Self::Reverse),
            "mid-plane" | "midplane" | "symmetric" => Ok(Self::MidPlane),
            "two-sides" | "twosides" => Ok(Self::TwoSides),
            other => Err(format!(
                "thinDirection {other:?}: expected one-side, reverse, mid-plane, or two-sides"
            )),
        }
    }
}

/// Authored thin-feature wall specification persisted on Extrude and Revolve recipes (#4361).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThinFeatureSpec {
    pub thickness: DatumLength,
    #[serde(default)]
    pub direction: ThinFeatureDirection,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thickness2: Option<DatumLength>,
}

/// Evaluated thin-feature wall thicknesses in document length units (cm).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResolvedThinFeature {
    pub thickness: f64,
    pub direction: ThinFeatureDirection,
    pub thickness2: Option<f64>,
}

impl ThinFeatureSpec {
    /// Validate authored scalar sources before storing on a feature definition.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::{
    ///     thin_feature::{ThinFeatureDirection, ThinFeatureSpec},
    ///     work_geometry::DatumLength,
    /// };
    /// let spec = ThinFeatureSpec {
    ///     thickness: DatumLength::Constant(0.2),
    ///     direction: ThinFeatureDirection::OneSide,
    ///     thickness2: None,
    /// };
    /// assert!(spec.validate_sources().is_ok());
    /// ```
    pub fn validate_sources(&self) -> Result<(), String> {
        validate_length_source(self.thickness, "thinThickness")?;
        if self.direction == ThinFeatureDirection::TwoSides {
            let second = self.thickness2.ok_or_else(|| {
                "thinThickness2: expected a positive length for two-sides thinDirection".to_string()
            })?;
            validate_length_source(second, "thinThickness2")?;
        } else if let Some(second) = self.thickness2 {
            validate_length_source(second, "thinThickness2")?;
        }
        Ok(())
    }

    /// Evaluate thin thicknesses against the current document parameter sheet.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_parameters::ParameterSheet;
    /// use oblikovati_part::feature::{
    ///     thin_feature::{ThinFeatureDirection, ThinFeatureSpec},
    ///     work_geometry::DatumLength,
    /// };
    /// let spec = ThinFeatureSpec {
    ///     thickness: DatumLength::Constant(0.2),
    ///     direction: ThinFeatureDirection::MidPlane,
    ///     thickness2: None,
    /// };
    /// let resolved = spec.resolve(&ParameterSheet::new(Default::default())).unwrap();
    /// assert_eq!(resolved.thickness, 0.2);
    /// ```
    pub fn resolve(&self, parameters: &ParameterSheet) -> Result<ResolvedThinFeature, String> {
        let thickness = resolve_positive(self.thickness, parameters, "thinThickness")?;
        let thickness2 = match self.direction {
            ThinFeatureDirection::TwoSides => {
                let raw = self.thickness2.ok_or_else(|| {
                    "thinThickness2: expected a positive length for two-sides thinDirection"
                        .to_string()
                })?;
                Some(resolve_positive(raw, parameters, "thinThickness2")?)
            }
            _ => None,
        };
        Ok(ResolvedThinFeature {
            thickness,
            direction: self.direction,
            thickness2,
        })
    }

    /// Parse optional thin-feature string fields using `parse_length` (#4361).
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::{
    ///     thin_feature::{ThinFeatureDirection, ThinFeatureSpec},
    ///     work_geometry::DatumLength,
    /// };
    /// let spec = ThinFeatureSpec::parse_fields("2 mm", "", "mid-plane", "", |_, _| {
    ///     Ok(DatumLength::Constant(0.2))
    /// })
    /// .unwrap()
    /// .unwrap();
    /// assert_eq!(spec.direction, ThinFeatureDirection::MidPlane);
    /// ```
    pub fn parse_fields<F>(
        thin_thickness: &str,
        wall_thickness: &str,
        thin_direction: &str,
        thin_thickness2: &str,
        parse_length: F,
    ) -> Result<Option<Self>, String>
    where
        F: FnMut(&str, &str) -> Result<DatumLength, String>,
    {
        let primary = primary_thin_str(thin_thickness, wall_thickness);
        if primary.is_empty() {
            return reject_orphan_thin_fields(thin_direction, thin_thickness2);
        }
        Self::build_parsed(primary, thin_direction, thin_thickness2, parse_length)
    }

    fn build_parsed<F>(
        primary: &str,
        thin_direction: &str,
        thin_thickness2: &str,
        mut parse_length: F,
    ) -> Result<Option<Self>, String>
    where
        F: FnMut(&str, &str) -> Result<DatumLength, String>,
    {
        let spec = Self {
            thickness: parse_length("thinThickness", primary)?,
            direction: ThinFeatureDirection::parse(thin_direction)?,
            thickness2: parse_optional_thin_length(thin_thickness2, &mut parse_length)?,
        };
        spec.validate_sources()?;
        Ok(Some(spec))
    }

    /// Parse optional thin-feature JSON fields, rejecting non-string, non-null values (#4361).
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::{
    ///     thin_feature::ThinFeatureSpec, work_geometry::DatumLength,
    /// };
    /// let err = ThinFeatureSpec::parse_json(&serde_json::json!({"thinThickness": 2.0}), |_, _| {
    ///     Ok(DatumLength::Constant(0.2))
    /// })
    /// .unwrap_err();
    /// assert!(err.contains("thinThickness") && err.contains("2.0"));
    /// ```
    pub fn parse_json<F>(v: &serde_json::Value, parse_length: F) -> Result<Option<Self>, String>
    where
        F: FnMut(&str, &str) -> Result<DatumLength, String>,
    {
        let raw_t = extract_primary_thin_str(v)?;
        let raw_dir = extract_optional_json_str(v, "thinDirection", "a direction string")?;
        let raw_t2 = extract_optional_json_str(v, "thinThickness2", "a length expression string")?;
        Self::parse_fields(raw_t, "", raw_dir, raw_t2, parse_length)
    }

    /// Collect parameter read dependencies referenced by this thin-feature spec.
    ///
    /// # Example
    /// ```ignore
    /// use std::collections::BTreeSet;
    /// use oblikovati_part::feature::{
    ///     thin_feature::{ThinFeatureDirection, ThinFeatureSpec},
    ///     work_geometry::DatumLength,
    /// };
    /// let spec = ThinFeatureSpec {
    ///     thickness: DatumLength::Parameter(7),
    ///     direction: ThinFeatureDirection::OneSide,
    ///     thickness2: None,
    /// };
    /// let mut keys = BTreeSet::new();
    /// spec.collect_reads(&mut keys);
    /// assert_eq!(keys.len(), 1);
    /// ```
    pub fn collect_reads(&self, keys: &mut BTreeSet<FeatureReadKey>) {
        if let DatumLength::Parameter(id) = self.thickness {
            keys.insert(FeatureReadKey::Parameter(id));
        }
        if let Some(DatumLength::Parameter(id)) = self.thickness2 {
            keys.insert(FeatureReadKey::Parameter(id));
        }
    }
}

impl ResolvedThinFeature {
    /// Signed offset bounds `(neg, pos)` with `neg <= 0 <= pos` and `pos - neg > 0`.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::thin_feature::{
    ///     ResolvedThinFeature, ThinFeatureDirection,
    /// };
    /// let thin = ResolvedThinFeature {
    ///     thickness: 0.4,
    ///     direction: ThinFeatureDirection::MidPlane,
    ///     thickness2: None,
    /// };
    /// assert_eq!(thin.signed_bounds().unwrap(), (-0.2, 0.2));
    /// ```
    pub fn signed_bounds(self) -> Result<(f64, f64), String> {
        let t = require_positive(self.thickness, "thinThickness")?;
        match self.direction {
            ThinFeatureDirection::OneSide => Ok((0.0, t)),
            ThinFeatureDirection::Reverse => Ok((-t, 0.0)),
            ThinFeatureDirection::MidPlane => Ok((-0.5 * t, 0.5 * t)),
            ThinFeatureDirection::TwoSides => {
                let raw = self.thickness2.ok_or_else(|| {
                    "thinThickness2: expected a positive length for two-sides thinDirection"
                        .to_string()
                })?;
                Ok((-require_positive(raw, "thinThickness2")?, t))
            }
        }
    }
}

fn require_positive(value: f64, label: &str) -> Result<f64, String> {
    if !value.is_finite() || value <= 0.0 {
        return Err(format!(
            "{label} {value:?}: expected a finite positive length"
        ));
    }
    Ok(value)
}

fn validate_length_source(source: DatumLength, label: &str) -> Result<(), String> {
    match source {
        DatumLength::Constant(v) if v.is_finite() && v > 0.0 => Ok(()),
        DatumLength::Constant(v) => {
            Err(format!("{label} {v:?}: expected a finite positive length"))
        }
        DatumLength::Parameter(0) => Err(format!("{label}: expected a nonzero parameter identity")),
        DatumLength::Parameter(_) => Ok(()),
    }
}

fn resolve_positive(
    source: DatumLength,
    parameters: &ParameterSheet,
    label: &str,
) -> Result<f64, String> {
    let value = source
        .resolve(parameters)
        .map_err(|cause| format!("{label}: {cause}"))?;
    require_positive(value, label)
}

fn primary_thin_str<'a>(thin_thickness: &'a str, wall_thickness: &'a str) -> &'a str {
    let t = thin_thickness.trim();
    if !t.is_empty() {
        return t;
    }
    wall_thickness.trim()
}

fn extract_primary_thin_str(v: &serde_json::Value) -> Result<&str, String> {
    let primary = extract_optional_json_str(v, "thinThickness", "a length expression string")?;
    if !primary.is_empty() {
        return Ok(primary);
    }
    extract_optional_json_str(v, "wallThickness", "a length expression string")
}

fn extract_optional_json_str<'a>(
    v: &'a serde_json::Value,
    key: &str,
    expected: &str,
) -> Result<&'a str, String> {
    match v.get(key) {
        None | Some(serde_json::Value::Null) => Ok(""),
        Some(serde_json::Value::String(s)) => Ok(s.trim()),
        Some(other) => Err(format!("{key} {other}: expected {expected}")),
    }
}

fn reject_orphan_thin_fields(
    thin_direction: &str,
    thin_thickness2: &str,
) -> Result<Option<ThinFeatureSpec>, String> {
    if !thin_direction.trim().is_empty() || !thin_thickness2.trim().is_empty() {
        return Err("thinDirection/thinThickness2: expected thinThickness to be specified".into());
    }
    Ok(None)
}

fn parse_optional_thin_length<F>(
    raw: &str,
    parse_length: &mut F,
) -> Result<Option<DatumLength>, String>
where
    F: FnMut(&str, &str) -> Result<DatumLength, String>,
{
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    parse_length("thinThickness2", trimmed).map(Some)
}
