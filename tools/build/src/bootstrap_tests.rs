// SPDX-License-Identifier: GPL-2.0-only

use super::*;
use crate::{process::tests::FakeRunner, tree::tests::FixtureTree};

#[test]
fn tool_archives_are_pinned_for_all_six_hosts() {
    for os in ["linux", "macos", "windows"] {
        for arch in ["x86_64", "aarch64"] {
            let (_, checksum) = actionlint_asset(os, arch).unwrap();
            assert!(crate::release_config::hex_digest(checksum, 64));
        }
    }
    assert!(actionlint_asset("other", "x86_64").is_err());
}

#[test]
fn downloads_check_hashes_before_extraction() {
    let tree = FixtureTree::new();
    tree.put("archive", "fixture");
    let archive = tree.root().join("archive");
    let runner = FakeRunner::default();
    download(
        tree.root(),
        &runner,
        "https://example.test/tool",
        &sha256(&archive).unwrap(),
        &archive,
    )
    .unwrap();
    assert!(
        download(
            tree.root(),
            &runner,
            "https://example.test/tool",
            &"a".repeat(64),
            &archive
        )
        .is_err()
    );
    assert!(
        download(
            tree.root(),
            &runner,
            "http://example.test/tool",
            "",
            &archive
        )
        .is_err()
    );
}

#[derive(serde::Deserialize)]
struct CargoAliases {
    alias: std::collections::BTreeMap<String, String>,
}

#[test]
fn xtask_output_is_separate_from_the_workspace_it_builds() {
    let config: CargoAliases = toml::from_str(include_str!("../../../.cargo/config.toml")).unwrap();
    let arguments: Vec<&str> = config.alias["xtask"].split_whitespace().collect();
    let output = arguments
        .windows(2)
        .find(|pair| pair[0] == "--target-dir")
        .unwrap()[1];
    let output = std::path::Path::new(output);
    assert!(
        output.starts_with("target"),
        "bootstrap artifacts must remain ignored"
    );
    assert_ne!(
        output,
        std::path::Path::new("target"),
        "Windows locks the running executable"
    );
    assert!(
        arguments
            .windows(2)
            .any(|pair| pair == ["--package", "oblikovati-build"])
    );
}

#[test]
fn install_all_is_idempotent_when_pinned_tools_exist_and_sets_githooks() {
    let tree = FixtureTree::new();
    let runner = FakeRunner::default();
    runner.replies.borrow_mut().extend([
        Ok("kache 2.0.0\n".into()),
        Ok("1.7.7\n".into()),
        Ok("cargo-llvm-cov 0.9.1\n".into()),
        Ok("cargo-nextest 0.9.148\n".into()),
        Ok("4.0.5\n".into()),
        Ok("usage\n".into()),
        Ok(String::new()),
    ]);
    install_all(tree.root(), &runner).unwrap();
    let calls = runner.calls.borrow();
    assert!(
        calls
            .iter()
            .any(|c| c == &["git", "config", "core.hooksPath", ".githooks"])
    );
    assert!(!calls.iter().any(|c| c[0] == "curl"));
    assert!(!calls.iter().any(|c| c == &["npm", "ci"]));
}

#[test]
fn install_all_installs_missing_cargo_and_npm_tools() {
    let tree = FixtureTree::new();
    let runner = FakeRunner::default();
    runner.replies.borrow_mut().extend([
        Ok("kache 2.0.0\n".into()),
        Ok("1.7.7\n".into()),
        Err("missing llvm-cov".into()),
        Ok(String::new()),
        Err("missing nextest".into()),
        Ok(String::new()),
        Err("missing jscpd".into()),
        Err("missing md".into()),
        Ok(String::new()),
        Ok(String::new()),
    ]);
    install_all(tree.root(), &runner).unwrap();
    let calls = runner.calls.borrow();
    assert!(calls.iter().any(|c| c.starts_with(&[
        "cargo".into(),
        "install".into(),
        "cargo-llvm-cov".into()
    ])));
    assert!(calls.iter().any(|c| c.starts_with(&[
        "cargo".into(),
        "install".into(),
        "cargo-nextest".into()
    ])));
    assert!(calls.iter().any(|c| c == &["npm", "ci"]));
}
