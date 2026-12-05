// SPDX-License-Identifier: GPL-2.0-only
//! M50 Bounded-Context architectural guardrail (`cargo xtask archguard`, ADR-0045..0048).

use crate::{
    archguard_rules::{
        AllowedNotApplicable, MARTENSITE_IMPORTERS, NO_GUI_CRATES, NO_MARTENSITE_CRATES,
        allowed_internal_deps, facade_pub_ceiling, legacy_path_tests_limit,
        parse_allowed_not_applicable, validate_not_applicable_reason,
    },
    cargo_tree::{Metadata, Package, inventory},
    process::{BuildResult, Runner},
    tree::{read_text, source_files},
};
use regex::Regex;
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

pub(crate) fn check(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    let workspaces = inventory(root, runner)?;
    check_with_workspaces(root, &workspaces)
}

pub(crate) fn check_with_workspaces(root: &Path, workspaces: &[Metadata]) -> BuildResult<()> {
    let allowlist = load_allowlist(root)?;
    let mut violations = Vec::new();
    for workspace in workspaces {
        check_workspace(workspace, &mut violations)?;
    }
    check_not_applicable_literals(root, &allowlist, &mut violations)?;
    if violations.is_empty() {
        return Ok(());
    }
    Err(format!(
        "archguard failed with {} violation(s):\n- {}",
        violations.len(),
        violations.join("\n- ")
    ))
}

fn load_allowlist(root: &Path) -> BuildResult<Vec<AllowedNotApplicable>> {
    let path = root.join("architecture/allowed-not-applicable.toml");
    if !path.is_file() {
        return Err(format!(
            "{}: required M50 Surface::NotApplicable allowlist is missing",
            path.display()
        ));
    }
    parse_allowed_not_applicable(&read_text(&path)?)
}

fn check_workspace(workspace: &Metadata, violations: &mut Vec<String>) -> BuildResult<()> {
    let members: BTreeSet<&str> = workspace
        .workspace_members
        .iter()
        .map(String::as_str)
        .collect();
    for package in workspace
        .packages
        .iter()
        .filter(|pkg| members.contains(pkg.id.as_str()))
    {
        check_package_dependencies(package, violations);
        check_package_sources(package, violations)?;
    }
    Ok(())
}

fn check_package_dependencies(package: &Package, violations: &mut Vec<String>) {
    let allowed = allowed_internal_deps(&package.name);
    let forbid_gui = NO_GUI_CRATES.contains(&package.name.as_str());
    let forbid_martensite = NO_MARTENSITE_CRATES.contains(&package.name.as_str());
    let allow_martensite = MARTENSITE_IMPORTERS.contains(&package.name.as_str());
    for dep in &package.dependencies {
        if let Some(allow) = allowed
            && dep.name.starts_with("oblikovati-")
            && !allow.contains(&dep.name.as_str())
        {
            violations.push(format!(
                "{} depends on {}: not allowed by M50 Bounded-Context DAG ({allow:?})",
                package.name, dep.name
            ));
        }
        if forbid_gui && matches!(dep.name.as_str(), "imgui" | "imgui-sys" | "oblikovati-gui") {
            violations.push(format!(
                "{} depends on {}: GUI/ImGui imports are forbidden in headless/domain crates",
                package.name, dep.name
            ));
        }
        if dep.name.starts_with("martensite-") && (forbid_martensite || !allow_martensite) {
            violations.push(format!(
                "{} depends on {}: direct Martensite imports are restricted to CAD contexts and viewport",
                package.name, dep.name
            ));
        }
    }
}

fn check_package_sources(package: &Package, violations: &mut Vec<String>) -> BuildResult<()> {
    let Some(crate_dir) = package.manifest_path.parent() else {
        return Ok(());
    };
    let src_dir = crate_dir.join("src");
    if !src_dir.is_dir() {
        return Ok(());
    }
    let rs_files = collect_rust_files(&src_dir)?;
    check_path_tests_includes(package, &rs_files, violations)?;
    check_forbidden_source_imports(package, &rs_files, violations)?;
    check_facade_ceiling(package, &src_dir.join("lib.rs"), violations)?;
    Ok(())
}

fn collect_rust_files(dir: &Path) -> BuildResult<Vec<PathBuf>> {
    let mut files = source_files(dir)?
        .into_iter()
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .collect::<Vec<_>>();
    files.sort();
    Ok(files)
}

