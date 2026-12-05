// SPDX-License-Identifier: GPL-2.0-only
//! BDD area selection and scenario discovery across `application`, `sketch`, and `solid-model`.

use std::path::{Path, PathBuf};

/// Top-level BDD scenario areas wired into `make gate` (never silently skipping `solid-model`).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum BddArea {
    Application,
    Sketch,
    SolidModel,
}

impl BddArea {
    pub const ALL: &'static [Self] = &[Self::Application, Self::Sketch, Self::SolidModel];

    pub fn slug(self) -> &'static str {
        match self {
            Self::Application => "application",
            Self::Sketch => "sketch",
            Self::SolidModel => "solid-model",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "application" => Ok(Self::Application),
            "sketch" => Ok(Self::Sketch),
            "solid-model" | "solid_model" | "part" => Ok(Self::SolidModel),
            other => Err(format!(
                "unknown OBK_BDD_AREA {other:?}; expected application, sketch, solid-model, or all"
            )),
        }
    }
}

/// Resolve active BDD areas from `OBK_BDD_AREA` (defaults to ALL three areas: application, sketch, solid-model).
pub fn selected_areas_from_env() -> Result<Vec<BddArea>, String> {
    let Ok(raw) = std::env::var("OBK_BDD_AREA") else {
        return Ok(BddArea::ALL.to_vec());
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("all") {
        return Ok(BddArea::ALL.to_vec());
    }
    trimmed
        .split(',')
        .filter(|s| !s.trim().is_empty())
        .map(BddArea::parse)
        .collect()
}

/// Discover all `.feature` scenario files for a `BddArea` under `root` (e.g. `test-utilities/`).
pub fn discover_area_features(root: &Path, area: BddArea) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let dir = root.join(area.slug());
    collect_features(&dir, &mut found);
    found.sort();
    found
}

fn collect_features(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_features(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("feature") {
            out.push(path);
        }
    }
}
