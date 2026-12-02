// SPDX-License-Identifier: GPL-2.0-only

use crate::process::{BuildResult, Runner};
use std::path::Path;

pub(crate) fn available(runner: &dyn Runner, workspace: &Path) -> bool {
    runner
        .output(workspace, "cargo", &["nextest", "--version"])
        .is_ok_and(|out| out.trim_start().starts_with("cargo-nextest "))
}

pub(crate) fn run_workspace(runner: &dyn Runner, workspace: &Path) -> BuildResult<()> {
    let args = [
        "nextest",
        "run",
        "--locked",
        "--workspace",
        "--all-targets",
        "--all-features",
        "--no-fail-fast",
    ];
    println!("+ cargo {}", args.join(" "));
    runner.stream_env(workspace, "cargo", &args, &[])
}

pub(crate) fn run_gate_coverage(
    runner: &dyn Runner,
    workspace: &Path,
    report: &Path,
) -> BuildResult<()> {
    let output = report.to_string_lossy();
    let args: Vec<&str> = if available(runner, workspace) {
        vec![
            "llvm-cov",
            "nextest",
            "--locked",
            "--workspace",
            "--all-targets",
            "--all-features",
            "--no-fail-fast",
            "--json",
            "--output-path",
            output.as_ref(),
        ]
    } else {
        vec![
            "llvm-cov",
            "--locked",
            "--workspace",
            "--all-targets",
            "--all-features",
            "--no-fail-fast",
            "--json",
            "--output-path",
            output.as_ref(),
            "--",
            "--test-threads=1",
        ]
    };
    println!("+ cargo {}", args.join(" "));
    runner.stream_env(
        workspace,
        "cargo",
        &args,
        &[("OBK_BDD_REQUIRE_PINNED", "1")],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct StubRunner {
        version: Option<&'static str>,
        calls: RefCell<Vec<Vec<String>>>,
    }

    impl Runner for StubRunner {
        fn output(&self, _root: &Path, _program: &str, _arguments: &[&str]) -> BuildResult<String> {
            self.version
                .map(str::to_owned)
                .ok_or_else(|| "missing".into())
        }

        fn output_env(
            &self,
            root: &Path,
            program: &str,
            arguments: &[&str],
            _environment: &[(&str, &str)],
        ) -> BuildResult<String> {
            self.output(root, program, arguments)
        }

        fn stream_env(
            &self,
            _root: &Path,
            program: &str,
            arguments: &[&str],
            _environment: &[(&str, &str)],
        ) -> BuildResult<()> {
            let mut call = vec![program.to_owned()];
            call.extend(arguments.iter().map(|arg| (*arg).to_owned()));
            self.calls.borrow_mut().push(call);
            Ok(())
        }
    }

    #[test]
    fn detects_nextest_and_dispatches_workspace_and_gate_coverage() {
        let with_nextest = StubRunner {
            version: Some("cargo-nextest 0.9.148\n"),
            calls: RefCell::new(Vec::new()),
        };
        assert!(available(&with_nextest, Path::new(".")));
        run_workspace(&with_nextest, Path::new(".")).unwrap();
        run_gate_coverage(&with_nextest, Path::new("."), Path::new("cov.json")).unwrap();
        let calls = with_nextest.calls.borrow();
        assert_eq!(calls[0][1], "nextest");
        assert_eq!(calls[1][1..3], ["llvm-cov", "nextest"]);

        let without_nextest = StubRunner {
            version: None,
            calls: RefCell::new(Vec::new()),
        };
        assert!(!available(&without_nextest, Path::new(".")));
        run_gate_coverage(&without_nextest, Path::new("."), Path::new("cov.json")).unwrap();
        let fallback = without_nextest.calls.borrow();
        assert!(fallback[0].ends_with(&["--".into(), "--test-threads=1".into()]));
    }
}
