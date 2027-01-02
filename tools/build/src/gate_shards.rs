// SPDX-License-Identifier: GPL-2.0-only
//! Sharded CI gate execution and LCOV coverage merging.

use crate::{
    cargo_tree::inventory,
    coverage::has_bdd_package,
    dependencies, nextest,
    process::{BuildResult, Runner},
    quality, slice_audit,
    tree::write_text,
};
use serde::Serialize;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

#[derive(Serialize)]
struct MergedReport {
    data: Vec<MergedUnit>,
}

#[derive(Serialize)]
struct MergedUnit {
    files: Vec<MergedFile>,
}

#[derive(Serialize)]
struct MergedFile {
    filename: String,
    summary: MergedSummary,
}

#[derive(Serialize)]
struct MergedSummary {
    lines: MergedLines,
}

#[derive(Serialize)]
struct MergedLines {
    count: u64,
    covered: u64,
}

pub(crate) fn gate_shard(root: &Path, runner: &dyn Runner, output: &Path) -> BuildResult<()> {
    dependencies::check_pins(root)?;
    let workspaces = inventory(root, runner)?;
    quality::check_display_env(&workspaces)?;
    quality::gate_tool_versions(root, runner)?;
    ensure_output_parent(output)?;
    for (index, workspace) in workspaces.iter().enumerate() {
        let target = shard_output_path(output, index, workspaces.len());
        write_text(&target, "")?;
        let bdd = has_bdd_package(workspace);
        nextest::run_gate_coverage_lcov(runner, &workspace.workspace_root, &target, bdd)?;
    }
    Ok(())
}

fn ensure_output_parent(output: &Path) -> BuildResult<()> {
    if let Some(parent) = output.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|error| format!("create {}: {error}", parent.display()))?;
    }
    Ok(())
}

fn shard_output_path(output: &Path, index: usize, total: usize) -> PathBuf {
    if total == 1 {
        return output.to_path_buf();
    }
    let stem = output
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("shard");
    output.with_file_name(format!("{stem}-{index}.lcov"))
}

/// Run a sharded Stage-3 `oblikovati-bdd` suite with pinned scenarios enforced.
pub(crate) fn gate_bdd_shard(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    dependencies::check_pins(root)?;
    let workspaces = inventory(root, runner)?;
    quality::check_display_env(&workspaces)?;
    for workspace in &workspaces {
        if has_bdd_package(workspace) {
            nextest::run_bdd_shard(runner, &workspace.workspace_root)?;
        }
    }
    Ok(())
}

pub(crate) fn gate_merge(root: &Path, runner: &dyn Runner, shards_dir: &Path) -> BuildResult<()> {
    dependencies::check_pins(root)?;
    let workspaces = inventory(root, runner)?;
    quality::gate_tool_versions(root, runner)?;
    let mut failures = Vec::new();
    record_global_gate_checks(root, runner, &mut failures);
    let merged_json = merge_lcov_dir(shards_dir);
    for (index, workspace) in workspaces.iter().enumerate() {
        record_workspace_gate_checks(root, runner, workspace, index, &merged_json, &mut failures);
    }
    let repo_checks = quality::gate_repository_checks(root, runner);
    quality::record_gate_failure(&mut failures, "Repository checks", repo_checks);
    finish_gate_merge(workspaces.len(), &failures)
}

fn record_global_gate_checks(root: &Path, runner: &dyn Runner, failures: &mut Vec<String>) {
    quality::record_gate_failure(failures, "Archguard", quality::gate_archguard(root, runner));
    quality::record_gate_failure(failures, "Slice audit", slice_audit::run(root, runner));
    quality::record_gate_failure(
        failures,
        "BDD ledger",
        quality::gate_behavior_ledger(root, runner),
    );
}

fn record_workspace_gate_checks(
    root: &Path,
    runner: &dyn Runner,
    workspace: &crate::cargo_tree::Metadata,
    index: usize,
    merged_json: &BuildResult<String>,
    failures: &mut Vec<String>,
) {
    let dir = &workspace.workspace_root;
    let lint = quality::workspace_command(runner, dir, "lint");
    quality::record_gate_failure(failures, &format!("Lint {}", dir.display()), lint);
    let docs = quality::doctests(runner, dir);
    quality::record_gate_failure(failures, &format!("Doctests {}", dir.display()), docs);
    let cov = check_workspace_coverage(root, workspace, index, merged_json);
    quality::record_gate_failure(failures, &format!("Coverage {}", dir.display()), cov);
}

