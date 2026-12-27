// SPDX-License-Identifier: GPL-2.0-only
//! Hermetic unit tests for `cargo xtask pr-ready` and commit-bound gate receipts.

use super::*;
use crate::tree::{read_text, tests::FixtureTree};
use std::cell::RefCell;

struct PrReadyStub {
    tree: FixtureTree,
    help: crate::script_docs::tests::HelpSourceFixture,
    dirty_status: &'static str,
    ancestor_ok: bool,
    calls: RefCell<Vec<String>>,
}

impl Runner for PrReadyStub {
    fn output(&self, root: &Path, program: &str, arguments: &[&str]) -> BuildResult<String> {
        let cmd = format!("{program} {}", arguments.join(" "));
        self.calls.borrow_mut().push(cmd);
        match (program, arguments) {
            ("git", ["remote", "get-url", "origin"]) => {
                Ok("https://example.invalid/repo.git\n".into())
            }
            ("git", ["fetch", "origin"]) => Ok(String::new()),
            ("git", ["status", "--porcelain"]) => Ok(self.dirty_status.into()),
            ("git", ["ls-files", "--unmerged"]) => Ok(String::new()),
            ("git", ["rev-parse", "--verify", "HEAD"]) => Ok(format!("{}\n", "a".repeat(40))),
            ("git", ["rev-parse", "--verify", "HEAD^{tree}"]) => {
                Ok(format!("{}\n", "b".repeat(40)))
            }
            ("git", ["rev-parse", "--verify", "origin/rust-work"]) => {
                Ok(format!("{}\n", "c".repeat(40)))
            }
            ("git", ["merge-base", "--is-ancestor", ..]) if self.ancestor_ok => Ok(String::new()),
            ("git", ["merge-base", "--is-ancestor", ..]) => Err("not ancestor".into()),
            ("git", ["merge-base", "HEAD", _]) => Ok(format!("{}\n", "c".repeat(40))),
            ("git", ["rev-list", ..]) => Ok(String::new()),
            ("cargo", ["metadata", "--locked", "--format-version", "1"]) => {
                Ok(self.help.metadata())
            }
            ("cargo", ["metadata", ..]) => Ok(self.workspace_metadata()),
            ("rustc", ["--version"]) => Ok("rustc 1.101.0 (fixture)\n".into()),
            ("kache", ["--version"]) => Ok("kache 2.0.0\n".into()),
            ("cargo", ["llvm-cov", "--version"]) => Ok("cargo-llvm-cov 0.9.1\n".into()),
            ("cargo", ["nextest", "--version"]) => Ok("cargo-nextest 0.9.148\n".into()),
            ("cargo", ["llvm-cov", ..]) => write_cov(root, arguments),
            _ => Ok(String::new()),
        }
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
}

impl PrReadyStub {
    fn new(dirty_status: &'static str, ancestor_ok: bool) -> Self {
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
            "target/quality/duplication/jscpd-report.json",
            r#"{"statistics":{"total":{"percentage":0.42}}}"#,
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
        Self {
            tree,
            help,
            dirty_status,
            ancestor_ok,
            calls: RefCell::new(Vec::new()),
        }
    }

    fn workspace_metadata(&self) -> String {
        let root = self.tree.root();
        serde_json::json!({
            "workspace_root": root,
            "workspace_members": ["sketch"],
            "packages": [{
                "id": "sketch",
                "name": "oblikovati-sketch",
                "manifest_path": root.join("crates/sketch/Cargo.toml"),
                "license": "GPL-2.0-only",
                "targets": [],
                "dependencies": []
            }]
        })
        .to_string()
    }
}

fn write_cov(root: &Path, arguments: &[&str]) -> BuildResult<String> {
    let idx = arguments
        .iter()
        .position(|arg| *arg == "--output-path")
        .ok_or_else(|| "missing --output-path".to_owned())?;
    let json = serde_json::json!({
        "data": [{
            "files": [{
                "filename": root.join("crates/sketch/src/lib.rs"),
                "summary": {"lines": {"count": 100, "covered": 93}}
            }]
        }]
    });
    write_text(Path::new(arguments[idx + 1]), &json.to_string())?;
    Ok(String::new())
}

#[test]
fn parses_pr_ready_cli_flags_and_rejects_invalid_args() {
    let def = parse_args(&[]).unwrap();
    assert_eq!(def.base_ref, "origin/rust-work");
    assert!(!def.software_vulkan);

    let custom = parse_args(&["--base", "origin/rust", "--software-vulkan"]).unwrap();
    assert_eq!(custom.base_ref, "origin/rust");
    assert!(custom.software_vulkan);

    assert!(parse_args(&["--base"]).is_err());
    assert!(parse_args(&["--unknown"]).is_err());
}

#[test]
fn refuses_dirty_worktree_and_unmerged_base_ref() {
    let dirty = PrReadyStub::new(" M Cargo.toml\n", true);
    let opts = PrReadyOptions {
        base_ref: "origin/rust-work".into(),
        software_vulkan: false,
        enforce_global_ratchets: false,
    };
    assert!(
        run_with_options(dirty.tree.root(), &dirty, &opts)
            .unwrap_err()
            .contains("dirty")
    );

    let unmerged = PrReadyStub::new("", false);
    assert!(
        run_with_options(unmerged.tree.root(), &unmerged, &opts)
            .unwrap_err()
            .contains("does not contain origin/rust-work")
    );
}

#[test]
fn runs_pr_ready_and_writes_deterministic_commit_bound_receipt() {
    let stub = PrReadyStub::new("", true);
    let opts = PrReadyOptions {
        base_ref: "origin/rust-work".into(),
        software_vulkan: false,
        enforce_global_ratchets: false,
    };
    let receipt = run_with_options(stub.tree.root(), &stub, &opts).unwrap();
    assert_eq!(receipt.schema_version, 1);
    assert_eq!(receipt.head_commit, "a".repeat(40));
    assert_eq!(receipt.tree_sha, "b".repeat(40));
    assert_eq!(receipt.base_ref, "origin/rust-work");
    assert_eq!(receipt.base_commit, "c".repeat(40));
    assert_eq!(
        receipt.crate_coverage_pct.get("oblikovati-sketch"),
        Some(&93.0)
    );
    assert_eq!(receipt.jscpd_duplication_pct, Some(0.42));

    let raw = read_text(&stub.tree.root().join(RECEIPT_REL_PATH)).unwrap();
    let parsed: GateReceipt = serde_json::from_str(&raw).unwrap();
    assert_eq!(parsed, receipt);
    assert!(stub.calls.borrow().iter().any(|c| c == "git fetch origin"));
}
