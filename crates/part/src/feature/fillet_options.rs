// SPDX-License-Identifier: GPL-2.0-only
//! Extended v2 Fillet options (variable radius, continuity, corner setbacks, edge sets, advanced flags).
use super::work_geometry::DatumLength;
use crate::parameter::ParameterCollection;

type ResolvedSetback = (Vec<u8>, bool, Vec<f64>);
type ResolvedEdgeSet = (Vec<Vec<u8>>, f64);

/// Primary mode of a Part Modify Fillet feature.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum FilletMode {
    #[default]
    Constant,
    Variable,
    CornerSetback,
}

/// Cross-section continuity across filleted faces.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum FilletContinuity {
    #[default]
    Tangent,
    SmoothG2,
}

/// One constant-radius edge group inside a multi-set Fillet feature.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FilletEdgeSet {
    pub edges: Vec<Vec<u8>>,
    pub radius: DatumLength,
}

/// One `(position, radius)` station along a variable-radius fillet edge (`position` in `[0.0, 1.0]`).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FilletVariablePoint {
    pub position: f64,
    pub radius: DatumLength,
}

/// Corner setback configuration anchored at a shared vertex of 3+ filleted edges.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FilletCornerSetback {
    pub vertex: Vec<u8>,
    pub minimal: bool,
    pub distances: Vec<DatumLength>,
}

/// Advanced Properties flags persisted on a Fillet feature.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct FilletAdvancedOptions {
    pub roll_along_sharp_edges: bool,
    pub rolling_ball_where_possible: bool,
    pub preserve_all_features: bool,
    pub automatic_edge_chain: bool,
}

impl Default for FilletAdvancedOptions {
    fn default() -> Self {
        Self {
            roll_along_sharp_edges: false,
            rolling_ball_where_possible: true,
            preserve_all_features: true,
            automatic_edge_chain: false,
        }
    }
}

/// Optional v2 Fillet settings; omitted from JSON when equal to v1 defaults.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FilletOptions {
    #[serde(default)]
    pub mode: FilletMode,
    #[serde(default)]
    pub continuity: FilletContinuity,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conic_rho: Option<f64>,
    #[serde(default = "default_true")]
    pub smooth_radius_transition: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub edge_sets: Vec<FilletEdgeSet>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub variable_points: Vec<FilletVariablePoint>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub corner_setback: Option<FilletCornerSetback>,
    #[serde(default)]
    pub advanced: FilletAdvancedOptions,
}

fn default_true() -> bool {
    true
}

impl Default for FilletOptions {
    fn default() -> Self {
        Self {
            mode: FilletMode::Constant,
            continuity: FilletContinuity::Tangent,
            conic_rho: None,
            smooth_radius_transition: true,
            edge_sets: Vec::new(),
            variable_points: Vec::new(),
            corner_setback: None,
            advanced: FilletAdvancedOptions::default(),
        }
    }
}

/// Resolved numeric v2 Fillet payload ready for Martensite evaluation.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedFillet {
    pub radius: f64,
    pub mode: FilletMode,
    pub continuity: FilletContinuity,
    pub conic_rho: Option<f64>,
    pub smooth_radius_transition: bool,
    pub edge_sets: Vec<(Vec<Vec<u8>>, f64)>,
    pub variable_points: Vec<(f64, f64)>,
    pub corner_setback: Option<(Vec<u8>, bool, Vec<f64>)>,
    pub advanced: FilletAdvancedOptions,
}

impl FilletOptions {
    /// True when this options payload matches v1 constant-radius fillet defaults.
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// Collect all length sources referenced by v2 options (edge sets, variable stations, setbacks).
    pub fn lengths(&self) -> Vec<DatumLength> {
        let mut out = Vec::new();
        for set in &self.edge_sets {
            out.push(set.radius);
        }
        for pt in &self.variable_points {
            out.push(pt.radius);
        }
        if let Some(sb) = &self.corner_setback {
            out.extend(sb.distances.iter().copied());
        }
        out
    }

