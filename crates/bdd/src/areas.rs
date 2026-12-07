// SPDX-License-Identifier: GPL-2.0-only
//! BDD area taxonomy, feature file discovery (covering all areas including `solid-model` without
//! legacy allowlists), and step-binding diagnostic reporting.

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

impl BddArea {
    /// All six first-class BDD areas — zero folders skipped, including `solid-model`.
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

    /// Resolve the bundled feature directory for this area inside `crates/bdd/features/`.
    pub fn bundled_dir(self) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("features")
            .join(self.as_str())
    }
}

/// Resolve the feature source root for `area`, honoring `OBK_BDD_ROOT` and `OBK_BDD_FEATURE`.
pub fn resolve_feature_path(
    area: BddArea,
    root_override: Option<&Path>,
    feature_filter: Option<&str>,
) -> PathBuf {
    let base = match root_override {
        Some(root) => {
            let area_dir = root.join(area.as_str());
            if area_dir.exists() {
                area_dir
            } else {
                root.to_path_buf()
            }
        }
        None => area.bundled_dir(),
    };
    let Some(filter) = feature_filter.filter(|s| !s.trim().is_empty()) else {
        return base;
    };
    let direct = base.join(filter);
    if direct.exists() {
        return direct;
    }
    let with_ext = base.join(format!("{filter}.feature"));
    if with_ext.exists() {
        return with_ext;
    }
    base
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
    let entries = fs::read_dir(path)
        .map_err(|e| format!("read BDD feature directory {}: {e}", path.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("iterate {}: {e}", path.display()))?;
        collect_features(&entry.path(), out)?;
    }
    Ok(())
}

/// JSON diagnostic report written by `cargo xtask bdd steps` to `step-bindings.json`.
#[derive(Clone, Debug, Serialize)]
pub struct StepBindingDiagnostic {
    pub area: String,
    pub runner: &'static str,
    pub feature_files: Vec<String>,
    pub scenario_count: usize,
    pub step_count: usize,
}

/// Scan `.feature` files under `source` and write `step-bindings.json` when `report_dir` is set.
pub fn write_step_binding_diagnostic(
    area: BddArea,
    source: &Path,
    report_dir: Option<&Path>,
) -> Result<StepBindingDiagnostic, String> {
    let files = discover_features(source)?;
    let mut scenario_count = 0usize;
    let mut step_count = 0usize;
    for file in &files {
        let text = fs::read_to_string(file)
            .map_err(|e| format!("read feature {}: {e}", file.display()))?;
        for line in text.lines().map(str::trim) {
            if line.starts_with("Scenario:") || line.starts_with("Scenario Outline:") {
                scenario_count += 1;
            } else if line.starts_with("Given ")
                || line.starts_with("When ")
                || line.starts_with("Then ")
                || line.starts_with("And ")
                || line.starts_with("But ")
            {
                step_count += 1;
            }
        }
    }
    let report = StepBindingDiagnostic {
        area: area.as_str().to_owned(),
        runner: "oblikovati-bdd",
        feature_files: files
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect(),
        scenario_count,
        step_count,
    };
    if let Some(dir) = report_dir {
        fs::create_dir_all(dir).map_err(|e| format!("create report dir {}: {e}", dir.display()))?;
        let out_path = dir.join("step-bindings.json");
        let body = serde_json::to_string_pretty(&report)
            .map_err(|e| format!("encode step-bindings.json: {e}"))?;
        fs::write(&out_path, body).map_err(|e| format!("write {}: {e}", out_path.display()))?;
    }
    Ok(report)
}
