// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for crate-scoped and `--affected` inner-loop developer commands.

use super::{
    ResolvedCrate, args,
    commands::{build_test_args, display_plan_on},
    run,
};
use crate::{
    display_broker::{HostCapabilities, detect_host},
    process::{BuildResult, Runner, SystemRunner},
    tree::{tests::FixtureTree, write_text},
};
use std::{
    cell::RefCell,
    path::{Path, PathBuf},
};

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

struct LiveScopedRunner {
    repo_root: PathBuf,
    changed: Vec<String>,
    cov_rel_file: String,
    calls: RefCell<Vec<Vec<String>>>,
}

impl Runner for LiveScopedRunner {
    fn output(&self, root: &Path, program: &str, arguments: &[&str]) -> BuildResult<String> {
        let mut call = vec![program.to_owned()];
        call.extend(arguments.iter().map(|s| (*s).to_owned()));
        self.calls.borrow_mut().push(call);
        match (program, arguments) {
            ("cargo", ["metadata", ..]) => SystemRunner.output(root, program, arguments),
            ("cargo", ["nextest", "--version"]) => Err("missing".into()),
            ("cargo", ["llvm-cov", ..]) => {
                write_cov_for_file(&self.repo_root, &self.cov_rel_file, arguments)
            }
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

fn live_repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn make_live_runner(changed: &[&str], cov_rel_file: &str) -> LiveScopedRunner {
    LiveScopedRunner {
        repo_root: live_repo_root(),
        changed: changed.iter().map(|s| (*s).to_owned()).collect(),
        cov_rel_file: cov_rel_file.to_owned(),
        calls: RefCell::new(Vec::new()),
    }
}

fn write_cov_for_file(root: &Path, rel_file: &str, arguments: &[&str]) -> BuildResult<String> {
    let idx = arguments
        .iter()
        .position(|a| *a == "--output-path")
        .ok_or_else(|| "missing --output-path".to_owned())?;
    let json = serde_json::json!({
        "data": [{
            "files": [{
                "filename": root.join(rel_file),
                "summary": {"lines": {"count": 100, "covered": 90}}
            }]
        }]
    });
    write_text(Path::new(arguments[idx + 1]), &json.to_string())?;
    Ok(String::new())
}

fn write_cov_report(root: &Path, arguments: &[&str]) -> BuildResult<String> {
    write_cov_for_file(root, "crates/sketch/src/lib.rs", arguments)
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
    let live = make_live_runner(&[], "crates/foundation/src/lib.rs");
    run(
        &live.repo_root,
        &live,
        "lint",
        &["-p", "oblikovati-foundation", "--fix"],
    )
    .unwrap();
    run(
        &live.repo_root,
        &live,
        "verify",
        &["-p", "oblikovati-foundation"],
    )
    .unwrap();
    let _ = std::fs::remove_file(
        live.repo_root
            .join("target/quality/coverage-oblikovati-foundation.json"),
    );
    let all_calls = live.calls.borrow();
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
    let mixed = make_live_runner(
        &["crates/web/src/lib.rs", "README.md"],
        "crates/web/src/lib.rs",
    );
    run(&mixed.repo_root, &mixed, "lint", &["--affected"]).unwrap();
    run(&mixed.repo_root, &mixed, "verify", &["--affected"]).unwrap();
    let _ = std::fs::remove_file(
        mixed
            .repo_root
            .join("target/quality/coverage-oblikovati-web.json"),
    );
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
fn fallback_without_nextest_runs_the_integration_tests_in_parallel() {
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
}

/// Only the window tests of a display crate wait for a display (#4405).
#[test]
fn a_display_crate_runs_its_tests_in_parallel() {
    let pkg = ResolvedCrate {
        name: "oblikovati-head".into(),
        rel_dir: "crates/head".into(),
        requires_display: true,
    };
    let options = args::parse("test", &["-p", "oblikovati-head"]).unwrap();
    let args = build_test_args(&pkg, &options, true);
    assert!(
        args.ends_with(&["--test-threads".into(), "num-cpus".into()]),
        "{args:?}"
    );
}

/// All targets of the step crate are 20 programs, and one of them is enough here (#4429).
#[test]
fn one_test_program_is_built_without_the_other_targets() {
    let runner = make_fixture(true, &[]);
    let arguments = ["-p", "oblikovati-sketch", "--test", "wire_tests"];
    run(runner.tree.root(), &runner, "test", &arguments).unwrap();
    let calls = runner.calls.borrow();
    let builds: Vec<_> = calls
        .iter()
        .filter(|call| call.contains(&"--locked".into()) && !call.contains(&"metadata".into()))
        .collect();
    assert_eq!(builds.len(), 1, "{builds:?}");
    assert!(builds[0].windows(2).any(|w| w == ["--test", "wire_tests"]));
    assert!(!builds[0].contains(&"--all-targets".into()), "{builds:?}");
}

/// A display test must not open windows on the desktop of the user (#4406).
#[test]
fn display_tests_get_a_private_display_unless_the_developer_gives_the_desktop() {
    let mut host = detect_host(Path::new("/"));
    host.is_linux = true;
    host.has_display = true;
    host.active_xvfb_slots = None;
    host.has_xvfb_stack = true;
    let plan = |host: &HostCapabilities, options: &[&str]| {
        let arguments = [&["-p", "oblikovati-head", "--filter", "live"], options].concat();
        display_plan_on(host, &args::parse("test", &arguments).unwrap())
    };
    let desktop = plan(&host, &["--desktop"]).unwrap();
    assert_eq!(desktop.display_mode, "native-desktop");
    assert!(
        desktop
            .env
            .contains(&("OBK_BDD_USE_DESKTOP".into(), "1".into()))
    );
    let private = plan(&host, &[]).unwrap();
    assert!(private.use_xvfb_wrapper, "{private:?}");
    host.has_xvfb_stack = false;
    let refusal = plan(&host, &[]).unwrap_err();
    assert!(refusal.contains("--desktop"), "{refusal}");
}
