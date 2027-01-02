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
    /// The one integration test program to build. Without it, a change in the step crate links each of them.
    pub(crate) test_program: Option<String>,
    /// Open the windows of display tests on the desktop of the user.
    pub(crate) desktop: bool,
    pub(crate) software_vulkan: bool,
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
    test_program: Option<String>,
    desktop: bool,
    software_vulkan: bool,
}

impl ParseState {
    fn finish(self, command: &str) -> BuildResult<ScopedOptions> {
        let target = self.resolve_target(command)?;
        self.refuse_mode_with_program()?;
        Ok(ScopedOptions {
            target,
            fix: self.fix,
            test_mode: self.test_mode.unwrap_or(TestMode::All),
            filter: self.filter,
            test_program: self.test_program,
            desktop: self.desktop,
            software_vulkan: self.software_vulkan,
        })
    }

    fn refuse_mode_with_program(&self) -> BuildResult<()> {
        match (&self.test_program, self.test_mode) {
            (Some(program), Some(mode)) => Err(format!(
                "test --test {program:?}: expected no {mode:?} mode flag with it"
            )),
            _ => Ok(()),
        }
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
        "--affected" => set_bool_flag(&mut state.affected, idx),
        "--base" => consume_value(args, idx, "--base", |v| state.base = Some(v.into())),
        "--fix" if cmd == "lint" => set_bool_flag(&mut state.fix, idx),
        "--desktop" if runs_tests(cmd) => set_bool_flag(&mut state.desktop, idx),
        "--software-vulkan" if runs_tests(cmd) => set_bool_flag(&mut state.software_vulkan, idx),
        _ => consume_test_arg(cmd, args, idx, state),
    }
}

fn set_bool_flag(slot: &mut bool, idx: usize) -> BuildResult<usize> {
    *slot = true;
    Ok(idx + 1)
}

fn runs_tests(cmd: &str) -> bool {
    matches!(cmd, "test" | "cov" | "verify")
}

fn consume_test_arg(
    cmd: &str,
    args: &[&str],
    idx: usize,
    state: &mut ParseState,
) -> BuildResult<usize> {
    match args[idx] {
        flag @ ("--unit" | "--integration" | "--doc") if cmd == "test" => {
            set_test_mode(flag, state)?;
            Ok(idx + 1)
        }
        "--filter" if cmd == "test" => {
            consume_value(args, idx, "--filter", |v| state.filter = Some(v.into()))
        }
        "--test" if cmd == "test" => {
            consume_value(args, idx, "--test", |v| state.test_program = Some(v.into()))
        }
        _ => Err(unexpected_flag(cmd, args[idx])),
    }
}

fn unexpected_flag(cmd: &str, flag: &str) -> String {
    format!("{cmd} {flag:?}: unexpected flag; expected -p <crate> or --affected")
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
