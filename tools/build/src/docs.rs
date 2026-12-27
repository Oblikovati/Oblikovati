// SPDX-License-Identifier: GPL-2.0-only

use crate::{
    impact,
    process::{BuildResult, Runner, execute},
    tree::{read_text, source_files},
};
use regex::Regex;
use std::{collections::BTreeMap, path::Path};

/// Unified `cargo xtask docs [--changed [--base <ref>]] [paths...]` running Rust/MD + markdownlint checks.
pub(crate) fn run(root: &Path, runner: &dyn Runner, args: &[&str]) -> BuildResult<()> {
    match args {
        [] => {
            check(root)?;
            run_markdownlint(root, runner, &[])
        }
        ["--changed"] => check_changed(root, runner, None),
        ["--changed", "--base", base] => check_changed(root, runner, Some(base)),
        paths => check_explicit_paths(root, runner, paths),
    }
}

fn check_explicit_paths(root: &Path, runner: &dyn Runner, paths: &[&str]) -> BuildResult<()> {
    check_paths(root, paths)?;
    let md: Vec<&str> = paths
        .iter()
        .copied()
        .filter(|p| p.ends_with(".md") && resolve_path(root, p).is_file())
        .collect();
    if md.is_empty() {
        return Ok(());
    }
    run_markdownlint(root, runner, &md)
}

/// Validate changed Rust and Markdown files plus `markdownlint-cli2` on changed Markdown files.
pub(crate) fn check_changed(
    root: &Path,
    runner: &dyn Runner,
    base: Option<&str>,
) -> BuildResult<()> {
    let (_, files) = impact::collect_changed_files(root, runner, base)?;
    let refs: Vec<&str> = files.iter().map(String::as_str).collect();
    if refs.is_empty() {
        return Ok(());
    }
    check_paths(root, &refs)?;
    let md: Vec<&str> = refs
        .into_iter()
        .filter(|p| p.ends_with(".md") && resolve_path(root, p).is_file())
        .collect();
    if md.is_empty() {
        return Ok(());
    }
    run_markdownlint(root, runner, &md)
}

fn run_markdownlint(root: &Path, runner: &dyn Runner, md_paths: &[&str]) -> BuildResult<()> {
    let mut cmd = vec!["npm", "exec", "--offline", "--", "markdownlint-cli2"];
    if !md_paths.is_empty() {
        cmd.push("--");
        cmd.extend_from_slice(md_paths);
    }
    execute(runner, root, &cmd)
}

fn resolve_path(root: &Path, raw: &str) -> std::path::PathBuf {
    let path = Path::new(raw);
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        root.join(path)
    }
}

pub(crate) fn check(root: &Path) -> BuildResult<()> {
    for path in source_files(root)? {
        check_path(&path)?;
    }
    if !root.join("LICENSE").is_file() {
        return Err("LICENSE: required GPL-2.0 text is missing".into());
    }
    Ok(())
}

pub(crate) fn check_paths(root: &Path, paths: &[&str]) -> BuildResult<()> {
    for raw in paths {
        let path = Path::new(raw);
        let full = if path.is_absolute() {
            path.to_path_buf()
        } else {
            root.join(path)
        };
        if full.is_file() {
            check_path(&full)?;
        }
    }
    if !root.join("LICENSE").is_file() {
        return Err("LICENSE: required GPL-2.0 text is missing".into());
    }
    Ok(())
}

pub(crate) fn check_dir(root: &Path, dir: &Path) -> BuildResult<()> {
    for path in source_files(dir)? {
        check_path(&path)?;
    }
    if !root.join("LICENSE").is_file() {
        return Err("LICENSE: required GPL-2.0 text is missing".into());
    }
    Ok(())
}

fn check_path(path: &Path) -> BuildResult<()> {
    if path.extension().is_some_and(|ext| ext == "rs") {
        check_source(path)?;
    }
    if path.extension().is_some_and(|ext| ext == "md") {
        check_markdown(path)?;
    }
    Ok(())
}

fn check_source(path: &Path) -> BuildResult<()> {
    let text = read_text(path)?;
    if !text
        .lines()
        .take(5)
        .any(|line| line.contains("SPDX-License-Identifier: GPL-2.0-only"))
    {
        return Err(format!(
            "{}: expected GPL-2.0-only SPDX header",
            path.display()
        ));
    }
    if text.lines().count() >= 500 {
        return Err(format!("{}: expected fewer than 500 lines", path.display()));
    }
    Ok(())
}

pub(crate) fn check_rust_sources(root: &Path) -> BuildResult<()> {
    for path in source_files(root)? {
        if path.extension().is_some_and(|ext| ext == "rs") {
            check_source(&path)?;
        }
    }
    Ok(())
}

fn anchors(text: &str) -> Vec<String> {
    let mut counts = BTreeMap::<String, usize>::new();
    text.lines()
        .filter_map(|line| line.strip_prefix('#'))
        .map(|heading| next_anchor(heading_slug(heading), &mut counts))
        .collect()
}

fn heading_slug(heading: &str) -> String {
    heading
        .trim_start_matches('#')
        .trim()
        .to_lowercase()
        .chars()
        .filter(|ch| ch.is_alphanumeric() || [' ', '-', '_'].contains(ch))
        .map(|ch| if ch == ' ' { '-' } else { ch })
        .collect()
}

fn next_anchor(slug: String, counts: &mut BTreeMap<String, usize>) -> String {
    let count = counts.entry(slug.clone()).or_default();
    let anchor = if *count == 0 {
        slug
    } else {
        format!("{slug}-{count}")
    };
    *count += 1;
    anchor
}

fn check_markdown(path: &Path) -> BuildResult<()> {
    let text = read_text(path)?;
    let pattern = Regex::new(r"\[[^\]]*\]\(([^)\s]+)\)").expect("constant Markdown link pattern");
    for matched in pattern.captures_iter(&text) {
        let link = matched[1].trim_matches(['<', '>']);
        if link.contains("://") || link.starts_with("mailto:") {
            continue;
        }
        check_link(path, link)?;
    }
    if text.lines().count() >= 500 {
        return Err(format!("{}: expected fewer than 500 lines", path.display()));
    }
    Ok(())
}

fn check_link(source: &Path, link: &str) -> BuildResult<()> {
    let (filename, anchor) = link.split_once('#').unwrap_or((link, ""));
    let target = resolve_link_target(source, filename);
    if !target.exists() {
        return Err(format!(
            "{} link {link:?}: target {} is missing",
            source.display(),
            target.display()
        ));
    }
    if !anchor.is_empty() && target.extension().is_some_and(|ext| ext == "md") {
        check_markdown_anchor(source, link, &target, anchor)?;
    }
    Ok(())
}

fn check_markdown_anchor(
    source: &Path,
    link: &str,
    target: &Path,
    anchor: &str,
) -> BuildResult<()> {
    if !anchors(&read_text(target)?).contains(&anchor.into()) {
        return Err(format!(
            "{} link {link:?}: expected an existing Markdown heading",
            source.display()
        ));
    }
    Ok(())
}

fn resolve_link_target(source: &Path, filename: &str) -> std::path::PathBuf {
    if filename.is_empty() {
        source.to_path_buf()
    } else {
        source.parent().unwrap_or(Path::new(".")).join(filename)
    }
}

#[cfg(test)]
#[path = "docs_tests.rs"]
mod tests;
