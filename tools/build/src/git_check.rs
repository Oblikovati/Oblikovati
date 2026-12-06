// SPDX-License-Identifier: GPL-2.0-only
//! Git hygiene, commit-message, and Keep-a-Changelog checks (`cargo xtask git-check`).

use crate::{
    impact::resolve_base_ref,
    process::{BuildResult, Runner, execute},
    tree::read_text,
};
use std::{collections::BTreeSet, path::Path};

const KEEP_A_CHANGELOG_HEADINGS: &[&str] = &[
    "Added",
    "Changed",
    "Deprecated",
    "Removed",
    "Fixed",
    "Security",
];

/// Run `cargo xtask git-check [--base <ref>]`: commit messages, `git diff --check`, and `CHANGELOG.md`.
pub(crate) fn run(root: &Path, runner: &dyn Runner, args: &[&str]) -> BuildResult<()> {
    let base = parse_args(args)?;
    check_commits(root, runner, base.as_deref())?;
    execute(runner, root, &["git", "diff", "--check"])?;
    check_changelog(root)?;
    println!("Git check passed (commit messages, diff hygiene, and CHANGELOG headings).");
    Ok(())
}

fn parse_args(args: &[&str]) -> BuildResult<Option<String>> {
    match args {
        [] => Ok(None),
        ["--base", base] => Ok(Some((*base).to_owned())),
        _ => Err(format!(
            "git-check {args:?}: expected optional --base <ref>"
        )),
    }
}

fn check_commits(root: &Path, runner: &dyn Runner, base: Option<&str>) -> BuildResult<()> {
    let base_ref = resolve_base_ref(root, runner, base)?;
    let merge_base = runner
        .output(root, "git", &["merge-base", "HEAD", &base_ref])
        .ok()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or(base_ref);
    let range = format!("{merge_base}..HEAD");
    let raw_shas = runner.output(root, "git", &["rev-list", "--no-merges", &range])?;
    for sha in raw_shas.lines().map(str::trim).filter(|s| !s.is_empty()) {
        let message = runner.output(root, "git", &["log", "-1", "--format=%B", sha])?;
        if let Some(error) = validate_commit_message(&message) {
            return Err(format!("commit {sha}: {error}"));
        }
    }
    Ok(())
}

/// Validate a commit message against the repository `tools/git/commit_message.py` rules.
pub(crate) fn validate_commit_message(message: &str) -> Option<&'static str> {
    let lines: Vec<&str> = message.trim().lines().collect();
    if lines.is_empty() || lines[0].trim().is_empty() {
        return Some("expected a nonempty subject");
    }
    if lines.len() < 3 || !lines[1].trim().is_empty() {
        return Some("expected a blank line and an explanatory body after the subject");
    }
    let body: Vec<&str> = lines[2..]
        .iter()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .collect();
    check_commit_body(&body)
}

fn check_commit_body(body: &[&str]) -> Option<&'static str> {
    if !body.iter().any(|line| is_refs_line(line)) {
        return Some("expected a separate Refs #issue line with a positive issue number");
    }
    let has_explanation = body
        .iter()
        .any(|line| !is_refs_line(line) && !is_trailer_line(line));
    if !has_explanation {
        return Some("expected explanatory body text in addition to the issue reference");
    }
    None
}

fn is_refs_line(line: &str) -> bool {
    let trimmed = line.trim();
    let Some(rest) = trimmed.get(..4).filter(|p| p.eq_ignore_ascii_case("refs")) else {
        return false;
    };
    let after = &trimmed[rest.len()..];
    if !after.starts_with(char::is_whitespace) {
        return false;
    }
    let Some(num) = after.trim_start().strip_prefix('#') else {
        return false;
    };
    !num.is_empty() && !num.starts_with('0') && num.bytes().all(|b| b.is_ascii_digit())
}

