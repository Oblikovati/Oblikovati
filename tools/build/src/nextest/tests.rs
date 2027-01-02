// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for nextest sharded and tier-aware coverage execution.

use super::*;
use crate::display_broker::BrokerPlan;
use std::cell::RefCell;

struct StubRunner {
    version: Option<&'static str>,
    calls: RefCell<Vec<Vec<String>>>,
    envs: RefCell<Vec<Vec<(String, String)>>>,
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
        environment: &[(&str, &str)],
    ) -> BuildResult<()> {
        let mut call = vec![program.to_owned()];
        call.extend(arguments.iter().map(|arg| (*arg).to_owned()));
        self.calls.borrow_mut().push(call);
        self.envs.borrow_mut().push(
            environment
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect(),
        );
        Ok(())
    }
}

#[test]
fn detects_nextest_and_dispatches_workspace_and_gate_coverage() {
    let with_nextest = StubRunner {
        version: Some("cargo-nextest 0.9.148\n"),
        calls: RefCell::new(Vec::new()),
        envs: RefCell::new(Vec::new()),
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
        envs: RefCell::new(Vec::new()),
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
        envs: RefCell::new(Vec::new()),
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

#[test]
fn dispatches_tier_aware_headless_display_and_bdd_suites() {
    let runner = StubRunner {
        version: Some("cargo-nextest 0.9.148\n"),
        calls: RefCell::new(Vec::new()),
        envs: RefCell::new(Vec::new()),
    };
    let excludes = vec!["oblikovati-viewport".into(), "oblikovati-head".into()];
    run_headless_coverage(
        &runner,
        Path::new("."),
        Path::new("headless.json"),
        &excludes,
    )
    .unwrap();
    let broker = BrokerPlan {
        renderer_mode: "hardware".into(),
        display_mode: "managed-xvfb".into(),
        slots: 4,
        use_xvfb_wrapper: true,
        nextest_profile: Some("parallel-display-local".into()),
        env: vec![("XMODIFIERS".into(), "@im=none".into())],
    };
    run_display_coverage(
        Path::new("."),
        &runner,
        Path::new("."),
        Path::new("display.json"),
        &excludes,
        &broker,
    )
    .unwrap();
    run_bdd_suite(Path::new("."), &runner, Path::new("."), &broker).unwrap();
    run_headless_doctests(&runner, Path::new("."), &excludes).unwrap();
    run_display_doctests(Path::new("."), &runner, Path::new("."), &excludes, &broker).unwrap();
    let calls = runner.calls.borrow();
    assert!(
        calls[0]
            .windows(2)
            .any(|w| w == ["--test-threads", "num-cpus"])
    );
    assert!(
        calls[0]
            .windows(2)
            .any(|w| w == ["--exclude", "oblikovati-head"])
    );
    assert!(calls[1][0].ends_with("tools/with-xvfb.sh"));
    assert!(
        calls[1]
            .windows(2)
            .any(|w| w == ["-p", "oblikovati-viewport"])
    );
    assert!(
        calls[1]
            .windows(2)
            .any(|w| w == ["--test-threads", "num-cpus"])
    );
    assert!(calls[2].windows(2).any(|w| w == ["-p", "oblikovati-bdd"]));
    assert!(calls[3].contains(&"--doc".into()));
    assert!(
        calls[3]
            .windows(2)
            .any(|w| w == ["--exclude", "oblikovati-head"])
    );
    assert!(!calls[3].contains(&"--test-threads=1".into()));
    assert!(calls[4][0].ends_with("tools/with-xvfb.sh"));
    assert!(calls[4].contains(&"--doc".into()));
    assert!(
        calls[4]
            .windows(2)
            .any(|w| w == ["-p", "oblikovati-viewport"])
    );
    assert!(calls[4].ends_with(&["--".into(), "--test-threads=1".into()]));
}

#[test]
fn ci_native_requires_pinned_scenarios_and_forwards_partition() {
    let dir = tempfile::tempdir().unwrap();
    let runner = StubRunner {
        version: Some("cargo-nextest 0.9.148\n"),
        calls: RefCell::new(Vec::new()),
        envs: RefCell::new(Vec::new()),
    };
    run_workspace_ci_with_partition(&runner, dir.path(), Some("hash:2/4")).unwrap();
    let calls = runner.calls.borrow();
    let envs = runner.envs.borrow();
    assert!(!calls[0].contains(&"--exclude".to_owned()));
    assert!(!calls[0].contains(&"-E".to_owned()));
    assert!(calls[0].contains(&"--partition=hash:2/4".to_owned()));
    assert_eq!(envs[0], vec![("OBK_BDD_REQUIRE_PINNED".into(), "1".into())]);
}

#[test]
fn bdd_shard_requires_pinned_scenarios_and_forwards_partition() {
    let dir = tempfile::tempdir().unwrap();
    let with_nextest = StubRunner {
        version: Some("cargo-nextest 0.9.148\n"),
        calls: RefCell::new(Vec::new()),
        envs: RefCell::new(Vec::new()),
    };
    run_bdd_shard_with_partition(&with_nextest, dir.path(), Some("hash:3/4")).unwrap();
    let calls = with_nextest.calls.borrow();
    let envs = with_nextest.envs.borrow();
    assert_eq!(calls[0][1..3], ["nextest", "run"]);
    assert!(calls[0].windows(2).any(|w| w == ["-p", "oblikovati-bdd"]));
    assert!(calls[0].contains(&"--no-fail-fast".to_owned()));
    assert!(calls[0].contains(&"--partition=hash:3/4".to_owned()));
    assert_eq!(envs[0], vec![("OBK_BDD_REQUIRE_PINNED".into(), "1".into())]);

    let without_nextest = StubRunner {
        version: None,
        calls: RefCell::new(Vec::new()),
        envs: RefCell::new(Vec::new()),
    };
    run_bdd_shard_with_partition(&without_nextest, dir.path(), Some("hash:3/4")).unwrap();
    let fallback = without_nextest.calls.borrow();
    assert_eq!(fallback[0][1], "test");
    assert!(
        fallback[0]
            .windows(2)
            .any(|w| w == ["-p", "oblikovati-bdd"])
    );
    assert!(fallback[0].ends_with(&["--".into(), "--test-threads=1".into()]));
    assert_eq!(
        without_nextest.envs.borrow()[0],
        vec![("OBK_BDD_REQUIRE_PINNED".into(), "1".into())]
    );
}
