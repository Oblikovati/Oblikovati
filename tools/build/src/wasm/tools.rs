// SPDX-License-Identifier: GPL-2.0-only
//! Self-contained WebAssembly toolchain installer (`cargo xtask wasm-tools`).

use super::{WASM_TARGET, pinned_channel};
use crate::{
    bootstrap::download,
    process::{BuildResult, Runner, execute},
};
use std::{
    fs,
    path::{Path, PathBuf},
};

/// Pinned WASI SDK version providing `clang++` and the `wasm32-wasip1-threads` C/C++ sysroot.
pub(crate) const WASI_SDK_VERSION: &str = "34.0";

/// Pinned `wasm-bindgen-cli` version matching the workspace `wasm-bindgen` crate.
pub(crate) const WASM_BINDGEN_VERSION: &str = "0.2.130";

const WASI_SDK_ASSETS: &[(&str, &str, &str, &str)] = &[
    (
        "linux",
        "x86_64",
        "x86_64-linux",
        "b761e3a0721dbae9c09a0059e5fdb2bf917d1b4a8a7b430fb3b5aafb0984b2c4",
    ),
    (
        "linux",
        "aarch64",
        "arm64-linux",
        "f7e243dff54d60bcc576e94d6166b69f410f2500ae4a9ceef34315be10e77971",
    ),
    (
        "macos",
        "x86_64",
        "x86_64-macos",
        "87d27fa8adc68dee59bfbf2e22a6d34ef717c34d6bf1d8af2a56fc929d9ce0eb",
    ),
    (
        "macos",
        "aarch64",
        "arm64-macos",
        "9c59398106b417f8f14913380fdf0097a8cc0ff4af9eb3ce0065a859e88d49e9",
    ),
    (
        "windows",
        "x86_64",
        "x86_64-windows",
        "cccb5c323a9b34f0349a9b09e8804a0a7632c68c3310f4b5f437ed57d7e71d8f",
    ),
    (
        "windows",
        "aarch64",
        "arm64-windows",
        "45e1c71f3e965621e7b98ebe1d37b0e4b1f77f3e8072113ffb4534e67b1a4b7c",
    ),
];

/// Return `(extracted_dir, archive_filename, sha256)` for WASI SDK on `(os, arch)`.
pub(crate) fn wasi_sdk_asset(os: &str, arch: &str) -> BuildResult<(String, String, &'static str)> {
    let (_, _, suffix, digest) = WASI_SDK_ASSETS
        .iter()
        .find(|(o, a, _, _)| *o == os && *a == arch)
        .ok_or_else(|| format!("wasi-sdk host {os}/{arch}: expected a supported desktop target"))?;
    let dir = format!("wasi-sdk-{WASI_SDK_VERSION}-{suffix}");
    let archive = format!("{dir}.tar.gz");
    Ok((dir, archive, *digest))
}

/// Idempotently install pinned nightly `wasm32`, SHA-256-verified WASI SDK, and optionally `wasm-bindgen-cli`.
pub(crate) fn install_all(root: &Path, runner: &dyn Runner, check_only: bool) -> BuildResult<()> {
    let cache_root = default_cache_root(&|k| std::env::var(k).ok())?;
    install_all_with_cache(root, runner, &cache_root, check_only)
}

pub(crate) fn install_all_with_cache(
    root: &Path,
    runner: &dyn Runner,
    cache_root: &Path,
    check_only: bool,
) -> BuildResult<()> {
    let channel = pinned_channel(root)?;
    ensure_nightly_toolchain(root, runner, &channel)?;
    let (os, arch) = (std::env::consts::OS, std::env::consts::ARCH);
    ensure_wasi_sdk(root, runner, os, arch, cache_root)?;
    if check_only {
        return Ok(());
    }
    ensure_wasm_bindgen(root, runner)
}

/// Locate an already-installed WASI SDK via `WASI_SDK_PATH` or the Oblikovati cache directory.
pub(crate) fn find_cached_wasi_sdk(
    os: &str,
    arch: &str,
    env_get: &dyn Fn(&str) -> Option<String>,
) -> Option<PathBuf> {
    if let Some(path) = env_get("WASI_SDK_PATH")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .filter(|p| has_clang_cxx(p, os))
    {
        return Some(path);
    }
    let (dir_name, _, _) = wasi_sdk_asset(os, arch).ok()?;
    let candidate = default_cache_root(env_get).ok()?.join(dir_name);
    has_clang_cxx(&candidate, os).then_some(candidate)
}