fn is_trailer_line(line: &str) -> bool {
    let Some((key, value)) = line.split_once(':') else {
        return false;
    };
    let mut chars = key.chars();
    let valid_key = chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '-');
    valid_key && !value.trim().is_empty()
}

/// Validate `CHANGELOG.md` has `## [Unreleased]` with valid, non-duplicate Keep-a-Changelog headings.
pub(crate) fn check_changelog(root: &Path) -> BuildResult<()> {
    let path = root.join("CHANGELOG.md");
    if !path.is_file() {
        return Err(format!(
            "{}: required CHANGELOG.md is missing",
            path.display()
        ));
    }
    let text = read_text(&path)?;
    validate_changelog_text(&text)
}

pub(crate) fn validate_changelog_text(text: &str) -> BuildResult<()> {
    let mut lines = text.lines().map(str::trim);
    if !lines.any(|line| line == "## [Unreleased]") {
        return Err("CHANGELOG.md: expected a `## [Unreleased]` section".into());
    }
    let mut seen_headings = BTreeSet::new();
    for line in lines.take_while(|line| !line.starts_with("## [")) {
        if let Some(heading) = line.strip_prefix("### ") {
            check_heading(heading.trim(), &mut seen_headings)?;
        }
    }
    Ok(())
}

fn check_heading(heading: &str, seen: &mut BTreeSet<String>) -> BuildResult<()> {
    if !KEEP_A_CHANGELOG_HEADINGS.contains(&heading) {
        return Err(format!(
            "CHANGELOG.md heading `### {heading}`: expected one of {}",
            KEEP_A_CHANGELOG_HEADINGS.join(", ")
        ));
    }
    if !seen.insert(heading.to_owned()) {
        return Err(format!(
            "CHANGELOG.md heading `### {heading}`: duplicate heading in Unreleased"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{process::tests::FakeRunner, tree::tests::FixtureTree};

    #[test]
    fn validates_commit_messages_matching_commit_message_py() {
        assert_eq!(
            validate_commit_message("feat: add tool\n\nExplain why.\n\nRefs #4284\n"),
            None
        );
        assert!(validate_commit_message("").is_some());
        assert!(validate_commit_message("subject only").is_some());
        assert!(validate_commit_message("subject\nno blank line\nRefs #1").is_some());
        assert!(validate_commit_message("subject\n\nExplain why without ref.").is_some());
        assert!(validate_commit_message("subject\n\nRefs #4284\n").is_some());
        assert!(validate_commit_message("subject\n\nRefs #0\nBody text.").is_some());
    }

    #[test]
    fn validates_keep_a_changelog_unreleased_headings() {
        validate_changelog_text(
            "# Changelog\n\n## [Unreleased]\n\n### Added\n\n### Fixed\n\n## [0.1.0]\n### Misc\n",
        )
        .unwrap();
        assert!(validate_changelog_text("# Changelog\n\n## [0.1.0]\n").is_err());
        assert!(
            validate_changelog_text("## [Unreleased]\n### Notes\n")
                .unwrap_err()
                .contains("Notes")
        );
        assert!(
            validate_changelog_text("## [Unreleased]\n### Added\n### Added\n")
                .unwrap_err()
                .contains("duplicate")
        );
    }

    #[test]
    fn runs_git_check_end_to_end_with_fake_runner() {
        let tree = FixtureTree::new();
        tree.put(
            "CHANGELOG.md",
            "# Changelog\n\n## [Unreleased]\n\n### Added\n- Done (#4284).\n",
        );
        let runner = FakeRunner::default();
        runner.replies.borrow_mut().extend([
            Ok("abc123\n".into()),
            Ok("sha1\n".into()),
            Ok("build: add git check\n\nExplain why.\n\nRefs #4284\n".into()),
            Ok(String::new()),
        ]);
        run(tree.root(), &runner, &["--base", "origin/rust-work"]).unwrap();
        assert!(run(tree.root(), &runner, &["--bad"]).is_err());
    }
}
