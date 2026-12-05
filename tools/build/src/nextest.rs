// SPDX-License-Identifier: GPL-2.0-only

use crate::process::{BuildResult, Runner};
use std::path::Path;

pub(crate) const PARTITION_ENV: &str = "OBK_NEXTEST_PARTITION";

pub(crate) fn available(runner: &dyn Runner, workspace: &Path) -> bool {
    runner
        .output(workspace, "cargo", &["nextest", "--version"])
        .is_ok_and(|out| out.trim_start().starts_with("cargo-nextest "))
}

pub(crate) fn configured_partition() -> Option<String> {
    std::env::var(PARTITION_ENV)
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

pub(crate) fn is_secondary_partition(partition: Option<&str>) -> bool {
    let Some(spec) = partition else {
        return false;
    };
    let Some((_, fraction)) = spec.split_once(':') else {
        return false;
    };
    let Some((index, _)) = fraction.split_once('/') else {
        return false;
    };
    index != "1"
}

pub(crate) fn run_workspace(runner: &dyn Runner, workspace: &Path) -> BuildResult<()> {
    let partition = configured_partition();
    run_workspace_with_partition(runner, workspace, partition.as_deref())
}

fn run_workspace_with_partition(
    runner: &dyn Runner,
    workspace: &Path,
    partition: Option<&str>,
) -> BuildResult<()> {
    let mut owned = vec![
        "nextest".to_owned(),
        "run".to_owned(),
        "--locked".to_owned(),
        "--workspace".to_owned(),
        "--all-targets".to_owned(),
        "--all-features".to_owned(),
        "--no-fail-fast".to_owned(),
    ];
    if let Some(spec) = partition {
        owned.push(format!("--partition={spec}"));
    }
    let args: Vec<&str> = owned.iter().map(String::as_str).collect();
    println!("+ cargo {}", args.join(" "));
    runner.stream_env(workspace, "cargo", &args, &[])
}

pub(crate) fn run_gate_coverage(
    runner: &dyn Runner,
    workspace: &Path,
    report: &Path,
    exclude_bdd: bool,
) -> BuildResult<()> {
    let partition = configured_partition();
    run_gate_coverage_with_options(
        runner,
        workspace,
        report,
        partition.as_deref(),
        false,
        exclude_bdd,
    )
}

pub(crate) fn run_gate_coverage_lcov(
    runner: &dyn Runner,
    workspace: &Path,
    report: &Path,
    exclude_bdd: bool,
) -> BuildResult<()> {
    let partition = configured_partition();
    run_gate_coverage_with_options(
        runner,
        workspace,
        report,
        partition.as_deref(),
        true,
        exclude_bdd,
    )
}

fn run_gate_coverage_with_options(
    runner: &dyn Runner,
    workspace: &Path,
    report: &Path,
    partition: Option<&str>,
    lcov: bool,
    exclude_bdd: bool,
) -> BuildResult<()> {
    let output = report.to_string_lossy().into_owned();
    let format_flag = if lcov { "--lcov" } else { "--json" };
    let owned: Vec<String> = if available(runner, workspace) {
        let mut args = vec![
            "llvm-cov".to_owned(),
            "nextest".to_owned(),
            "--locked".to_owned(),
            "--workspace".to_owned(),
        ];
        if exclude_bdd {
            args.extend(["--exclude".to_owned(), "oblikovati-bdd".to_owned()]);
        }
        args.extend([
            "--all-targets".to_owned(),
            "--all-features".to_owned(),
            "--no-fail-fast".to_owned(),
            format_flag.to_owned(),
            "--output-path".to_owned(),
            output,
        ]);
        if let Some(spec) = partition {
            args.push(format!("--partition={spec}"));
        }
        args
    } else {
        let mut args = vec![
            "llvm-cov".to_owned(),
            "--locked".to_owned(),
            "--workspace".to_owned(),
        ];
        if exclude_bdd {
            args.extend(["--exclude".to_owned(), "oblikovati-bdd".to_owned()]);
        }
        args.extend([
            "--all-targets".to_owned(),
            "--all-features".to_owned(),
            "--no-fail-fast".to_owned(),
            format_flag.to_owned(),
            "--output-path".to_owned(),
            output,
            "--".to_owned(),
            "--test-threads=1".to_owned(),
        ]);
        args
    };
    let args: Vec<&str> = owned.iter().map(String::as_str).collect();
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
        run_workspace_with_partition(&with_nextest, Path::new("."), None).unwrap();
        run_gate_coverage_with_options(
            &with_nextest,
            Path::new("."),
            Path::new("cov.json"),
            None,
            false,
            false,
        )
        .unwrap();
        let calls = with_nextest.calls.borrow();
        assert_eq!(calls[0][1], "nextest");
        assert_eq!(calls[1][1..3], ["llvm-cov", "nextest"]);

        let without_nextest = StubRunner {
            version: None,
            calls: RefCell::new(Vec::new()),
        };
        assert!(!available(&without_nextest, Path::new(".")));
        run_gate_coverage_with_options(
            &without_nextest,
            Path::new("."),
            Path::new("cov.json"),
            None,
            false,
            true,
        )
        .unwrap();
        let fallback = without_nextest.calls.borrow();
        assert!(fallback[0].ends_with(&["--".into(), "--test-threads=1".into()]));
        assert!(
            fallback[0]
                .windows(2)
                .any(|w| w == ["--exclude", "oblikovati-bdd"])
        );
    }

    #[test]
    fn forwards_partition_and_lcov_flags_when_configured() {
        let with_nextest = StubRunner {
            version: Some("cargo-nextest 0.9.148\n"),
            calls: RefCell::new(Vec::new()),
        };
        run_workspace_with_partition(&with_nextest, Path::new("."), Some("hash:2/4")).unwrap();
        run_gate_coverage_with_options(
            &with_nextest,
            Path::new("."),
            Path::new("shard-2.lcov"),
            Some("hash:2/4"),
            true,
            true,
        )
        .unwrap();
        let calls = with_nextest.calls.borrow();
        assert!(calls[0].contains(&"--partition=hash:2/4".to_owned()));
        assert!(calls[1].contains(&"--lcov".to_owned()));
        assert!(calls[1].contains(&"--partition=hash:2/4".to_owned()));
        assert!(
            calls[1]
                .windows(2)
                .any(|w| w == ["--exclude", "oblikovati-bdd"])
        );
        assert!(!is_secondary_partition(None));
        assert!(!is_secondary_partition(Some("hash:1/4")));
        assert!(is_secondary_partition(Some("hash:2/4")));
    }
}