const NIGHTLY_FLAGS: &[&str] = &[
    "--profile",
    "minimal",
    "--component",
    "rust-src",
    "--target",
    WASM_TARGET,
];

pub(crate) fn ensure_nightly_toolchain(
    root: &Path,
    runner: &dyn Runner,
    ch: &str,
) -> BuildResult<()> {
    if nightly_ready(root, runner, ch) {
        return Ok(());
    }
    let mut args = vec!["rustup", "toolchain", "install", ch];
    args.extend_from_slice(NIGHTLY_FLAGS);
    execute(runner, root, &args)
}

fn nightly_ready(root: &Path, runner: &dyn Runner, channel: &str) -> bool {
    let has_target = runner
        .output(
            root,
            "rustup",
            &["target", "list", "--installed", "--toolchain", channel],
        )
        .is_ok_and(|out| out.lines().any(|l| l.trim() == WASM_TARGET));
    let has_src = runner
        .output(
            root,
            "rustup",
            &["component", "list", "--installed", "--toolchain", channel],
        )
        .is_ok_and(|out| out.lines().any(|l| l.trim().starts_with("rust-src")));
    has_target && has_src
}

pub(crate) fn ensure_wasi_sdk(
    root: &Path,
    runner: &dyn Runner,
    os: &str,
    arch: &str,
    cache_root: &Path,
) -> BuildResult<PathBuf> {
    let (dir_name, archive_name, digest) = wasi_sdk_asset(os, arch)?;
    let sdk_dir = cache_root.join(dir_name);
    if has_clang_cxx(&sdk_dir, os) {
        return Ok(sdk_dir);
    }
    download_and_extract_wasi(root, runner, cache_root, &archive_name, digest)?;
    Ok(sdk_dir)
}

fn download_and_extract_wasi(
    root: &Path,
    runner: &dyn Runner,
    cache_root: &Path,
    archive_name: &str,
    digest: &str,
) -> BuildResult<()> {
    fs::create_dir_all(cache_root)
        .map_err(|err| format!("create {}: {err}", cache_root.display()))?;
    let archive = cache_root.join(archive_name);
    let url = format!(
        "https://github.com/WebAssembly/wasi-sdk/releases/download/wasi-sdk-34/{archive_name}"
    );
    download(root, runner, &url, digest, &archive)?;
    extract_wasi_archive(root, runner, &archive, cache_root)?;
    let _ = fs::remove_file(&archive);
    Ok(())
}

fn extract_wasi_archive(
    root: &Path,
    runner: &dyn Runner,
    archive: &Path,
    cache_root: &Path,
) -> BuildResult<()> {
    let archive_str = archive.to_string_lossy();
    let cache_str = cache_root.to_string_lossy();
    execute(
        runner,
        root,
        &["tar", "-xzf", &archive_str, "-C", &cache_str],
    )
}

pub(crate) fn ensure_wasm_bindgen(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    let expected = format!("wasm-bindgen {WASM_BINDGEN_VERSION}");
    let installed = runner
        .output(root, "wasm-bindgen", &["--version"])
        .is_ok_and(|out| out.trim_start().starts_with(&expected));
    if installed {
        return Ok(());
    }
    let args = [
        "cargo",
        "install",
        "wasm-bindgen-cli",
        "--locked",
        "--version",
        WASM_BINDGEN_VERSION,
    ];
    execute(runner, root, &args)
}

pub(crate) fn default_cache_root(env_get: &dyn Fn(&str) -> Option<String>) -> BuildResult<PathBuf> {
    env_get("HOME")
        .or_else(|| env_get("USERPROFILE"))
        .filter(|v| !v.is_empty())
        .map(|home| PathBuf::from(home).join(".cache/oblikovati"))
        .ok_or_else(|| "wasm-tools: expected HOME or USERPROFILE for WASI SDK cache".into())
}

fn has_clang_cxx(sdk_dir: &Path, os: &str) -> bool {
    let binary = if os == "windows" {
        "bin/clang++.exe"
    } else {
        "bin/clang++"
    };
    sdk_dir.join(binary).is_file()
}
