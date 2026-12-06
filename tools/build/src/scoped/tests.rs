// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for crate-scoped and `--affected` inner-loop developer commands.

use super::{ResolvedCrate, commands::decide_xvfb, run};
use crate::{
    process::{BuildResult, Runner},
    tree::{tests::FixtureTree, write_text},
};
use std::{cell::RefCell, path::Path};

struct ScopedRunner {
    tree: FixtureTree,
    nextest: bool,
    changed: Vec<String>,
    calls: RefCell<Vec<Vec<String>>>,
}

impl Runner for ScopedRunner {
    fn output(&self, root: &Path, program: &str, arguments: &[&str]) -> BuildResult<String> {
        let mut call = vec![program.to_owned()];
        call.extend(arguments.iter().map(|s| (*s).to_owned()));
        self.calls.borrow_mut().push(call);
        match (program, arguments) {
            ("cargo", ["nextest", "--version"]) if self.nextest => {
                Ok("cargo-nextest 0.9.148\n".into())
            }
            ("cargo", ["nextest", "--version"]) => Err("missing".into()),
            ("cargo", ["metadata", ..]) => Ok(fixture_metadata(self.tree.root())),
            ("cargo", ["llvm-cov", ..]) => write_cov_report(root, arguments),
            ("git", ["rev-parse", "--verify", "--quiet", _]) => Ok("origin/rust-work\n".into()),
            ("git", ["merge-base", ..]) => Ok("deadbeef\n".into()),
            ("git", ["diff", "--name-only", "deadbeef"]) => Ok(self.changed.join("\n")),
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

fn write_cov_report(root: &Path, arguments: &[&str]) -> BuildResult<String> {
    let idx = arguments
        .iter()
        .position(|a| *a == "--output-path")
        .ok_or_else(|| "missing --output-path".to_owned())?;
    let json = serde_json::json!({
        "data": [{
            "files": [{
                "filename": root.join("crates/sketch/src/lib.rs"),
                "summary": {"lines": {"count": 100, "covered": 90}}
            }]
        }]
    });
    write_text(Path::new(arguments[idx + 1]), &json.to_string())?;
    Ok(String::new())
}

fn fixture_metadata(root: &Path) -> String {
    serde_json::json!({
        "workspace_root": root,
        "workspace_members": ["sketch", "head", "bdd"],
        "packages": [
            {
                "id": "sketch",
                "name": "oblikovati-sketch",
                "manifest_path": root.join("crates/sketch/Cargo.toml"),
                "license": "GPL-2.0-only",
                "targets": [],
                "dependencies": []
            },
            {
                "id": "head",
                "name": "oblikovati-head",
                "manifest_path": root.join("crates/head/Cargo.toml"),
                "license": "GPL-2.0-only",
                "targets": [],
                "dependencies": []
            },
            {
                "id": "bdd",
                "name": "oblikovati-bdd",
                "manifest_path": root.join("crates/bdd/Cargo.toml"),
                "license": "GPL-2.0-only",
                "targets": [],
                "dependencies": []
            }
        ]
    })
    .to_string()
}

fn make_fixture(nextest: bool, changed: &[&str]) -> ScopedRunner {
    let tree = FixtureTree::new();
    tree.put("LICENSE", "GPL-2.0-only\n");
    tree.put("Cargo.lock", "version = 4\n");
    tree.put(
        "Cargo.toml",
        "[workspace]\nmembers = [\"crates/sketch\", \"crates/head\"]\n",
    );
    tree.put("README.md", "# Oblikovati\n");
    tree.put("architecture/allowed-not-applicable.toml", "entries = []\n");
    tree.put(
        "crates/sketch/Cargo.toml",
        "[package]\nname = \"oblikovati-sketch\"\n[lints.rust]\nunused_crate_dependencies = \"deny\"\n",
    );
    tree.put(
        "crates/sketch/src/lib.rs",
        "// SPDX-License-Identifier: GPL-2.0-only\n",
    );
    tree.put(
        "crates/head/Cargo.toml",
        "[package]\nname = \"oblikovati-head\"\n[package.metadata.oblikovati]\nrequires-display = true\n",
    );
    tree.put(
        "crates/head/src/lib.rs",
        "// SPDX-License-Identifier: GPL-2.0-only\n",
    );
    tree.put(
        "crates/bdd/Cargo.toml",
        "[package]\nname = \"oblikovati-bdd\"\n",
    );
    tree.put(
        "crates/bdd/src/lib.rs",
        "// SPDX-License-Identifier: GPL-2.0-only\n",
    );
    ScopedRunner {
        tree,
        nextest,
        changed: changed.iter().map(|s| (*s).to_owned()).collect(),
        calls: RefCell::new(Vec::new()),
    }
}

#[test]
fn headless_commands_run_parallel_and_scoped_without_display() {
    let runner = make_fixture(true, &[]);
    run(
        runner.tree.root(),
        &runner,
        "test",
        &["-p", "oblikovati-sketch", "--unit", "--filter", "arc"],
    )
    .unwrap();
    run(
        runner.tree.root(),
        &runner,
        "test",
        &["-p", "oblikovati-sketch", "--doc"],
    )
    .unwrap();
    run(
        runner.tree.root(),
        &runner,
        "cov",
        &["-p", "oblikovati-sketch"],
    )
    .unwrap();
    run(
        runner.tree.root(),
        &runner,
        "dup",
        &["-p", "oblikovati-sketch"],
    )
    .unwrap();
    run(
        runner.tree.root(),
        &runner,
        "check",
        &["-p", "oblikovati-sketch"],
    )
    .unwrap();
    run(
        runner.tree.root(),
        &runner,
        "build",
        &["-p", "oblikovati-sketch"],
    )
    .unwrap();
    let calls = runner.calls.borrow();
    assert!(
        calls
            .iter()
            .any(|c| c.contains(&"nextest".into()) && c.contains(&"num-cpus".into()))
    );
    assert!(
        calls
            .iter()
            .any(|c| c.contains(&"llvm-cov".into()) && c.contains(&"oblikovati-sketch".into()))
    );
    assert!(
        calls
            .iter()
            .any(|c| c.contains(&"jscpd".into()) && c.contains(&"crates/sketch".into()))
    );
    drop(calls);
    assert!(
        run(
            runner.tree.root(),
            &runner,
            "check",
            &["-p", "unknown-crate"]
        )
        .is_err()
    );
    run(
        runner.tree.root(),
        &runner,
        "lint",
        &["-p", "oblikovati-sketch", "--fix"],
    )
    .unwrap();
    run(
        runner.tree.root(),
        &runner,
        "verify",
        &["-p", "oblikovati-sketch"],
    )
    .unwrap();
    let all_calls = runner.calls.borrow();
    assert!(all_calls.iter().any(|c| c.contains(&"--fix".into())));
    assert!(all_calls.iter().any(|c| c.contains(&"--doc".into())));
}

#[test]
fn affected_docs_only_skips_cargo_and_runs_docs_checks() {
    let runner = make_fixture(false, &["README.md"]);
    run(runner.tree.root(), &runner, "verify", &["--affected"]).unwrap();
    run(runner.tree.root(), &runner, "test", &["--affected"]).unwrap();
    let calls = runner.calls.borrow();
    assert!(
        calls
            .iter()
            .any(|c| c.contains(&"markdownlint-cli2".into()))
    );
    assert!(!calls.iter().any(|c| c.contains(&"clippy".into())));
    assert!(!calls.iter().any(|c| c.contains(&"llvm-cov".into())));

    let empty = make_fixture(false, &[]);
    run(empty.tree.root(), &empty, "verify", &["--affected"]).unwrap();
}

#[test]
fn mixed_crate_and_markdown_edits_run_changed_docs_and_skip_bdd() {
    let mixed = make_fixture(false, &["crates/sketch/src/lib.rs", "README.md"]);
    run(mixed.tree.root(), &mixed, "lint", &["--affected"]).unwrap();
    run(mixed.tree.root(), &mixed, "verify", &["--affected"]).unwrap();
    let calls = mixed.calls.borrow();
    assert!(calls.iter().any(|c| c.contains(&"clippy".into())));
    assert!(
        calls
            .iter()
            .any(|c| c.contains(&"markdownlint-cli2".into()) && c.contains(&"README.md".into()))
    );
    drop(calls);

    let bdd_only = make_fixture(false, &["crates/bdd/src/lib.rs"]);
    run(bdd_only.tree.root(), &bdd_only, "check", &["--affected"]).unwrap();
    let bdd_calls = bdd_only.calls.borrow();
    assert!(
        !bdd_calls
            .iter()
            .any(|c| c.contains(&"oblikovati-bdd".into()))
    );
    drop(bdd_calls);

    run(
        bdd_only.tree.root(),
        &bdd_only,
        "check",
        &["-p", "oblikovati-bdd"],
    )
    .unwrap();
    assert!(
        bdd_only
            .calls
            .borrow()
            .iter()
            .any(|c| c.contains(&"oblikovati-bdd".into()))
    );
}

#[test]
fn fallback_without_nextest_and_display_xvfb_policy_work_cleanly() {
    let runner = make_fixture(false, &["crates/sketch/src/lib.rs"]);
    run(
        runner.tree.root(),
        &runner,
        "test",
        &["--affected", "--integration"],
    )
    .unwrap();
    let calls = runner.calls.borrow();
    assert!(
        calls
            .iter()
            .any(|c| c.contains(&"--tests".into()) && !c.contains(&"--test-threads=1".into()))
    );

    let headless = ResolvedCrate {
        name: "oblikovati-sketch".into(),
        rel_dir: "crates/sketch".into(),
        requires_display: false,
    };
    let display = ResolvedCrate {
        name: "oblikovati-head".into(),
        rel_dir: "crates/head".into(),
        requires_display: true,
    };
    assert!(!decide_xvfb(&headless, true, false, false).unwrap());
    assert!(decide_xvfb(&display, true, false, true).unwrap());
    assert!(!decide_xvfb(&display, true, true, false).unwrap());
    assert!(decide_xvfb(&display, true, false, false).is_err());
}