fn check_workspace_coverage(
    root: &Path,
    workspace: &crate::cargo_tree::Metadata,
    index: usize,
    merged_json: &BuildResult<String>,
) -> BuildResult<()> {
    let json = merged_json.as_ref().map_err(Clone::clone)?;
    let report = root.join(format!("target/quality/coverage-{index}.json"));
    write_text(&report, json)?;
    quality::check_coverage(json, workspace)
}

fn finish_gate_merge(workspace_count: usize, failures: &[String]) -> BuildResult<()> {
    if !failures.is_empty() {
        return Err(format!("Gate failed in: {}", failures.join(", ")));
    }
    println!("Merged gate passed for {workspace_count} discovered Cargo workspace(s).");
    Ok(())
}

pub(crate) fn merge_lcov_dir(shards_dir: &Path) -> BuildResult<String> {
    let mut files = Vec::new();
    collect_lcov_files(shards_dir, &mut files)?;
    files.sort();
    if files.is_empty() {
        return Err(format!(
            "coverage merge {}: expected at least one .lcov shard file",
            shards_dir.display()
        ));
    }
    let mut per_file: BTreeMap<String, BTreeMap<u64, u64>> = BTreeMap::new();
    for path in &files {
        let content = fs::read_to_string(path)
            .map_err(|error| format!("read {}: {error}", path.display()))?;
        parse_lcov_into(&content, &mut per_file)?;
    }
    serialize_merged_lcov(per_file)
}

fn serialize_merged_lcov(per_file: BTreeMap<String, BTreeMap<u64, u64>>) -> BuildResult<String> {
    let files = per_file
        .into_iter()
        .map(|(filename, lines)| {
            let count = lines.len() as u64;
            let covered = lines.values().filter(|&&hits| hits > 0).count() as u64;
            let summary = MergedSummary {
                lines: MergedLines { count, covered },
            };
            MergedFile { filename, summary }
        })
        .collect();
    let report = MergedReport {
        data: vec![MergedUnit { files }],
    };
    serde_json::to_string_pretty(&report)
        .map_err(|error| format!("serialize coverage JSON: {error}"))
}

fn collect_lcov_files(dir: &Path, out: &mut Vec<PathBuf>) -> BuildResult<()> {
    let entries = fs::read_dir(dir).map_err(|error| format!("read {}: {error}", dir.display()))?;
    for entry in entries {
        let path = entry
            .map_err(|error| format!("read {}: {error}", dir.display()))?
            .path();
        if path.is_dir() {
            collect_lcov_files(&path, out)?;
        } else if path.extension().and_then(|ext| ext.to_str()) == Some("lcov") {
            out.push(path);
        }
    }
    Ok(())
}

fn parse_lcov_into(
    content: &str,
    per_file: &mut BTreeMap<String, BTreeMap<u64, u64>>,
) -> BuildResult<()> {
    let mut current: Option<String> = None;
    for line in content.lines() {
        if let Some(path) = line.strip_prefix("SF:") {
            current = Some(path.to_owned());
        } else if line == "end_of_record" {
            current = None;
        } else if let Some(rest) = line.strip_prefix("DA:")
            && let Some(file) = current.as_deref()
        {
            record_lcov_da(per_file, file, line, rest)?;
        }
    }
    Ok(())
}

fn record_lcov_da(
    per_file: &mut BTreeMap<String, BTreeMap<u64, u64>>,
    file: &str,
    line: &str,
    rest: &str,
) -> BuildResult<()> {
    let (line_no, hits) = parse_lcov_da(line, rest)?;
    let entry = per_file
        .entry(file.to_owned())
        .or_default()
        .entry(line_no)
        .or_insert(0);
    *entry = entry.saturating_add(hits);
    Ok(())
}

