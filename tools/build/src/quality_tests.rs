// SPDX-License-Identifier: GPL-2.0-only

use super::*;
use crate::{
    cargo_tree::tests::package, process::tests::FakeRunner, tree::tests::FixtureTree,
    tree::write_text,
};

#[test]
fn gui_command_builds_only_the_desktop_binary() {
    let runner = FakeRunner::default();
    gui(Path::new("."), &runner).unwrap();
    assert_eq!(
        runner.calls.borrow()[0],
        [
            "cargo",
            "build",
            "--locked",
            "--package",
            "oblikovati-head",
            "--bin",
            "oblikovati"
        ]
    );
}

#[test]
fn command_plan_tests_all_targets_and_docs_with_locked_dependencies() {
    let runner = FakeRunner::default();
    for task in ["build", "test", "lint"] {
        workspace_command(&runner, Path::new("."), task).unwrap();
    }
    let calls = runner.calls.borrow();
    assert_eq!(calls.len(), 5);
    assert!(calls[0].contains(&"--all-targets".into()));
    assert!(calls[1].ends_with(&["--".into(), "--test-threads=1".into()]));
    assert!(calls[2].contains(&"--doc".into()));
    assert!(!calls[2].contains(&"--test-threads=1".into()));
    assert!(calls[4].contains(&"warnings".into()));
    assert!(workspace_command(&runner, Path::new("."), "skip").is_err());
}

#[test]
fn workspace_tests_run_headless_gui_in_parallel_and_display_crates_serially() {
    let tree = FixtureTree::new();
    tree.put("Cargo.toml", "[package]\nname = \"fixture\"\n");
    tree.put(
        "viewport/Cargo.toml",
        "[package]\nname = \"oblikovati-viewport\"\n[package.metadata.oblikovati]\nrequires-display = true\n",
    );
    let mut gui = package(&tree);
    gui.name = "oblikovati-gui".into();
    let mut viewport = package(&tree);
    viewport.name = "oblikovati-viewport".into();
    viewport.manifest_path = tree.root().join("viewport/Cargo.toml");
    let workspace = Metadata {
        workspace_root: tree.root().into(),
        workspace_members: vec!["oblikovati-gui".into(), "oblikovati-viewport".into()],
        packages: vec![gui, viewport],
    };
    let runner = FakeRunner::default();
    workspace_tests(&runner, &workspace).unwrap();
    let calls = runner.calls.borrow();
    assert_eq!(calls.len(), 4);
    assert_eq!(calls[0], ["cargo", "nextest", "--version"]);
    assert!(calls[1].contains(&"--exclude".into()));
    assert!(calls[1].contains(&"oblikovati-viewport".into()));
    assert!(!calls[1].contains(&"oblikovati-gui".into()));
    assert!(!calls[1].contains(&"--test-threads=1".into()));
    assert!(calls[2].contains(&"--package".into()));
    assert!(calls[2].contains(&"oblikovati-viewport".into()));
    assert!(calls[2].ends_with(&["--".into(), "--test-threads=1".into()]));
    assert!(calls[3].contains(&"--doc".into()));
    assert!(!calls[3].contains(&"--test-threads=1".into()));
}

#[test]
fn one_untested_crate_fails_even_when_another_has_full_coverage() {
    let tree = FixtureTree::new();
    let mut workspace = Metadata {
        workspace_root: tree.root().into(),
        workspace_members: vec!["fixture".into()],
        packages: vec![package(&tree)],
    };
    let report = |covered| {
        serde_json::json!({"data":[{"files":[{"filename":tree.root().join("src/lib.rs"), "summary":{"lines":{"count":100,"covered":covered}}}]}]}).to_string()
    };
    assert!(check_coverage(&report(81), &workspace).is_ok());
    assert!(check_coverage(&report(80), &workspace).is_err());
    let mut untested = package(&tree);
    untested.name = "untested".into();
    untested.manifest_path = tree.root().join("nested/Cargo.toml");
    workspace.packages.push(untested);
    assert!(
        check_coverage(&report(100), &workspace)
            .unwrap_err()
            .contains("untested")
    );
    assert!(check_coverage("invalid", &workspace).is_err());

    let remapped = serde_json::json!({
        "data": [{
            "files": [
                {"filename": "/src/src/lib.rs", "summary": {"lines": {"count": 100, "covered": 85}}},
                {"filename": tree.root().join("src/lib.rs"), "summary": {"lines": {"count": 100, "covered": 0}}},
                {"filename": "/src/nested/src/lib.rs", "summary": {"lines": {"count": 100, "covered": 90}}},
                {"filename": "/src/src/tests.rs", "summary": {"lines": {"count": 100, "covered": 0}}}
            ]
        }]
    })
    .to_string();
    assert!(check_coverage(&remapped, &workspace).is_ok());
}

