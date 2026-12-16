// SPDX-License-Identifier: GPL-2.0-only
//! BDD area taxonomy, pinned `MCAD-Scenarios` feature discovery across all six areas
//! (including `solid-model` with zero legacy sketch allowlists), and step-binding diagnostics.

use crate::step_bindings::{StepBindingSummary, evaluate_step_bindings};
use serde::Serialize;
use std::{
    fs,
    path::{Path, PathBuf},
};

/// Canonical BDD feature area executed by `oblikovati-bdd` and `cargo xtask bdd`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BddArea {
    Application,
    Sketch,
    SolidModel,
    Assembly,
    Drawing,
    Sketch3d,
    AdvancedSurfacing,
}

/// One pinned `MCAD-Scenarios` `(feature_rel_path, scenario_name)` ported to pure black-box steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PortedScenario {
    pub feature_rel: &'static str,
    pub scenario_name: &'static str,
}

const PORTED_APPLICATION: &[PortedScenario] = &[PortedScenario {
    feature_rel: "body-properties/body-properties.feature",
    scenario_name: "Update unavailable physical properties for a solid body",
}];
const PORTED_SKETCH: &[PortedScenario] = &[PortedScenario {
    feature_rel: "degrees-of-freedom/scenario.feature",
    scenario_name: "degrees-of-freedom-01 Show indicators on a rectangle",
}];
const PORTED_SOLID_MODEL: &[PortedScenario] = &[PortedScenario {
    feature_rel: "projection-fixtures/projection-fixtures.feature",
    scenario_name: "solid-projection-fixture-01 Prepare a rectangular source",
}];
const PORTED_ASSEMBLY: &[PortedScenario] = &[PortedScenario {
    feature_rel: "assembly-document-basics/assembly-document-basics.feature",
    scenario_name: "Switch between open assembly documents with unique tab names",
}];
const PORTED_DRAWING: &[PortedScenario] = &[
    PortedScenario {
        feature_rel: "sheets/sheets.feature",
        scenario_name: "Add a sheet and activate the first sheet",
    },
    PortedScenario {
        feature_rel: "sheets/sheets.feature",
        scenario_name: "Inspect a sheet in the drawing browser",
    },
    PortedScenario {
        feature_rel: "auxiliary-view/auxiliary-view.feature",
        scenario_name: "Place an auxiliary view from a linear edge",
    },
    PortedScenario {
        feature_rel: "base-view/base-view.feature",
        scenario_name: "An unsaved source must be saved before placing a view",
    },
    PortedScenario {
        feature_rel: "baseline-dimension/baseline-dimension.feature",
        scenario_name: "Start baseline dimension geometry selection",
    },
    PortedScenario {
        feature_rel: "baseline-dimension-set/baseline-dimension-set.feature",
        scenario_name: "Select geometry and place a baseline dimension set",
    },
    PortedScenario {
        feature_rel: "break-out/break-out.feature",
        scenario_name: "Create the boundary sketch after starting Break Out",
    },
    PortedScenario {
        feature_rel: "break-view/break-view.feature",
        scenario_name: "Create a break in a projected view without propagating it",
    },
    PortedScenario {
        feature_rel: "crop-view/crop-view.feature",
        scenario_name: "Crop a view using a rectangle",
    },
    PortedScenario {
        feature_rel: "detail-view/detail-view.feature",
        scenario_name: "Define a circular detail and place it",
    },
    PortedScenario {
        feature_rel: "drawing-view-shared/drawing-view-shared.feature",
        scenario_name: "Reopen a placed drawing view for editing",
    },
    PortedScenario {
        feature_rel: "general-dimension/general-dimension.feature",
        scenario_name: "Start a general dimension",
    },
    PortedScenario {
        feature_rel: "general-table/general-table.feature",
        scenario_name: "Configure and place an empty table",
    },
    PortedScenario {
        feature_rel: "leader-text/leader-text.feature",
        scenario_name: "Place a note with an edge-attached leader",
    },
    PortedScenario {
        feature_rel: "ordinate-dimension/ordinate-dimension.feature",
        scenario_name: "Place ordinate dimensions from a view origin",
    },
    PortedScenario {
        feature_rel: "ordinate-dimension-set/ordinate-dimension-set.feature",
        scenario_name: "Place an ordinate set from an existing origin",
    },
    PortedScenario {
        feature_rel: "overlay-view/overlay-view.feature",
        scenario_name: "Open overlay settings for a placed view",
    },
    PortedScenario {
        feature_rel: "projected-view/projected-view.feature",
        scenario_name: "Place a projected view from the parent view menu",
    },
    PortedScenario {
        feature_rel: "section-view/section-view.feature",
        scenario_name: "Define a straight section line and open the section view form",
    },
    PortedScenario {
        feature_rel: "slice-view/slice-view.feature",
        scenario_name: "Inspect Slice before choosing its line geometry",
    },
    PortedScenario {
        feature_rel: "text-note/text-note.feature",
        scenario_name: "Start placing text on a sheet",
    },
];
const PORTED_SKETCH3D: &[PortedScenario] = &[PortedScenario {
    feature_rel: "smooth-g2/smooth-g2.feature",
    scenario_name: "Find Smooth (G2) in the 3D Sketch command search results",
}];
const PORTED_ADVANCED_SURFACING: &[PortedScenario] = &[
    PortedScenario {
        feature_rel: "subdiv-primitives/subdiv-primitives.feature",
        scenario_name: "subdiv-primitives-01 Subdiv Primitives primary behavior",
    },
    PortedScenario {
        feature_rel: "surface-from-subdiv/surface-from-subdiv.feature",
        scenario_name: "surface-from-subdiv-01 Convert to NURBS primary behavior",
    },
    PortedScenario {
        feature_rel: "freeform-curve-blend/freeform-curve-blend.feature",
        scenario_name: "freeform-curve-blend-01 Freeform Curve Blend primary behavior",
    },
];