fn parse_lcov_da(line: &str, rest: &str) -> BuildResult<(u64, u64)> {
    let mut parts = rest.split(',');
    let line_no = parts
        .next()
        .ok_or_else(|| format!("lcov DA line {line:?}: missing line number"))?
        .parse()
        .map_err(|error| format!("lcov DA line {line:?}: {error}"))?;
    let hits = parts
        .next()
        .ok_or_else(|| format!("lcov DA line {line:?}: missing hit count"))?
        .parse()
        .map_err(|error| format!("lcov DA line {line:?}: {error}"))?;
    Ok((line_no, hits))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_disjoint_and_overlapping_lcov_shards() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join("shard-1.lcov"),
            "SF:/repo/crates/demo/src/lib.rs\nDA:1,3\nDA:2,0\nDA:3,0\nend_of_record\n",
        )
        .unwrap();
        fs::write(
            dir.path().join("shard-2.lcov"),
            "SF:/repo/crates/demo/src/lib.rs\nDA:1,2\nDA:2,1\nDA:3,0\nend_of_record\n",
        )
        .unwrap();
        let json = merge_lcov_dir(dir.path()).unwrap();
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        let summary = &value["data"][0]["files"][0]["summary"]["lines"];
        assert_eq!(summary["count"], 3);
        assert_eq!(summary["covered"], 2);
    }

    #[test]
    fn rejects_empty_shards_directory() {
        let dir = tempfile::tempdir().unwrap();
        let error = merge_lcov_dir(dir.path()).unwrap_err();
        assert!(error.contains("expected at least one .lcov shard file"));
    }

    #[test]
    fn gate_merge_enforces_slice_audit_invariants() {
        use crate::{process::tests::FakeRunner, tree::tests::FixtureTree};
        let tree = FixtureTree::new();
        tree.put("Cargo.toml", "[package]\nname = \"fixture\"\n");
        tree.put("release.toml", include_str!("../../../release.toml"));
        tree.put("Cargo.lock", include_str!("../../../Cargo.lock"));
        tree.put(
            "crates/demo/src/lib.rs",
            "pub fn bad() { let _ = ShortcutChord::parse(\"x\"); }\n",
        );
        let shards = tempfile::tempdir().unwrap();
        let runner = FakeRunner::default();
        let metadata = serde_json::json!({
            "workspace_root": tree.root(),
            "workspace_members": ["fixture"],
            "packages": [{
                "id": "fixture",
                "name": "fixture",
                "manifest_path": tree.root().join("Cargo.toml"),
                "license": "GPL-2.0-only",
                "dependencies": [],
                "targets": []
            }]
        })
        .to_string();
        runner.replies.borrow_mut().extend([
            Ok(metadata),
            Ok("rustc 1.101.0 (test)\n".into()),
            Ok("kache 2.0.0\n".into()),
            Ok("cargo-llvm-cov 0.9.1\n".into()),
        ]);
        let error = gate_merge(tree.root(), &runner, shards.path()).unwrap_err();
        assert!(
            error.contains("Slice audit"),
            "expected Slice audit failure, got: {error}"
        );
    }

    #[test]
    fn gate_bdd_shard_runs_pinned_bdd_suite_for_bdd_workspace() {
        use crate::{process::tests::FakeRunner, tree::tests::FixtureTree};
        let tree = FixtureTree::new();
        tree.put("Cargo.toml", "[package]\nname = \"oblikovati-bdd\"\n");
        tree.put("release.toml", include_str!("../../../release.toml"));
        tree.put("Cargo.lock", include_str!("../../../Cargo.lock"));
        let runner = FakeRunner::default();
        let metadata = serde_json::json!({
            "workspace_root": tree.root(),
            "workspace_members": ["oblikovati-bdd"],
            "packages": [{
                "id": "oblikovati-bdd",
                "name": "oblikovati-bdd",
                "manifest_path": tree.root().join("Cargo.toml"),
                "license": "GPL-2.0-only",
                "dependencies": [],
                "targets": []
            }]
        })
        .to_string();
        runner.replies.borrow_mut().extend([
            Ok(metadata),
            Ok("cargo-nextest 0.9.148\n".into()),
            Ok(String::new()),
        ]);
        gate_bdd_shard(tree.root(), &runner).unwrap();
        let calls = runner.calls.borrow();
        let bdd_call = calls
            .iter()
            .find(|call| call.windows(2).any(|w| w == ["-p", "oblikovati-bdd"]))
            .expect("expected oblikovati-bdd nextest invocation");
        assert!(bdd_call.contains(&"nextest".to_owned()));
        assert!(bdd_call.contains(&"--no-fail-fast".to_owned()));
    }
}