fn check_path_tests_includes(
    package: &Package,
    rs_files: &[PathBuf],
    violations: &mut Vec<String>,
) -> BuildResult<()> {
    let pattern =
        Regex::new(r#"(?m)^\s*#\[path\s*=\s*"[^"]*\.\./tests/"#).expect("valid path test regex");
    let mut count = 0usize;
    for file in rs_files {
        let text = read_text(file)?;
        count += pattern.find_iter(&text).count();
    }
    let limit = legacy_path_tests_limit(&package.name);
    if count > limit {
        violations.push(format!(
            "{} has {count} #[path = \"...tests/...\"] include(s) in src/: limit is {limit}",
            package.name
        ));
    }
    Ok(())
}

fn check_forbidden_source_imports(
    package: &Package,
    rs_files: &[PathBuf],
    violations: &mut Vec<String>,
) -> BuildResult<()> {
    let forbid_gui = NO_GUI_CRATES.contains(&package.name.as_str());
    let forbid_martensite = NO_MARTENSITE_CRATES.contains(&package.name.as_str());
    if !forbid_gui && !forbid_martensite {
        return Ok(());
    }
    let gui_re = Regex::new(r"\b(use|extern\s+crate)\s+(imgui|imgui_sys|oblikovati_gui)\b")
        .expect("valid gui import regex");
    let mart_re = Regex::new(r"\b(use|extern\s+crate)\s+martensite_").expect("valid mart regex");
    for file in rs_files {
        let text = read_text(file)?;
        if forbid_gui && gui_re.is_match(&text) {
            violations.push(format!(
                "{} ({}) imports GUI/ImGui symbols in a headless/domain crate",
                package.name,
                file.display()
            ));
        }
        if forbid_martensite && mart_re.is_match(&text) {
            violations.push(format!(
                "{} ({}) imports martensite_* modeling symbols directly",
                package.name,
                file.display()
            ));
        }
    }
    Ok(())
}

fn check_facade_ceiling(
    package: &Package,
    lib_rs: &Path,
    violations: &mut Vec<String>,
) -> BuildResult<()> {
    let Some(limit) = facade_pub_ceiling(&package.name) else {
        return Ok(());
    };
    if !lib_rs.is_file() {
        return Ok(());
    }
    let count = count_top_level_pub_exports(&read_text(lib_rs)?);
    if count > limit {
        violations.push(format!(
            "{} lib.rs exposes {count} pub items: ceiling is {limit}",
            package.name
        ));
    }
    Ok(())
}

pub(crate) fn count_top_level_pub_exports(source: &str) -> usize {
    let mut brace_depth = 0usize;
    let mut in_pub_use = false;
    let mut count = 0usize;
    for raw_line in source.lines() {
        let line = strip_line_comment(raw_line).trim();
        if line.is_empty() {
            continue;
        }
        if in_pub_use {
            count += count_pub_use_segment(line);
            if line.contains(';') {
                in_pub_use = false;
            }
            continue;
        }
        if brace_depth == 0 && is_unrestricted_pub_item(line) {
            if line.starts_with("pub use ") {
                count += count_pub_use_segment(line);
                if !line.contains(';') {
                    in_pub_use = true;
                }
                continue;
            }
            count += 1;
        }
        brace_depth = update_brace_depth(brace_depth, line);
    }
    count
}

fn is_unrestricted_pub_item(line: &str) -> bool {
    line.starts_with("pub ")
        && !line.starts_with("pub(")
        && !line.starts_with("pub mod ")
        && !line.starts_with("pub extern ")
}

fn count_pub_use_segment(line: &str) -> usize {
    let body = line
        .strip_prefix("pub use ")
        .unwrap_or(line)
        .trim_end_matches(';');
    if let Some((_, inner)) = body.split_once('{') {
        let inner = inner.split('}').next().unwrap_or(inner);
        return count_comma_items(inner);
    }
    let cleaned = body.trim_matches(['{', '}', ' ']);
    if cleaned.is_empty() {
        return 0;
    }
    count_comma_items(cleaned)
}

fn count_comma_items(segment: &str) -> usize {
    segment
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty() && *item != "self")
        .count()
}

fn strip_line_comment(line: &str) -> &str {
    line.split_once("//").map_or(line, |(code, _)| code)
}

fn update_brace_depth(mut depth: usize, line: &str) -> usize {
    for ch in line.chars() {
        match ch {
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    depth
}

fn check_not_applicable_literals(
    root: &Path,
    allowlist: &[AllowedNotApplicable],
    violations: &mut Vec<String>,
) -> BuildResult<()> {
    let crates_dir = root.join("crates");
    if !crates_dir.is_dir() {
        return Ok(());
    }
    let allowed_reasons: BTreeSet<&str> = allowlist.iter().map(|e| e.reason.as_str()).collect();
    let pattern =
        Regex::new(r#"Surface::NotApplicable\(\s*"([^"]*)"\s*\)"#).expect("valid surface regex");
    for file in collect_rust_files(&crates_dir)? {
        if !is_in_src_dir(&file) {
            continue;
        }
        let text = read_text(&file)?;
        for capture in pattern.captures_iter(&text) {
            let reason = &capture[1];
            let context = file.display().to_string();
            if let Err(err) = validate_not_applicable_reason(reason, &context) {
                violations.push(err);
                continue;
            }
            if !allowed_reasons.contains(reason) {
                violations.push(format!(
                    "{context}: Surface::NotApplicable({reason:?}) is not registered in architecture/allowed-not-applicable.toml"
                ));
            }
        }
    }
    Ok(())
}

fn is_in_src_dir(path: &Path) -> bool {
    path.components()
        .any(|component| component.as_os_str() == "src")
}

#[cfg(test)]
mod tests;
