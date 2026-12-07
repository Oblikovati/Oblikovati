// SPDX-License-Identifier: GPL-2.0-only
//! Hermetic unit tests for the 4-stage fail-fast local gate orchestrator.

use super::*;
use crate::tree::tests::FixtureTree;
use std::cell::RefCell;

struct GateStub {
    tree: FixtureTree,
    help: crate::script_docs::tests::HelpSourceFixture,
    include_display: bool,
    include_bdd: bool,
    calls: RefCell<Vec<String>>,
    envs: RefCell<Vec<Vec<(String, String)>>>,
    fail_on: Option<&'static str>,
}

impl Runner for GateStub {
    fn output(&self, root: &Path, program: &str, arguments: &[&str]) -> BuildResult<String> {
        let cmd = format!("{program} {}", arguments.join(" "));
        self.calls.borrow_mut().push(cmd.clone());
        if let Some(needle) = self.fail_on
            && cmd.contains(needle)
        {
            return Err(format!("injected failure on {needle}"));
        }
        match (program, arguments) {
            ("cargo", ["metadata", "--locked", "--format-version", "1"]) => {
                Ok(self.help.metadata())
            }
            ("cargo", ["metadata", ..]) => Ok(self.workspace_metadata()),
            ("rustc", ["--version"]) => Ok("rustc 1.99.0 (fixture)\n".into()),
            ("kache", ["--version"]) => Ok("kache 2.0.0\n".into()),
            ("cargo", ["llvm-cov", "--version"]) => Ok("cargo-llvm-cov 0.9.1\n".into()),
            ("cargo", ["nextest", "--version"]) => Ok("cargo-nextest 0.9.148\n".into()),
            ("git", ["rev-parse", "--verify", "--quiet", _]) => Ok("origin/rust-work\n".into()),
            ("git", ["merge-base", ..]) => Ok("deadbeef\n".into()),
            ("git", ["rev-list", ..]) => Ok(String::new()),
            ("cargo", ["llvm-cov", ..]) => write_fixture_cov(root, arguments),
            (prog, args) if prog.ends_with("tools/with-xvfb.sh") => {
                if args.contains(&"llvm-cov") {
                    return write_fixture_cov(root, args);
                }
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
        self.envs.borrow_mut().push(
            environment
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect(),
        );
        self.output(root, program, arguments)
    }
}

impl GateStub {
    fn new(include_display: bool, include_bdd: bool, fail_on: Option<&'static str>) -> Self {
        let tree = FixtureTree::new();
        let help = crate::script_docs::tests::HelpSourceFixture::new(&tree);
        tree.put("LICENSE", "GPL-2.0-only\n");
        tree.put(
            "CHANGELOG.md",
            "# Changelog\n\n## [Unreleased]\n\n### Added\n- Fixture.\n",
        );
        tree.put("release.toml", include_str!("../../../../release.toml"));
        tree.put("Cargo.lock", include_str!("../../../../Cargo.lock"));
        tree.put("Cargo.toml", "[workspace]\nmembers = [\"crates/sketch\"]\n");
        tree.put("architecture/allowed-not-applicable.toml", "entries = []\n");
        tree.put(
            "tools/build/wasm-toolchain.toml",
            "[toolchain]\nchannel = \"nightly-2026-09-25\"\n",
        );
        tree.put(
            "target/quality/duplication/jscpd-report.json",
            r#"{"statistics":{"total":{"percentage":0.75}}}"#,
        );
        tree.put(
            "crates/sketch/Cargo.toml",
            "[package]\nname = \"oblikovati-sketch\"\n[lints.rust]\nunused_crate_dependencies = \"deny\"\n",
        );
        tree.put(
            "crates/sketch/src/lib.rs",
            "// SPDX-License-Identifier: GPL-2.0-only\n\
             impl CommandSlice for S {\n\
               fn command_descriptor(&self) {}\n\
               fn bindable_operations(&self) {}\n\
               fn command_bar_grammar(&self) {}\n\
               fn ui_panel_spec(&self) {}\n\
               fn start_tool(&self) {}\n\
               fn wire_handler(&self) {}\n\
             }\n\
             impl FeatureSlice for S {\n\
               fn codec(&self) {}\n\
               fn evaluate(&self) {}\n\
             }\n",
        );
        if include_display {
            tree.put(
                "crates/head/Cargo.toml",
                "[package]\nname = \"oblikovati-head\"\n[package.metadata.oblikovati]\nrequires-display = true\n",
            );
            tree.put(
                "crates/head/src/lib.rs",
                "// SPDX-License-Identifier: GPL-2.0-only\n",
            );
            tree.put("tools/with-xvfb.sh", "#!/bin/sh\n");
        }
        if include_bdd {
            tree.put(
                "crates/bdd/Cargo.toml",
                "[package]\nname = \"oblikovati-bdd\"\npublish = false\n[lints.rust]\nunsafe_code = \"forbid\"\nunused_crate_dependencies = \"deny\"\n",
            );
            tree.put(
                "crates/bdd/src/lib.rs",
                "// SPDX-License-Identifier: GPL-2.0-only\n",
            );
        }
        Self {
            tree,
            help,
            include_display,
            include_bdd,
            calls: RefCell::new(Vec::new()),
            envs: RefCell::new(Vec::new()),
            fail_on,
        }
    }

    fn workspace_metadata(&self) -> String {
        let root = self.tree.root();
        let mut members = vec!["sketch"];
        let mut packages = vec![serde_json::json!({
            "id": "sketch",
            "name": "oblikovati-sketch",
            "manifest_path": root.join("crates/sketch/Cargo.toml"),
            "license": "GPL-2.0-only",
            "targets": [],
            "dependencies": []
        })];
        if self.include_display {
            members.push("head");
            packages.push(serde_json::json!({
                "id": "head",
                "name": "oblikovati-head",
                "manifest_path": root.join("crates/head/Cargo.toml"),
                "license": "GPL-2.0-only",
                "targets": [],
                "dependencies": []
            }));
        }
        if self.include_bdd {
            members.push("bdd");
            packages.push(serde_json::json!({
                "id": "bdd",
                "name": "oblikovati-bdd",
                "manifest_path": root.join("crates/bdd/Cargo.toml"),
                "license": "GPL-2.0-only",
                "targets": [],
                "dependencies": []
            }));
        }
        serde_json::json!({
            "workspace_root": root,
            "workspace_members": members,
            "packages": packages
        })
        .to_string()
    }
}

fn write_fixture_cov(root: &Path, arguments: &[&str]) -> BuildResult<String> {
    let idx = arguments
        .iter()
        .position(|arg| *arg == "--output-path")
        .ok_or_else(|| "missing --output-path".to_owned())?;
    let json = serde_json::json!({
        "data": [{
            "files": [
                {
                    "filename": root.join("crates/sketch/src/lib.rs"),
                    "summary": {"lines": {"count": 100, "covered": 91}}
                },
                {
                    "filename": root.join("crates/head/src/runtime/mod.rs"),
                    "summary": {"lines": {"count": 100, "covered": 88}}
                }
            ]
        }]
    });
    write_text(Path::new(arguments[idx + 1]), &json.to_string())?;
    Ok(String::new())
}

#[test]
fn parses_args_and_jscpd_percentage_json() {
    let default = parse_args(&[]).unwrap();
    assert!(!default.software_vulkan && default.enforce_global_ratchets);
    let sw = parse_args(&["--software-vulkan"]).unwrap();
    assert!(sw.software_vulkan && sw.enforce_global_ratchets);
    assert!(parse_args(&["--unknown"]).is_err());
    assert_eq!(
        parse_jscpd_json(r#"{"statistics":{"total":{"percentage":1.426}}}"#),
        Some(1.43)
    );
    assert_eq!(parse_jscpd_json("not-json"), None);
}

#[test]
fn stage_0_static_failure_aborts_before_compiling_llvm_cov() {
    let stub = GateStub::new(true, false, Some("actionlint"));
    let opts = GateOptions {
        software_vulkan: false,
        git_base: Some("origin/rust-work".into()),
        enforce_global_ratchets: false,
    };
    let err = run_gate(stub.tree.root(), &stub, &opts).unwrap_err();
    assert!(err.contains("actionlint"), "{err}");
    let calls = stub.calls.borrow();
    assert!(
        !calls
            .iter()
            .any(|c| c.contains("llvm-cov nextest") || c.contains("llvm-cov --locked")),
        "Stage 0 failure must abort before running llvm-cov: {calls:?}"
    );
}

#[test]
fn four_stage_gate_runs_in_order_for_headless_display_and_bdd_crates() {
    let stub = GateStub::new(true, true, None);
    let opts = GateOptions {
        software_vulkan: false,
        git_base: Some("origin/rust-work".into()),
        enforce_global_ratchets: false,
    };
    let outcome = run_gate(stub.tree.root(), &stub, &opts).unwrap();
    for stage in [
        "stage_0_static",
        "stage_1_headless",
        "stage_2_display",
        "stage_3_bdd",
    ] {
        assert!(outcome.stage_durations_ms.contains_key(stage), "{stage}");
    }
    assert_eq!(
        outcome.crate_coverage_pct.get("oblikovati-sketch"),
        Some(&91.0)
    );
    assert_eq!(
        outcome.crate_coverage_pct.get("oblikovati-head"),
        Some(&88.0)
    );
    assert_eq!(
        outcome
            .crate_coverage_pct
            .get("oblikovati-head::src/runtime"),
        Some(&88.0)
    );
    assert_eq!(outcome.jscpd_duplication_pct, Some(0.75));

    let calls = stub.calls.borrow();
    let idx_actionlint = calls.iter().position(|c| c.contains("actionlint")).unwrap();
    let idx_wasm = calls
        .iter()
        .position(|c| c.contains("wasm32-unknown-unknown"))
        .unwrap();
    let idx_headless = calls
        .iter()
        .position(|c| c.contains("coverage-headless-0.json"))
        .unwrap();
    let idx_headless_doc = calls
        .iter()
        .position(|c| c.contains("--workspace") && c.contains("--doc"))
        .unwrap();
    let idx_display = calls
        .iter()
        .position(|c| c.contains("coverage-display-0.json"))
        .unwrap();
    let idx_display_doc = calls
        .iter()
        .position(|c| c.contains("-p oblikovati-head") && c.contains("--doc"))
        .unwrap();
    let idx_ledger = calls
        .iter()
        .position(|c| c.contains("behavior_cli.py check"))
        .unwrap();
    let idx_bdd = calls
        .iter()
        .position(|c| c.contains("-p oblikovati-bdd"))
        .unwrap();
    assert!(idx_actionlint < idx_wasm && idx_wasm < idx_headless);
    assert!(idx_headless < idx_headless_doc && idx_headless_doc < idx_display);
    assert!(idx_display < idx_display_doc && idx_display_doc < idx_ledger && idx_ledger < idx_bdd);
    assert!(calls[idx_headless].contains("--exclude oblikovati-head"));
    assert!(calls[idx_headless].contains("--exclude oblikovati-bdd"));
    assert!(calls[idx_headless].contains("--test-threads num-cpus"));
    assert!(calls[idx_headless_doc].contains("--exclude oblikovati-head"));
    assert!(calls[idx_headless_doc].contains("--exclude oblikovati-bdd"));
    assert!(!calls[idx_headless_doc].contains("--test-threads=1"));
    assert!(calls[idx_display].contains("-p oblikovati-head"));
    assert!(calls[idx_display_doc].ends_with("-- --test-threads=1"));
}

#[test]
fn headless_only_workspace_completes_stage_2_without_display_broker() {
    let stub = GateStub::new(false, false, None);
    let opts = GateOptions {
        software_vulkan: false,
        git_base: None,
        enforce_global_ratchets: false,
    };
    let outcome = run_gate(stub.tree.root(), &stub, &opts).unwrap();
    assert_eq!(outcome.renderer_mode, "none");
    assert_eq!(outcome.display_mode, "none");
    assert_eq!(outcome.display_slots, 0);
}