impl BddArea {
    /// All seven first-class BDD areas — zero areas skipped, including `solid-model` and
    /// `advanced-surfacing`.
    pub const ALL: [Self; 7] = [
        Self::Application,
        Self::Sketch,
        Self::SolidModel,
        Self::Assembly,
        Self::Drawing,
        Self::Sketch3d,
        Self::AdvancedSurfacing,
    ];

    /// Parse an area slug (`application`, `sketch`, `solid-model`, `assembly`, `drawing`,
    /// `sketch3d`, or `advanced-surfacing`).
    ///
    /// # Example
    /// ```
    /// use oblikovati_bdd::BddArea;
    /// assert_eq!(BddArea::parse("advanced-surfacing").unwrap(), BddArea::AdvancedSurfacing);
    /// ```
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "application" => Ok(Self::Application),
            "sketch" => Ok(Self::Sketch),
            "solid-model" | "solid_model" | "part" => Ok(Self::SolidModel),
            "assembly" => Ok(Self::Assembly),
            "drawing" => Ok(Self::Drawing),
            "sketch3d" => Ok(Self::Sketch3d),
            "advanced-surfacing" | "advanced_surfacing" | "surfacing" => {
                Ok(Self::AdvancedSurfacing)
            }
            other => Err(format!(
                "unknown BDD area {other:?}: expected application, sketch, solid-model, assembly, drawing, sketch3d, or advanced-surfacing"
            )),
        }
    }

    /// Return the canonical CLI slug for this BDD area.
    ///
    /// # Example
    /// ```
    /// use oblikovati_bdd::BddArea;
    /// assert_eq!(BddArea::AdvancedSurfacing.as_str(), "advanced-surfacing");
    /// ```
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Application => "application",
            Self::Sketch => "sketch",
            Self::SolidModel => "solid-model",
            Self::Assembly => "assembly",
            Self::Drawing => "drawing",
            Self::Sketch3d => "sketch3d",
            Self::AdvancedSurfacing => "advanced-surfacing",
        }
    }

    /// Pinned `MCAD-Scenarios` scenarios currently ported to strict black-box `crates/bdd` (#4298).
    ///
    /// # Example
    /// ```
    /// use oblikovati_bdd::BddArea;
    /// assert!(!BddArea::Application.ported_scenarios().is_empty());
    /// ```
    pub const fn ported_scenarios(self) -> &'static [PortedScenario] {
        match self {
            Self::Application => PORTED_APPLICATION,
            Self::Sketch => PORTED_SKETCH,
            Self::SolidModel => PORTED_SOLID_MODEL,
            Self::Assembly => PORTED_ASSEMBLY,
            Self::Drawing => PORTED_DRAWING,
            Self::Sketch3d => PORTED_SKETCH3D,
            Self::AdvancedSurfacing => PORTED_ADVANCED_SURFACING,
        }
    }
}

/// Resolve the feature source directory for `area` inside the verified pinned `checkout_root`.
///
/// # Example
/// ```
/// use oblikovati_bdd::{BddArea, resolve_feature_path};
/// use std::path::Path;
/// let path = resolve_feature_path(Path::new("/tmp/missing"), BddArea::Sketch, None);
/// assert_eq!(path, Path::new("/tmp/missing/features/sketch"));
/// ```
pub fn resolve_feature_path(
    checkout_root: &Path,
    area: BddArea,
    feature_filter: Option<&str>,
) -> PathBuf {
    let base = resolve_area_base(checkout_root, area);
    let Some(filter) = feature_filter.filter(|s| !s.trim().is_empty()) else {
        return base;
    };
    resolve_filtered_target(&base, filter)
}