    fn validate_variable_and_setback(&self) -> Result<(), String> {
        for pt in &self.variable_points {
            if !pt.position.is_finite() || !(0.0..=1.0).contains(&pt.position) {
                return Err(format!(
                    "fillet variable position {}: expected value in [0.0, 1.0]",
                    pt.position
                ));
            }
            super::fillet::validate_radius_source(pt.radius, "fillet variable")?;
        }
        if let Some(sb) = &self.corner_setback {
            if sb.vertex.is_empty() {
                return Err("fillet corner setback: expected a vertex reference".into());
            }
            for &dist in &sb.distances {
                super::fillet::validate_radius_source(dist, "fillet setback")?;
            }
        }
        Ok(())
    }

    /// Validate source lengths and ranges without resolving parameters.
    pub fn validate(&self) -> Result<(), String> {
        self.validate_section()?;
        for set in &self.edge_sets {
            if set.edges.is_empty() {
                return Err("fillet edge set: expected at least one edge".into());
            }
            super::fillet::validate_radius_source(set.radius, "fillet set")?;
        }
        self.validate_variable_and_setback()
    }

    fn resolve_setback(
        &self,
        parameters: &ParameterCollection<u64>,
    ) -> Result<Option<ResolvedSetback>, String> {
        let Some(sb) = &self.corner_setback else {
            return Ok(None);
        };
        let dists = sb
            .distances
            .iter()
            .map(|&d| resolve_positive(d, parameters, "fillet setback"))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Some((sb.vertex.clone(), sb.minimal, dists)))
    }

    fn resolve_edge_sets(
        &self,
        parameters: &ParameterCollection<u64>,
    ) -> Result<Vec<ResolvedEdgeSet>, String> {
        self.edge_sets
            .iter()
            .map(|s| {
                Ok((
                    s.edges.clone(),
                    resolve_positive(s.radius, parameters, "fillet set")?,
                ))
            })
            .collect()
    }

    fn resolve_variable_points(
        &self,
        parameters: &ParameterCollection<u64>,
    ) -> Result<Vec<(f64, f64)>, String> {
        self.variable_points
            .iter()
            .map(|p| {
                Ok((
                    p.position,
                    resolve_positive(p.radius, parameters, "fillet variable")?,
                ))
            })
            .collect()
    }

    /// Resolve all numeric lengths against current parameters.
    pub fn resolve(
        &self,
        radius: f64,
        parameters: &ParameterCollection<u64>,
    ) -> Result<ResolvedFillet, String> {
        Ok(ResolvedFillet {
            radius,
            mode: self.mode,
            continuity: self.continuity,
            conic_rho: self.conic_rho,
            smooth_radius_transition: self.smooth_radius_transition,
            edge_sets: self.resolve_edge_sets(parameters)?,
            variable_points: self.resolve_variable_points(parameters)?,
            corner_setback: self.resolve_setback(parameters)?,
            advanced: self.advanced,
        })
    }

    fn validate_section(&self) -> Result<(), String> {
        let Some(rho) = self.conic_rho else {
            return Ok(());
        };
        if !rho.is_finite() || !(rho > 0.0 && rho < 1.0) {
            return Err(format!("fillet conic rho {rho}: expected 0 < rho < 1"));
        }
        if self.continuity == FilletContinuity::SmoothG2 {
            return Err("fillet: cannot combine SmoothG2 continuity with conic rho".into());
        }
        Ok(())
    }
}

fn resolve_positive(
    length: DatumLength,
    parameters: &ParameterCollection<u64>,
    label: &str,
) -> Result<f64, String> {
    let val = length.resolve(parameters).map_err(|e| e.to_string())?;
    if !val.is_finite() || val <= 0.0 {
        return Err(format!("{label} length {val}: expected positive length"));
    }
    Ok(val)
}