#[test]
fn missing_required_display_and_wrong_tools_fail_by_name() {
    let tree = FixtureTree::new();
    tree.put(
        "Cargo.toml",
        "[package.metadata.oblikovati]\nrequires-display = true",
    );
    let workspace = Metadata {
        workspace_root: tree.root().into(),
        workspace_members: vec!["fixture".into()],
        packages: vec![package(&tree)],
    };
    assert!(
        check_display(&[workspace], true, false)
            .unwrap_err()
            .contains("DISPLAY")
    );
    let runner = FakeRunner::default();
    assert!(require_tool(&runner, tree.root(), "rustc", &["--version"], "1.101.0").is_err());
}

struct GateRunner {
    tree: FixtureTree,
    help: crate::script_docs::tests::HelpSourceFixture,
    calls: std::cell::RefCell<Vec<String>>,
    environments: std::cell::RefCell<Vec<Vec<(String, String)>>>,
    failing_commands: Vec<(&'static str, &'static str)>,
}

impl Runner for GateRunner {
    fn output(&self, root: &Path, program: &str, arguments: &[&str]) -> BuildResult<String> {
        let command = format!("{program} {}", arguments.join(" "));
        self.calls.borrow_mut().push(command.clone());
        if let Some((_, error)) = self
            .failing_commands
            .iter()
            .find(|(key, _)| command.contains(key))
        {
            return Err((*error).into());
        }
        match (program, arguments) {
            ("cargo", ["metadata", "--locked", "--format-version", "1"]) => Ok(self.help.metadata()),
            ("cargo", ["metadata", ..]) => Ok(serde_json::json!({"workspace_root": self.tree.root(), "workspace_members":["fixture"], "packages":[{"id":"fixture","name":"fixture","manifest_path":self.tree.root().join("Cargo.toml"),"license":"GPL-2.0-only","targets":[],"dependencies":[]}]}).to_string()),
            ("rustc", _) => Ok("rustc 1.101.0 (fixture)".into()),
            ("kache", ["--version"]) => Ok("kache 2.0.0".into()),
            ("cargo", ["llvm-cov", "--version"]) => Ok("cargo-llvm-cov 0.9.1".into()),
            ("cargo", ["llvm-cov", ..]) => {
                let index = arguments.iter().position(|value| *value == "--output-path").unwrap();
                let report = serde_json::json!({"data":[{"files":[{"filename":root.join("src/lib.rs"),"summary":{"lines":{"count":100,"covered":90}}}]}]});
                write_text(Path::new(arguments[index + 1]), &report.to_string())?;
                Ok(String::new())
            }
            _ => Ok(String::new()),
        }
    }

    fn output_env(
        &self,
        root: &Path,
        program: &str,
        arguments: &[&str],
        environment: &[(&str, &str)],
    ) -> BuildResult<String> {
        self.environments.borrow_mut().push(
            environment
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        );
        self.output(root, program, arguments)
    }
}

#[test]
fn quality_helpers_run_lint_test_ledger_and_repository_checks() {
    let runner = gate_fixture();
    gate_tool_versions(runner.tree.root(), &runner).unwrap();
    gate_behavior_ledger(runner.tree.root(), &runner).unwrap();
    gate_repository_checks(runner.tree.root(), &runner).unwrap();
    run(runner.tree.root(), &runner, "lint").unwrap();
    run(runner.tree.root(), &runner, "test").unwrap();
    let calls = runner.calls.borrow();
    for fragment in [
        "archguard",
        "behavior_cli.py check",
        "required Python 3.11",
        "--doc",
        "markdownlint-cli2",
        "actionlint",
        "jscpd",
        "git diff --check",
    ] {
        assert!(
            calls.iter().any(|call| call.contains(fragment)),
            "{fragment}"
        );
    }
    assert_eq!(
        calls
            .iter()
            .any(|call| call.contains("unittest discover -s tools/bdd")),
        cfg!(target_os = "linux")
    );
    assert!(
        runner
            .environments
            .borrow()
            .iter()
            .any(|env| env.contains(&("PYTHONUTF8".into(), "1".into())))
    );
}

#[test]
fn gate_test_command_requires_pinned_scenarios() {
    let runner = gate_fixture();
    execute_gate_tests(&runner, runner.tree.root(), &["cargo", "test"]).unwrap();
    assert!(
        runner
            .environments
            .borrow()
            .iter()
            .any(|env| env.contains(&("OBK_BDD_REQUIRE_PINNED".into(), "1".into())))
    );
}

#[test]
fn native_tests_stream_serial_results_and_return_failures() {
    let mut runner = gate_fixture();
    runner
        .failing_commands
        .push(("cargo test", "native test failed"));
    let result = execute_tests(&runner, runner.tree.root(), &["cargo", "test"]);
    assert_eq!(result.unwrap_err(), "native test failed");
    assert_eq!(*runner.calls.borrow(), ["cargo test -- --test-threads=1"]);
    let environments = runner.environments.borrow();
    assert_eq!(environments.len(), 1);
    assert!(environments[0].is_empty());
}

