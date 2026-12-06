// SPDX-License-Identifier: GPL-2.0-only
//! Argument parsing for crate-scoped and `--affected` inner-loop developer commands.

use crate::process::BuildResult;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ScopeTarget {
    Packages(Vec<String>),
    Affected { base: Option<String> },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TestMode {
    All,
    Unit,
    Integration,
    Doc,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ScopedOptions {
    pub(crate) target: ScopeTarget,
    pub(crate) fix: bool,
    pub(crate) test_mode: TestMode,
    pub(crate) filter: Option<String>,
}

/// Parse flags for `check`, `build`, `test`, `lint`, `cov`, `dup`, or `verify`.
pub(crate) fn parse(command: &str, args: &[&str]) -> BuildResult<ScopedOptions> {
    let mut state = ParseState::default();
    let mut idx = 0;
    while idx < args.len() {
        idx = consume_arg(command, args, idx, &mut state)?;
    }
    state.finish(command)
}

#[derive(Default)]
struct ParseState {
    packages: Vec<String>,
    affected: bool,
    base: Option<String>,
    fix: bool,
    test_mode: Option<TestMode>,
    filter: Option<String>,
}

impl ParseState {
    fn finish(self, command: &str) -> BuildResult<ScopedOptions> {
        let target = self.resolve_target(command)?;
        Ok(ScopedOptions {
            target,
            fix: self.fix,
            test_mode: self.test_mode.unwrap_or(TestMode::All),
            filter: self.filter,
        })
    }

    fn resolve_target(&self, command: &str) -> BuildResult<ScopeTarget> {
        if self.affected && !self.packages.is_empty() {
            return Err(format!(
                "{command}: cannot combine --affected with -p/--package"
            ));
        }
        if !self.affected && self.packages.is_empty() {
            return Err(format!("{command}: expected -p <crate> or --affected"));
        }
        if !self.affected && self.base.is_some() {
            return Err(format!("{command} --base: requires --affected"));
        }
        Ok(if self.affected {
            ScopeTarget::Affected {
                base: self.base.clone(),
            }
        } else {
            ScopeTarget::Packages(self.packages.clone())
        })
    }
}

fn consume_arg(cmd: &str, args: &[&str], idx: usize, state: &mut ParseState) -> BuildResult<usize> {
    match args[idx] {
        "-p" | "--package" => {
            consume_value(args, idx, "-p/--package", |v| state.packages.push(v.into()))
        }
        "--affected" => {
            state.affected = true;
            Ok(idx + 1)
        }
        "--base" => consume_value(args, idx, "--base", |v| state.base = Some(v.into())),
        "--fix" if cmd == "lint" => {
            state.fix = true;
            Ok(idx + 1)
        }
        _ => consume_test_arg(cmd, args, idx, state),
    }
}

fn consume_test_arg(
    cmd: &str,
    args: &[&str],
    idx: usize,
    state: &mut ParseState,
) -> BuildResult<usize> {
    if cmd == "test" && matches!(args[idx], "--unit" | "--integration" | "--doc") {
        set_test_mode(args[idx], state)?;
        return Ok(idx + 1);
    }
    if cmd == "test" && args[idx] == "--filter" {
        return consume_value(args, idx, "--filter", |v| state.filter = Some(v.into()));
    }
    Err(format!(
        "{cmd} {:?}: unexpected flag; expected -p <crate> or --affected",
        args[idx]
    ))
}

fn consume_value(
    args: &[&str],
    idx: usize,
    flag: &str,
    assign: impl FnOnce(&str),
) -> BuildResult<usize> {
    let value = args
        .get(idx + 1)
        .filter(|v| !v.starts_with('-'))
        .ok_or_else(|| format!("{flag}: expected a value"))?;
    assign(value);
    Ok(idx + 2)
}

fn set_test_mode(flag: &str, state: &mut ParseState) -> BuildResult<()> {
    if state.test_mode.is_some() {
        return Err(format!(
            "test {flag}: expected at most one of --unit, --integration, or --doc"
        ));
    }
    state.test_mode = Some(match flag {
        "--unit" => TestMode::Unit,
        "--integration" => TestMode::Integration,
        "--doc" => TestMode::Doc,
        _ => TestMode::All,
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_package_affected_test_and_lint_flags() {
        let test_opts = parse(
            "test",
            &["-p", "oblikovati-sketch", "--unit", "--filter", "arc"],
        )
        .unwrap();
        assert_eq!(
            test_opts.target,
            ScopeTarget::Packages(vec!["oblikovati-sketch".into()])
        );
        assert_eq!(test_opts.test_mode, TestMode::Unit);
        assert_eq!(test_opts.filter.as_deref(), Some("arc"));

        let lint_opts = parse("lint", &["--affected", "--base", "origin/rust", "--fix"]).unwrap();
        assert_eq!(
            lint_opts.target,
            ScopeTarget::Affected {
                base: Some("origin/rust".into())
            }
        );
        assert!(lint_opts.fix);
    }

    #[test]
    fn rejects_conflicting_missing_and_invalid_flags() {
        assert!(parse("check", &[]).is_err());
        assert!(parse("check", &["-p", "a", "--affected"]).is_err());
        assert!(parse("check", &["-p", "a", "--base", "HEAD"]).is_err());
        assert!(parse("check", &["--fix"]).is_err());
        assert!(parse("test", &["-p", "a", "--unit", "--doc"]).is_err());
        assert!(parse("test", &["-p"]).is_err());
    }
}