fn resolve_area_base(checkout_root: &Path, area: BddArea) -> PathBuf {
    let under_features = checkout_root.join("features").join(area.as_str());
    if under_features.exists() {
        return under_features;
    }
    let direct = checkout_root.join(area.as_str());
    if direct.exists() {
        return direct;
    }
    under_features
}

fn resolve_filtered_target(base: &Path, filter: &str) -> PathBuf {
    let direct = base.join(filter);
    if direct.exists() {
        return direct;
    }
    let with_ext = base.join(format!("{filter}.feature"));
    if with_ext.exists() {
        return with_ext;
    }
    base.to_path_buf()
}

/// Recursively discover all `.feature` files under `root` in deterministic sorted order.
///
/// # Example
/// ```no_run
/// use oblikovati_bdd::discover_features;
/// use std::path::Path;
/// let _files = discover_features(Path::new("features")).unwrap();
/// ```
pub fn discover_features(root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    collect_features(root, &mut files)?;
    files.sort();
    Ok(files)
}

fn collect_features(path: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    if path.is_file() {
        if path.extension().and_then(|e| e.to_str()) == Some("feature") {
            out.push(path.to_path_buf());
        }
        return Ok(());
    }
    if !path.is_dir() {
        return Err(format!(
            "BDD feature source {}: path does not exist",
            path.display()
        ));
    }
    collect_directory_features(path, out)
}

fn collect_directory_features(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    for entry in fs::read_dir(dir).map_err(|e| format!("read {}: {e}", dir.display()))? {
        let child = entry
            .map_err(|e| format!("iterate {}: {e}", dir.display()))?
            .path();
        collect_features(&child, out)?;
    }
    Ok(())
}

/// JSON diagnostic report written by `cargo xtask bdd steps` to `step-bindings.json`.
#[derive(Clone, Debug, Serialize)]
pub struct StepBindingDiagnostic {
    pub area: String,
    pub runner: &'static str,
    pub pinned_checkout: String,
    pub feature_files: Vec<String>,
    pub scenario_count: usize,
    pub step_count: usize,
    pub bound_steps: usize,
    pub unbound_steps: usize,
    pub ambiguous_steps: usize,
    pub sample_unbound_steps: Vec<String>,
}

/// Scan `.feature` files under `source`, verify step bindings against `BddWorld`, and write
/// `step-bindings.json` when `report_dir` is set.
///
/// # Example
/// ```no_run
/// use oblikovati_bdd::{BddArea, areas::write_step_binding_diagnostic};
/// use std::path::Path;
/// let _diag = write_step_binding_diagnostic(
///     BddArea::Sketch,
///     Path::new("snapshot"),
///     Path::new("snapshot/features/sketch"),
///     None,
/// )
/// .unwrap();
/// ```
pub fn write_step_binding_diagnostic(
    area: BddArea,
    checkout_root: &Path,
    source: &Path,
    report_dir: Option<&Path>,
) -> Result<StepBindingDiagnostic, String> {
    let files = discover_features(source)?;
    let summary = evaluate_step_bindings(&files)?;
    let report = build_diagnostic(area, checkout_root, &files, summary);
    if let Some(dir) = report_dir {
        persist_diagnostic_report(dir, &report)?;
    }
    Ok(report)
}

fn stringify_paths(files: &[PathBuf]) -> Vec<String> {
    files
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect()
}

fn build_diagnostic(
    area: BddArea,
    checkout_root: &Path,
    files: &[PathBuf],
    summary: StepBindingSummary,
) -> StepBindingDiagnostic {
    StepBindingDiagnostic {
        area: area.as_str().to_owned(),
        runner: "oblikovati-bdd",
        pinned_checkout: checkout_root.to_string_lossy().into_owned(),
        feature_files: stringify_paths(files),
        scenario_count: summary.scenario_count,
        step_count: summary.step_count,
        bound_steps: summary.bound_steps,
        unbound_steps: summary.unbound_steps,
        ambiguous_steps: summary.ambiguous_steps,
        sample_unbound_steps: summary.sample_unbound_steps,
    }
}

fn persist_diagnostic_report(dir: &Path, report: &StepBindingDiagnostic) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| format!("create report dir {}: {e}", dir.display()))?;
    let out_path = dir.join("step-bindings.json");
    let body = serde_json::to_string_pretty(report)
        .map_err(|e| format!("encode step-bindings.json: {e}"))?;
    fs::write(&out_path, body).map_err(|e| format!("write {}: {e}", out_path.display()))
}
