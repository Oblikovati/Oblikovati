// SPDX-License-Identifier: GPL-2.0-only
//! BDD area taxonomy, pinned `MCAD-Scenarios` feature discovery across all six areas
//! (including `solid-model` with zero legacy sketch allowlists), and step-binding diagnostics.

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
}

/// One pinned `MCAD-Scenarios` `(feature_rel_path, scenario_name)` ported to pure black-box steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PortedScenario {
    pub feature_rel: &'static str,
    pub scenario_name: &'static str,
}

impl BddArea {
    /// All six first-class BDD areas — zero areas skipped, including `solid-model`.
    pub const ALL: [Self; 6] = [
        Self::Application,
        Self::Sketch,
        Self::SolidModel,
        Self::Assembly,
        Self::Drawing,
        Self::Sketch3d,
    ];

    /// Parse an area slug (`application`, `sketch`, `solid-model`, `assembly`, `drawing`, `sketch3d`).
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "application" => Ok(Self::Application),
            "sketch" => Ok(Self::Sketch),
            "solid-model" | "solid_model" | "part" => Ok(Self::SolidModel),
            "assembly" => Ok(Self::Assembly),
            "drawing" => Ok(Self::Drawing),
            "sketch3d" => Ok(Self::Sketch3d),
            other => Err(format!(
                "unknown BDD area {other:?}: expected application, sketch, solid-model, assembly, drawing, or sketch3d"
            )),
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Application => "application",
            Self::Sketch => "sketch",
            Self::SolidModel => "solid-model",
            Self::Assembly => "assembly",
            Self::Drawing => "drawing",
            Self::Sketch3d => "sketch3d",
        }
    }

    /// Pinned `MCAD-Scenarios` scenarios currently ported to strict black-box `crates/bdd` (#4298).
    pub const fn ported_scenarios(self) -> &'static [PortedScenario] {
        match self {
            Self::Application => &[PortedScenario {
                feature_rel: "body-properties/body-properties.feature",
                scenario_name: "Update unavailable physical properties for a solid body",
            }],
            Self::Sketch => &[PortedScenario {
                feature_rel: "degrees-of-freedom/scenario.feature",
                scenario_name: "degrees-of-freedom-01 Show indicators on a rectangle",
            }],
            Self::SolidModel => &[PortedScenario {
                feature_rel: "projection-fixtures/projection-fixtures.feature",
                scenario_name: "solid-projection-fixture-01 Prepare a rectangular source",
            }],
            Self::Assembly => &[
                PortedScenario {
                    feature_rel: "assembly-document-basics/assembly-document-basics.feature",
                    scenario_name: "Switch between open assembly documents with unique tab names",
                },
                PortedScenario {
                    feature_rel: "assembly-document-creation/assembly-document-creation.feature",
                    scenario_name: "Create a metric assembly from the standard template",
                },
                PortedScenario {
                    feature_rel: "assembly-document-loading/assembly-document-loading.feature",
                    scenario_name: "Inspect and toggle express loading options for an assembly",
                },
                PortedScenario {
                    feature_rel: "assembly-document-saving/assembly-document-saving.feature",
                    scenario_name: "Inspect and cancel the first save of an assembly",
                },
                PortedScenario {
                    feature_rel: "assembly-browser-tree/assembly-browser-tree.feature",
                    scenario_name: "Toggle a browser branch without changing the model view",
                },
                PortedScenario {
                    feature_rel: "assembly-root-context-menu/assembly-root-context-menu.feature",
                    scenario_name: "Open and dismiss the assembly root context menu",
                },
                PortedScenario {
                    feature_rel: "assembly-component-placement/assembly-component-placement.feature",
                    scenario_name: "Place one component and cancel the next placement",
                },
                PortedScenario {
                    feature_rel: "assembly-free-move/assembly-free-move.feature",
                    scenario_name: "Start Free Move with its shortcut and exit without moving",
                },
                PortedScenario {
                    feature_rel: "assembly-finish/assembly-finish.feature",
                    scenario_name: "Open and cancel the Finish properties panel",
                },
                PortedScenario {
                    feature_rel: "common-occurrence-context-menu/common-occurrence-context-menu.feature",
                    scenario_name: "Toggle a checked occurrence command and restore it",
                },
                PortedScenario {
                    feature_rel: "occurrence-browser-tree/occurrence-browser-tree.feature",
                    scenario_name: "Toggle the occurrence browser branch",
                },
                PortedScenario {
                    feature_rel: "occurrence-enabled/occurrence-enabled.feature",
                    scenario_name: "Toggle occurrence enabled state from the browser context menu",
                },
                PortedScenario {
                    feature_rel: "occurrence-grounding/occurrence-grounding.feature",
                    scenario_name: "Toggle grounding from the occurrence context menu",
                },
                PortedScenario {
                    feature_rel: "occurrence-selection/occurrence-selection.feature",
                    scenario_name: "Pick a component occurrence in the viewport",
                },
                PortedScenario {
                    feature_rel: "occurrence-suppression/occurrence-suppression.feature",
                    scenario_name: "Suppress one of two overlapping occurrences and restore it",
                },
                PortedScenario {
                    feature_rel: "occurrence-visibility/occurrence-visibility.feature",
                    scenario_name: "Toggle occurrence visibility from the browser context menu",
                },
                PortedScenario {
                    feature_rel: "assembly-component-copy/assembly-component-copy.feature",
                    scenario_name: "Select a component for copying",
                },
                PortedScenario {
                    feature_rel: "assembly-component-mirror/assembly-component-mirror.feature",
                    scenario_name: "Select a component and an origin mirror plane",
                },
                PortedScenario {
                    feature_rel: "assembly-component-pattern/assembly-component-pattern.feature",
                    scenario_name: "Create a one-direction rectangular component pattern",
                },
                PortedScenario {
                    feature_rel: "assembly-bill-of-materials/assembly-bill-of-materials.feature",
                    scenario_name: "Inspect Model Data for an assembly",
                },
                PortedScenario {
                    feature_rel: "assembly-simplify/assembly-simplify.feature",
                    scenario_name: "Simplify requires the assembly to be saved",
                },
                PortedScenario {
                    feature_rel: "assembly-in-place-component/assembly-in-place-component.feature",
                    scenario_name: "Inspect the in-place component dialog and BOM structures",
                },
                PortedScenario {
                    feature_rel: "assembly-joint-dialog/assembly-joint-dialog.feature",
                    scenario_name: "Open and cancel Joint before choosing a second origin",
                },
                PortedScenario {
                    feature_rel: "assembly-constraint-dialog/assembly-constraint-dialog.feature",
                    scenario_name: "Open and cancel constraint setup without geometry",
                },
                PortedScenario {
                    feature_rel: "assembly-constraint-set/assembly-constraint-set.feature",
                    scenario_name: "Keep requesting the first Constraint Set reference after the captured face and occurrence clicks",
                },
                PortedScenario {
                    feature_rel: "common-relationship-conflict/common-relationship-conflict.feature",
                    scenario_name: "Return to placement to edit a conflicting relationship",
                },
                PortedScenario {
                    feature_rel: "common-relationship-drive/common-relationship-drive.feature",
                    scenario_name: "Inspect and cancel the shared Drive window",
                },
                PortedScenario {
                    feature_rel: "common-relationship-edit/common-relationship-edit.feature",
                    scenario_name: "Cancel a joint edit after a visible component preview",
                },
                PortedScenario {
                    feature_rel: "common-relationship-other-half/common-relationship-other-half.feature",
                    scenario_name: "Navigate from a relationship to an occurrence entry",
                },
                PortedScenario {
                    feature_rel: "common-relationship-placement/common-relationship-placement.feature",
                    scenario_name: "Open and cancel placement before selecting geometry",
                },
                PortedScenario {
                    feature_rel: "common-relationship-suppression/common-relationship-suppression.feature",
                    scenario_name: "Restore a suppressed relationship from its editor",
                },
                PortedScenario {
                    feature_rel: "common-relationship-visibility/common-relationship-visibility.feature",
                    scenario_name: "Toggle a relationship glyph from the browser",
                },
            ],
            Self::Drawing => &[
                PortedScenario {
                    feature_rel: "sheets/sheets.feature",
                    scenario_name: "Add a sheet and activate the first sheet",
                },
                PortedScenario {
                    feature_rel: "base-view/base-view.feature",
                    scenario_name: "Place a base view with a projected view",
                },
                PortedScenario {
                    feature_rel: "projected-view/projected-view.feature",
                    scenario_name: "Place a projected view from the parent view menu",
                },
                PortedScenario {
                    feature_rel: "drawing-view-shared/drawing-view-shared.feature",
                    scenario_name: "Reopen a placed drawing view for editing",
                },
                PortedScenario {
                    feature_rel: "slice-view/slice-view.feature",
                    scenario_name: "Inspect Slice before choosing its line geometry",
                },
                PortedScenario {
                    feature_rel: "section-view/section-view.feature",
                    scenario_name: "Define a straight section line and open the section view form",
                },
                PortedScenario {
                    feature_rel: "detail-view/detail-view.feature",
                    scenario_name: "Define a circular detail and place it",
                },
                PortedScenario {
                    feature_rel: "auxiliary-view/auxiliary-view.feature",
                    scenario_name: "Place an auxiliary view from a linear edge",
                },
                PortedScenario {
                    feature_rel: "break-view/break-view.feature",
                    scenario_name: "Create a break in a projected view without propagating it",
                },
                PortedScenario {
                    feature_rel: "break-out/break-out.feature",
                    scenario_name: "Create the boundary sketch after starting Break Out",
                },
                PortedScenario {
                    feature_rel: "crop-view/crop-view.feature",
                    scenario_name: "Crop a view using a rectangle",
                },
                PortedScenario {
                    feature_rel: "overlay-view/overlay-view.feature",
                    scenario_name: "Open overlay settings for a placed view",
                },
                PortedScenario {
                    feature_rel: "general-dimension/general-dimension.feature",
                    scenario_name: "Start a general dimension",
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
                    feature_rel: "ordinate-dimension/ordinate-dimension.feature",
                    scenario_name: "Place ordinate dimensions from a view origin",
                },
                PortedScenario {
                    feature_rel: "ordinate-dimension-set/ordinate-dimension-set.feature",
                    scenario_name: "Place an ordinate set from an existing origin",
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
                    feature_rel: "text-note/text-note.feature",
                    scenario_name: "Start placing text on a sheet",
                },
            ],
            Self::Sketch3d => &[PortedScenario {
                feature_rel: "smooth-g2/smooth-g2.feature",
                scenario_name: "Find Smooth (G2) in the 3D Sketch command search results",
            }],
        }
    }
}

