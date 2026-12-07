// SPDX-License-Identifier: GPL-2.0-only
//! Hermetic unit tests for `cargo xtask wasm-tools`, `wasm-check`, `wasm-build`, and `wasm-package`.

use super::*;
use crate::{process::tests::FakeRunner, tree::tests::FixtureTree};

#[test]
fn parses_pinned_channel_and_rejects_missing_channel() {
    let tree = FixtureTree::new();
    tree.put(
        WASM_TOOLCHAIN_PATH,
        "[toolchain]\nchannel = \"nightly-2026-09-25\"\n",
    );
    assert_eq!(pinned_channel(tree.root()).unwrap(), "nightly-2026-09-25");

    tree.put(WASM_TOOLCHAIN_PATH, "[toolchain]\nprofile = \"minimal\"\n");
    assert!(pinned_channel(tree.root()).is_err());
}

#[test]
fn wasm_check_and_build_invoke_expected_commands() {
    let tree = FixtureTree::new();
    tree.put(
        WASM_TOOLCHAIN_PATH,
        "[toolchain]\nchannel = \"nightly-2026-09-25\"\n",
    );
    let runner = FakeRunner::default();
    runner
        .replies
        .borrow_mut()
        .extend([Ok(String::new()), Ok(String::new()), Ok(String::new())]);
    check(tree.root(), &runner).unwrap();
    build(tree.root(), &runner).unwrap();
    let calls = runner.calls.borrow();
    assert_eq!(calls.len(), 3);
    assert!(calls[0].join(" ").contains("+nightly-2026-09-25"));
    assert!(calls[0].join(" ").contains("--exclude oblikovati-build"));
    assert!(calls[1].join(" ").contains("-p oblikovati-web"));
    assert!(calls[2].join(" ").contains("wasm-bindgen"));
}

#[test]
fn wasm_package_stages_assets_and_creates_archive() {
    let tree = FixtureTree::new();
    tree.put(
        WASM_TOOLCHAIN_PATH,
        "[toolchain]\nchannel = \"nightly-2026-09-25\"\n",
    );
    tree.put("release.toml", include_str!("../../../../release.toml"));
    tree.put("LICENSE", "GPL-2.0-only\n");
    for asset in WEB_ASSETS {
        tree.put(&format!("web/{asset}"), "content\n");
    }
    tree.put(
        "web/pkg/oblikovati_web.js",
        "export default function() {}\n",
    );
    let runner = FakeRunner::default();
    runner
        .replies
        .borrow_mut()
        .extend([Ok(String::new()), Ok(String::new()), Ok("a".repeat(40))]);
    package(tree.root(), &runner, "0.166.0.0").unwrap();
    assert!(
        tree.root()
            .join("dist/oblikovati-rust-web-0.166.0.0-wasm32-webgpu.tar.gz")
            .is_file()
    );
    assert!(package(tree.root(), &runner, "bad-version").is_err());
}

#[test]
fn wasm_tools_resolves_all_platforms_skips_installed_and_installs_missing() {
    for (os, arch) in [
        ("linux", "x86_64"),
        ("linux", "aarch64"),
        ("macos", "x86_64"),
        ("macos", "aarch64"),
        ("windows", "x86_64"),
        ("windows", "aarch64"),
    ] {
        let (dir, archive, digest) = tools::wasi_sdk_asset(os, arch).unwrap();
        assert!(dir.starts_with("wasi-sdk-34.0-"));
        assert!(archive.ends_with(".tar.gz"));
        assert_eq!(digest.len(), 64);
    }
    assert!(tools::wasi_sdk_asset("freebsd", "x86_64").is_err());

    let tree = FixtureTree::new();
    let cache = tree.root().join(".cache/oblikovati");
    let sdk = cache.join("wasi-sdk-34.0-x86_64-linux");
    std::fs::create_dir_all(sdk.join("bin")).unwrap();
    std::fs::write(sdk.join("bin/clang++"), b"").unwrap();

    let env_home = |k: &str| (k == "HOME").then(|| tree.root().display().to_string());
    assert_eq!(
        tools::find_cached_wasi_sdk("linux", "x86_64", &env_home),
        Some(sdk.clone())
    );
    let runner = FakeRunner::default();
    assert_eq!(
        tools::ensure_wasi_sdk(tree.root(), &runner, "linux", "x86_64", &cache).unwrap(),
        sdk
    );
    assert!(runner.calls.borrow().is_empty());

    let r_install = FakeRunner::default();
    r_install.replies.borrow_mut().extend([
        Err("missing".into()),
        Err("missing".into()),
        Ok(String::new()),
        Err("missing".into()),
        Ok(String::new()),
    ]);
    tools::ensure_nightly_toolchain(tree.root(), &r_install, "nightly-2026-09-25").unwrap();
    tools::ensure_wasm_bindgen(tree.root(), &r_install).unwrap();
    let calls = r_install.calls.borrow();
    assert!(
        calls
            .iter()
            .any(|c| c.contains(&"nightly-2026-09-25".into()) && c.contains(&"rust-src".into()))
    );
    assert!(
        calls
            .iter()
            .any(|c| c.contains(&"wasm-bindgen-cli".into()) && c.contains(&"0.2.130".into()))
    );
    assert!(install_tools(tree.root(), &FakeRunner::default(), &["--bad"]).is_err());

    tree.put(
        WASM_TOOLCHAIN_PATH,
        "[toolchain]\nchannel = \"nightly-2026-09-25\"\n",
    );
    let (host_dir, _, _) =
        tools::wasi_sdk_asset(std::env::consts::OS, std::env::consts::ARCH).unwrap();
    let host_sdk = cache.join(host_dir);
    std::fs::create_dir_all(host_sdk.join("bin")).unwrap();
    let clang_cxx = if cfg!(windows) {
        "bin/clang++.exe"
    } else {
        "bin/clang++"
    };
    std::fs::write(host_sdk.join(clang_cxx), b"").unwrap();
    let r_check = FakeRunner::default();
    r_check.replies.borrow_mut().extend([
        Ok("wasm32-unknown-unknown\n".into()),
        Ok("rust-src\n".into()),
    ]);
    tools::install_all_with_cache(tree.root(), &r_check, &cache, true).unwrap();
    assert!(
        !r_check
            .calls
            .borrow()
            .iter()
            .any(|c| c.iter().any(|a| a.contains("wasm-bindgen")))
    );
}
