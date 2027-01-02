// SPDX-License-Identifier: GPL-2.0-only
//! Join the report folders of the jobs into one report with the format of a serial run.

use super::summary::{items, read_json, source_name};
use crate::process::BuildResult;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

const CLOSE_SUITES: &str = "</testsuites>";

/// Join the reports of `jobs` in `reports`. A job without a scenario has no report.
pub(super) fn join_job_reports(reports: &Path, jobs: &[PathBuf]) -> BuildResult<()> {
    // The plan of a run without a new scenario also needs the revision of its source.
    let revisions = read_all(jobs, "source-revision.json")?;
    if let Some(revision) = join_revisions(&revisions) {
        write_json(&reports.join("source-revision.json"), &revision)?;
    }
    let features = join_features(&read_all(jobs, "cucumber.json")?);
    if features.is_empty() {
        return Ok(());
    }
    write_json(&reports.join("cucumber.json"), &Value::Array(features))?;
    let suites = join_suites(jobs)?;
    write_text(&reports.join("junit.xml"), &suites)?;
    join_run_summaries(reports, jobs)?;
    jobs.iter()
        .try_for_each(|job| move_tree(&job.join("scenarios"), &reports.join("scenarios")))
}

fn read_all(jobs: &[PathBuf], name: &str) -> BuildResult<Vec<Value>> {
    let paths = jobs.iter().map(|job| job.join(name));
    paths
        .filter(|path| path.is_file())
        .map(|path| read_json(&path))
        .collect()
}

/// One entry for each feature, with its scenarios in the order of the source.
fn join_features(reports: &[Value]) -> Vec<Value> {
    let mut joined: BTreeMap<String, Value> = BTreeMap::new();
    for feature in reports.iter().filter_map(Value::as_array).flatten() {
        let name = source_name(feature["uri"].as_str().unwrap_or_default());
        match joined
            .get_mut(name)
            .and_then(|known| known["elements"].as_array_mut())
        {
            Some(elements) => elements.extend_from_slice(items(feature, "elements")),
            None => drop(joined.insert(name.to_owned(), feature.clone())),
        }
    }
    joined.into_values().map(in_source_order).collect()
}

/// The sort is stable, thus a background stays before its scenario.
fn in_source_order(mut feature: Value) -> Value {
    if let Some(elements) = feature["elements"].as_array_mut() {
        elements.sort_by_key(|element| element["line"].as_u64());
    }
    feature
}

fn join_suites(jobs: &[PathBuf]) -> BuildResult<String> {
    let mut joined = String::from("<?xml version=\"1.0\" encoding=\"utf-8\"?><testsuites>");
    for path in jobs
        .iter()
        .map(|job| job.join("junit.xml"))
        .filter(|path| path.is_file())
    {
        let text = fs::read_to_string(&path)
            .map_err(|cause| format!("read {}: {cause}", path.display()))?;
        joined += suites_of(&text)
            .ok_or_else(|| format!("{}: expected a <testsuites> document", path.display()))?;
    }
    Ok(joined + CLOSE_SUITES)
}

fn suites_of(text: &str) -> Option<&str> {
    let (_, open) = text.split_once("<testsuites")?;
    let (_, body) = open.split_once('>')?;
    body.rsplit_once(CLOSE_SUITES).map(|(suites, _)| suites)
}

fn join_run_summaries(reports: &Path, jobs: &[PathBuf]) -> BuildResult<()> {
    let mut joined: BTreeMap<String, Value> = BTreeMap::new();
    for job in jobs.iter().filter(|job| job.is_dir()) {
        for name in file_names(job)?
            .into_iter()
            .filter(|name| name.ends_with("-run-summary.json"))
        {
            let summary = read_json(&job.join(&name))?;
            match joined.get_mut(&name) {
                Some(known) => add_run_summary(known, &summary),
                None => drop(joined.insert(name, summary)),
            }
        }
    }
    joined
        .iter()
        .try_for_each(|(name, summary)| write_json(&reports.join(name), summary))
}

fn add_run_summary(known: &mut Value, other: &Value) {
    for field in [
        "passed_steps",
        "failed_steps",
        "skipped_steps",
        "parsing_errors",
    ] {
        let sum = [&*known, other].map(|one| one[field].as_u64().unwrap_or_default());
        known[field] = json!(sum[0] + sum[1]);
    }
    if let Some(entries) = known["provenance_entries"].as_array_mut() {
        entries.extend_from_slice(items(other, "provenance_entries"));
    }
}

fn join_revisions(revisions: &[Value]) -> Option<Value> {
    let mut joined = revisions.first()?.clone();
    let changed = revisions.iter().any(|one| one["source_changed"] != false);
    joined["source_changed"] = json!(changed);
    Some(joined)
}

/// Move the pictures of a job. Two jobs can write the same step picture: the first one stays, and
/// the other one stays in the folder of its job.
fn move_tree(from: &Path, to: &Path) -> BuildResult<()> {
    if !from.is_dir() {
        return Ok(());
    }
    fs::create_dir_all(to).map_err(|cause| format!("create {}: {cause}", to.display()))?;
    for name in file_names(from)? {
        let (source, target) = (from.join(&name), to.join(&name));
        if source.is_dir() {
            move_tree(&source, &target)?;
        } else if !target.exists() {
            fs::rename(&source, &target)
                .map_err(|cause| format!("move {}: {cause}", source.display()))?;
        }
    }
    Ok(())
}

fn file_names(folder: &Path) -> BuildResult<Vec<String>> {
    let refusal = |cause: std::io::Error| format!("read {}: {cause}", folder.display());
    let entries = fs::read_dir(folder).map_err(refusal)?;
    entries
        .map(|entry| entry.map(|found| found.file_name().to_string_lossy().into_owned()))
        .collect::<Result<_, _>>()
        .map_err(refusal)
}

fn write_json(path: &Path, value: &Value) -> BuildResult<()> {
    let text = serde_json::to_string_pretty(value)
        .map_err(|cause| format!("encode {}: {cause}", path.display()))?;
    write_text(path, &text)
}

fn write_text(path: &Path, text: &str) -> BuildResult<()> {
    fs::write(path, text).map_err(|cause| format!("write {}: {cause}", path.display()))
}

#[cfg(test)]
#[path = "job_reports_tests.rs"]
mod tests;