#[test]
fn record_gate_failure_collects_stage_errors_and_repository_checks_propagate_jscpd() {
    let mut runner = gate_fixture();
    runner.failing_commands = vec![("jscpd", "duplication exceeds limit")];
    let mut failures = Vec::new();
    record_gate_failure(
        &mut failures,
        "Repository checks",
        gate_repository_checks(runner.tree.root(), &runner),
    );
    assert_eq!(failures, ["Repository checks"]);
    let calls = runner.calls.borrow();
    assert!(calls.iter().any(|call| call.contains("markdownlint-cli2")));
    assert!(calls.iter().any(|call| call.contains("jscpd")));
}

#[test]
fn local_gate_refuses_stale_api_and_kernel_pins_before_external_checks() {
    let tree = FixtureTree::new();
    tree.put("Cargo.lock", include_str!("../../../Cargo.lock"));
    let runner = FakeRunner::default();
    for owner in ["api", "kernel"] {
        write_stale_pin(&tree, owner);
        let error = crate::gate_stages::run(tree.root(), &runner, &[]).unwrap_err();
        assert!(
            error.contains("locked") && error.contains(&"0".repeat(40)),
            "{error}"
        );
        assert!(runner.calls.borrow().is_empty());
    }
}

fn gate_fixture() -> GateRunner {
    let tree = FixtureTree::new();
    let help = crate::script_docs::tests::HelpSourceFixture::new(&tree);
    let runner = GateRunner {
        tree,
        help,
        calls: std::cell::RefCell::new(Vec::new()),
        environments: std::cell::RefCell::new(Vec::new()),
        failing_commands: Vec::new(),
    };
    for name in ["Cargo.toml", "LICENSE"] {
        runner.tree.put(name, "fixture");
    }
    runner.tree.put("Cargo.toml", "[package]\nname = 'fixture'");
    runner
        .tree
        .put("release.toml", include_str!("../../../release.toml"));
    runner
        .tree
        .put("Cargo.lock", include_str!("../../../Cargo.lock"));
    runner
}

fn write_stale_pin(tree: &FixtureTree, owner: &str) {
    let mut config = toml::from_str::<crate::release_config::ReleaseConfig>(include_str!(
        "../../../release.toml"
    ))
    .unwrap();
    let pin = if owner == "api" {
        &mut config.api
    } else {
        &mut config.kernel
    };
    pin.revision = "0".repeat(40);
    tree.put("release.toml", &toml::to_string(&config).unwrap());
}

#[cfg(unix)]
mod xvfb_wrapper {
    use std::{os::unix::fs::PermissionsExt, path::Path, process::Command};

    struct XvfbRunFake(tempfile::TempDir);
    impl XvfbRunFake {
        fn new() -> Self {
            let directory = tempfile::tempdir().unwrap();
            let executable = directory.path().join("xvfb-run");
            std::fs::write(
                &executable,
                "#!/bin/sh\nprintf '%s\\n' \"$XMODIFIERS\" \"$@\"\nexit 37\n",
            )
            .unwrap();
            std::fs::set_permissions(executable, std::fs::Permissions::from_mode(0o755)).unwrap();
            Self(directory)
        }
        fn path(&self) -> &Path {
            self.0.path()
        }
    }

    fn wrapper() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/with-xvfb.sh")
    }

    #[test]
    fn xvfb_wrapper_provides_a_large_screen_and_preserves_arguments_and_status() {
        let fake = XvfbRunFake::new();
        let result = Command::new(wrapper())
            .env("PATH", fake.path())
            .env("XMODIFIERS", "@im=ibus")
            .args(["example command", "two words"])
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(37));
        assert_eq!(
            String::from_utf8(result.stdout).unwrap(),
            "@im=none\n-a\n-s\n-screen 0 1920x1080x24 -r -noreset\nexample command\ntwo words\n"
        );
    }

    #[test]
    fn managed_xvfb_names_missing_window_manager_dependencies() {
        let fake = XvfbRunFake::new();
        let result = Command::new(wrapper())
            .env("PATH", fake.path())
            .args(["--window-manager", "gate"])
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&result.stderr).contains("requires Openbox and xprop"));
    }

    #[test]
    fn xvfb_wrapper_names_missing_command_and_missing_dependency() {
        let directory = tempfile::tempdir().unwrap();
        let no_command = Command::new(wrapper())
            .env("PATH", directory.path())
            .output()
            .unwrap();
        assert_eq!(no_command.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&no_command.stderr).contains("expected a command"));
        let no_xvfb = Command::new(wrapper())
            .env("PATH", directory.path())
            .arg("gate")
            .output()
            .unwrap();
        assert_eq!(no_xvfb.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&no_xvfb.stderr).contains("xvfb-run is missing"));
    }
}
