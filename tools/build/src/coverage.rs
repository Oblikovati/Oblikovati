// SPDX-License-Identifier: GPL-2.0-only

use crate::{cargo_tree::Metadata, process::BuildResult};
use serde::Deserialize;
use std::{collections::BTreeMap, path::Path};

#[derive(Deserialize)]
struct CoverageReport {
    data: Vec<CoverageUnit>,
}

#[derive(Deserialize)]
struct CoverageUnit {
    files: Vec<CoverageFile>,
}

#[derive(Deserialize)]
struct CoverageFile {
    filename: String,
    summary: CoverageSummary,
}

#[derive(Deserialize)]
struct CoverageSummary {
    lines: LineCount,
}

#[derive(Deserialize)]
struct LineCount {
    count: u64,
    covered: u64,
}

pub(crate) fn check_coverage(json: &str, workspace: &Metadata) -> BuildResult<()> {
    let report: CoverageReport =
        serde_json::from_str(json).map_err(|error| format!("coverage JSON: {error}"))?;
    let mut totals = BTreeMap::<String, (u64, u64)>::new();
    for file in report.data.iter().flat_map(|unit| &unit.files) {
        add_coverage(file, workspace, &mut totals);
    }
    for package in &workspace.packages {
        if package.name == "oblikovati-bdd" {
            continue;
        }
        let (covered, count) = totals.get(&package.name).copied().unwrap_or_default();
        if count == 0 || (covered as f64 / count as f64) <= 0.80 {
            return Err(format!(
                "{} line coverage {covered}/{count}: expected strictly greater than 80%",
                package.name
            ));
        }
        println!(
            "{} line coverage: {:.2}% ({covered}/{count})",
            package.name,
            100.0 * covered as f64 / count as f64
        );
    }
    Ok(())
}

fn add_coverage(
    file: &CoverageFile,
    workspace: &Metadata,
    totals: &mut BTreeMap<String, (u64, u64)>,
) {
    for package in &workspace.packages {
        let directory = package.manifest_path.parent().unwrap_or(Path::new("."));
        let path = Path::new(&file.filename);
        if !path.starts_with(directory) || path.starts_with(directory.join("tests")) {
            continue;
        }
        let total = totals.entry(package.name.clone()).or_default();
        total.0 += file.summary.lines.covered;
        total.1 += file.summary.lines.count;
    }
}