/// Resolve the feature source directory for `area` inside the verified pinned `checkout_root`.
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
    checkout_root.to_path_buf()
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
    for entry in fs::read_dir(path).map_err(|e| format!("read {}: {e}", path.display()))? {
        let child = entry
            .map_err(|e| format!("iterate {}: {e}", path.display()))?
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
}

/// Scan `.feature` files under `source` and write `step-bindings.json` when `report_dir` is set.
pub fn write_step_binding_diagnostic(
    area: BddArea,
    checkout_root: &Path,
    source: &Path,
    report_dir: Option<&Path>,
) -> Result<StepBindingDiagnostic, String> {
    let files = discover_features(source)?;
    let (scenario_count, step_count) = count_scenarios_and_steps(&files)?;
    let report = build_diagnostic(area, checkout_root, &files, scenario_count, step_count);
    if let Some(dir) = report_dir {
        persist_diagnostic_report(dir, &report)?;
    }
    Ok(report)
}

fn build_diagnostic(
    area: BddArea,
    checkout_root: &Path,
    files: &[PathBuf],
    scenario_count: usize,
    step_count: usize,
) -> StepBindingDiagnostic {
    StepBindingDiagnostic {
        area: area.as_str().to_owned(),
        runner: "oblikovati-bdd",
        pinned_checkout: checkout_root.to_string_lossy().into_owned(),
        feature_files: files
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect(),
        scenario_count,
        step_count,
    }
}

fn count_scenarios_and_steps(files: &[PathBuf]) -> Result<(usize, usize), String> {
    let mut scenarios = 0usize;
    let mut steps = 0usize;
    for file in files {
        let text = fs::read_to_string(file)
            .map_err(|e| format!("read feature {}: {e}", file.display()))?;
        for line in text.lines().map(str::trim) {
            if line.starts_with("Scenario:") || line.starts_with("Scenario Outline:") {
                scenarios += 1;
            } else if is_gherkin_step(line) {
                steps += 1;
            }
        }
    }
    Ok((scenarios, steps))
}

fn is_gherkin_step(line: &str) -> bool {
    line.starts_with("Given ")
        || line.starts_with("When ")
        || line.starts_with("Then ")
        || line.starts_with("And ")
        || line.starts_with("But ")
}

fn persist_diagnostic_report(dir: &Path, report: &StepBindingDiagnostic) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| format!("create report dir {}: {e}", dir.display()))?;
    let out_path = dir.join("step-bindings.json");
    let body = serde_json::to_string_pretty(report)
        .map_err(|e| format!("encode step-bindings.json: {e}"))?;
    fs::write(&out_path, body).map_err(|e| format!("write {}: {e}", out_path.display()))
}
