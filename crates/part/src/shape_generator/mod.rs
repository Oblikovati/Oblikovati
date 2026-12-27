// SPDX-License-Identifier: GPL-2.0-only
//! Shape Generator study domain model (#3918).
mod editor;
pub mod solver;
pub mod types;

pub(crate) use editor::COMMAND;
#[cfg(test)]
pub use solver::{evaluate_readiness, render_html_report, run_study, write_ascii_stl};
pub use types::*;

use serde::{Deserialize, Serialize};

/// Persisted Shape Generator study attached to a part document.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShapeGeneratorStudy {
    #[serde(default = "default_study_name")]
    pub name: String,
    #[serde(default)]
    pub settings: ShapeGeneratorSettings,
    #[serde(default)]
    pub mesh_settings: ShapeGeneratorMeshSettings,
    #[serde(default)]
    pub preserve_regions: Vec<PreserveRegionEntry>,
    #[serde(default)]
    pub symmetry_planes: Vec<SymmetryPlaneEntry>,
    #[serde(default)]
    pub constraints: Vec<StudyConstraint>,
    #[serde(default)]
    pub loads: Vec<StudyLoad>,
    #[serde(default)]
    pub result: Option<ShapeGeneratorResult>,
    #[serde(default = "default_next_id")]
    pub next_id: u64,
}

fn default_study_name() -> String {
    "Shape Generator Study 1".into()
}

fn default_next_id() -> u64 {
    1
}

impl Default for ShapeGeneratorStudy {
    fn default() -> Self {
        Self {
            name: default_study_name(),
            settings: ShapeGeneratorSettings::default(),
            mesh_settings: ShapeGeneratorMeshSettings::default(),
            preserve_regions: Vec::new(),
            symmetry_planes: Vec::new(),
            constraints: Vec::new(),
            loads: Vec::new(),
            result: None,
            next_id: 1,
        }
    }
}

impl ShapeGeneratorStudy {
    /// Allocate the next monotonic study item id.
    pub fn allocate_id(&mut self) -> u64 {
        let id = self.next_id.max(1);
        self.next_id = id.saturating_add(1);
        id
    }

    /// Generate the next sequential name with a given prefix, e.g. `Force:1`, `Force:2`.
    pub fn next_numbered_name(&self, prefix: &str) -> String {
        let mut index = 1usize;
        loop {
            let candidate = format!("{prefix}:{index}");
            let used = self.constraints.iter().any(|c| c.name == candidate)
                || self.loads.iter().any(|l| l.name == candidate)
                || self.preserve_regions.iter().any(|r| r.name == candidate)
                || self.symmetry_planes.iter().any(|s| s.name == candidate);
            if !used {
                return candidate;
            }
            index += 1;
        }
    }

    /// Validate persisted study invariants before saving or restoring.
    pub fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("shape generator study name is empty: expected a non-empty title".into());
        }
        if !self.settings.target_reduction_percent.is_finite()
            || !self.settings.target_mass_kg.is_finite()
            || !self.settings.minimum_member_size_mm.is_finite()
        {
            return Err("shape generator settings contain non-finite values".into());
        }
        if !self.mesh_settings.average_element_size.is_finite()
            || self.mesh_settings.average_element_size <= 0.0
            || !self.mesh_settings.minimum_element_size.is_finite()
            || self.mesh_settings.minimum_element_size <= 0.0
            || !self.mesh_settings.grading_factor.is_finite()
            || self.mesh_settings.grading_factor <= 0.0
            || !self.mesh_settings.maximum_turn_angle_deg.is_finite()
            || self.mesh_settings.maximum_turn_angle_deg <= 0.0
        {
            return Err("shape generator mesh settings must be finite and positive".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod editor_tests;
#[cfg(test)]
mod tests;
