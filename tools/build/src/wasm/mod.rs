// SPDX-License-Identifier: GPL-2.0-only
//! Multi-threaded `wasm32-unknown-unknown` (+atomics) toolchain, check, build, and packaging tasks.

pub(crate) mod tools;

use crate::{
    distribution::new_manifest,
    env::{git_common_dir, resolve_env},
    packaging::{copy_file, copy_tree},
    platform::validate_version,
    process::{BuildResult, Runner},
    release_config,
    tree::{read_text, write_text},
};
use std::{
    fs,
    path::{Path, PathBuf},
};

/// Target triple for the browser WebAssembly + WebGPU platform.
pub(crate) const WASM_TARGET: &str = "wasm32-unknown-unknown";

/// Relative path to the isolated nightly toolchain pin used for `wasm32 +atomics`.
pub(crate) const WASM_TOOLCHAIN_PATH: &str = "tools/build/wasm-toolchain.toml";

/// Workspace crates that remain native desktop/host-only and are excluded from `wasm32`.
pub(crate) const NATIVE_ONLY_CRATES: &[&str] = &["oblikovati-build"];

/// RUSTFLAGS for checking all WASM-eligible workspace crates with WebAssembly Threads + SIMD128.
pub(crate) const WASM_CHECK_RUSTFLAGS: &str = "-C target-feature=+atomics,+bulk-memory,+mutable-globals,+simd128 --cfg getrandom_backend=\"wasm_js\"";

/// RUSTFLAGS for linking `oblikovati-web` with shared `WebAssembly.Memory`, SIMD128, and an 8 MiB stack.
pub(crate) const WASM_BUILD_RUSTFLAGS: &str = "-C target-feature=+atomics,+bulk-memory,+mutable-globals,+simd128 --cfg getrandom_backend=\"wasm_js\" -C link-arg=--shared-memory -C link-arg=--max-memory=1073741824 -C link-arg=--import-memory -C link-arg=-z -C link-arg=stack-size=8388608 -C link-arg=--export=__wasm_init_tls -C link-arg=--export=__tls_size -C link-arg=--export=__tls_align -C link-arg=--export=__tls_base";

const WEB_ASSETS: &[&str] = &[
    "index.html",
    "styles.css",
    "main.js",
    "document-store.js",
    "file-host.js",
    "file-panel.js",
    "screen-keyboard.js",
    "touch-bar.js",
    "touch-gestures.js",
    "touch-host.js",
    "orchestrator.js",
    "icon-cache.js",
    "addin-host.js",
    "addin-worker.js",
    "wasm_exec.js",
];

/// Install/verify pinned WebAssembly build tools (`cargo xtask wasm-tools [--check-only]`).
pub(crate) fn install_tools(root: &Path, runner: &dyn Runner, args: &[&str]) -> BuildResult<()> {
    let check_only = match args {
        [] => false,
        ["--check-only"] => true,
        _ => {
            return Err(format!(
                "wasm-tools {args:?}: expected optional --check-only"
            ));
        }
    };
    tools::install_all(root, runner, check_only)
}

/// Read the pinned nightly toolchain channel from `tools/build/wasm-toolchain.toml`.
pub(crate) fn pinned_channel(root: &Path) -> BuildResult<String> {
    let text = read_text(&root.join(WASM_TOOLCHAIN_PATH))?;
    parse_channel(&text).ok_or_else(|| {
        format!("{WASM_TOOLCHAIN_PATH}: expected a non-empty `channel = \"...\"` entry")
    })
}

fn parse_channel(toml: &str) -> Option<String> {
    toml.lines().find_map(extract_channel_value)
}

fn extract_channel_value(line: &str) -> Option<String> {
    let rest = line.trim().strip_prefix("channel")?;
    let unquoted = rest
        .trim_start()
        .strip_prefix('=')?
        .trim()
        .trim_matches(['"', '\'']);
    (!unquoted.is_empty()).then(|| unquoted.to_owned())
}

fn wasm_c_toolchain_env() -> Vec<(String, String)> {
    let Some(sdk) =
        tools::find_cached_wasi_sdk(std::env::consts::OS, std::env::consts::ARCH, &|k| {
            std::env::var(k).ok()
        })
    else {
        return Vec::new();
    };
    build_wasi_env(&sdk)
}

fn build_wasi_env(sdk: &Path) -> Vec<(String, String)> {
    let sysroot = sdk.join("share/wasi-sysroot");
    let cxxflags = format!(
        "--target=wasm32-wasip1-threads --sysroot={} -matomics -mbulk-memory -mmutable-globals -fno-exceptions -fno-rtti",
        sysroot.display()
    );
    let tool = |rel: &str| sdk.join(rel).display().to_string();
    vec![
        ("WASI_SDK_PATH".into(), sdk.display().to_string()),
        ("CC_wasm32_unknown_unknown".into(), tool("bin/clang")),
        ("CXX_wasm32_unknown_unknown".into(), tool("bin/clang++")),
        ("AR_wasm32_unknown_unknown".into(), tool("bin/llvm-ar")),
        ("CXXSTDLIB_wasm32_unknown_unknown".into(), String::new()),
        ("CXXFLAGS_wasm32_unknown_unknown".into(), cxxflags),
    ]
}

/// Check every WASM-eligible workspace crate against `wasm32-unknown-unknown` (+atomics).
pub(crate) fn check(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    let toolchain = format!("+{}", pinned_channel(root)?);
    let mut args = vec![
        toolchain.as_str(),
        "check",
        "--locked",
        "--target",
        WASM_TARGET,
        "-Z",
        "build-std=panic_abort,std",
        "--workspace",
        "--lib",
    ];
    for excluded in NATIVE_ONLY_CRATES {
        args.extend(["--exclude", *excluded]);
    }
    let mut env = wasm_c_toolchain_env();
    env.push(("RUSTFLAGS".into(), WASM_CHECK_RUSTFLAGS.into()));
    stream_with_owned_env(root, runner, "cargo", &args, &env)
}

/// Build `oblikovati-web` in release mode and generate `web/pkg/` with `wasm-bindgen`.
pub(crate) fn build(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    let toolchain = format!("+{}", pinned_channel(root)?);
    let cargo_args = [
        toolchain.as_str(),
        "build",
        "--locked",
        "--release",
        "--target",
        WASM_TARGET,
        "-Z",
        "build-std=panic_abort,std",
        "-p",
        "oblikovati-web",
    ];
    let env = wasm_build_env();
    stream_with_owned_env(root, runner, "cargo", &cargo_args, &env)?;
    run_wasm_bindgen(root, runner)
}

fn wasm_build_env() -> Vec<(String, String)> {
    let mut env = wasm_c_toolchain_env();
    env.extend([
        ("RUSTFLAGS".into(), WASM_BUILD_RUSTFLAGS.into()),
        ("CARGO_PROFILE_RELEASE_DEBUG".into(), "0".into()),
        ("CARGO_PROFILE_RELEASE_STRIP".into(), "symbols".into()),
        ("CARGO_PROFILE_RELEASE_LTO".into(), "thin".into()),
    ]);
    env
}

fn run_wasm_bindgen(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    let out_dir = root.join("web/pkg");
    fs::create_dir_all(&out_dir)
        .map_err(|error| format!("create {}: {error}", out_dir.display()))?;
    let wasm_path = resolve_wasm_artifact(root)?;
    let out_str = out_dir.to_string_lossy();
    let wasm_str = wasm_path.to_string_lossy();
    runner.stream_env(
        root,
        "wasm-bindgen",
        &["--target", "web", "--out-dir", &out_str, &wasm_str],
        &[],
    )
}

fn resolve_wasm_artifact(root: &Path) -> BuildResult<PathBuf> {
    let common = git_common_dir(root);
    let resolved = resolve_env(root, common.as_deref(), &|k| std::env::var(k).ok(), &[])?;
    let target_dir = resolved
        .into_iter()
        .find(|(k, _)| k == "CARGO_TARGET_DIR")
        .map(|(_, v)| PathBuf::from(v))
        .or_else(|| std::env::var_os("CARGO_TARGET_DIR").map(PathBuf::from))
        .unwrap_or_else(|| root.join("target"));
    Ok(target_dir
        .join(WASM_TARGET)
        .join("release/oblikovati_web.wasm"))
}

/// Build and package the static WebAssembly + WebGPU bundle for `version`.
pub(crate) fn package(root: &Path, runner: &dyn Runner, version: &str) -> BuildResult<()> {
    validate_version(version)?;
    build(root, runner)?;
    let config = release_config::load(root)?;
    let manifest = new_manifest(root, runner, config, version)?;
    let stage = prepare_web_stage(root)?;
    copy_web_assets(root, &stage)?;
    write_text(
        &stage.join("release-manifest.json"),
        &serde_json::to_string_pretty(&manifest).map_err(|error| error.to_string())?,
    )?;
    let output = root.join("dist").join(format!(
        "oblikovati-rust-web-{version}-wasm32-webgpu.tar.gz"
    ));
    crate::archive::create(&stage, &output)
}

fn prepare_web_stage(root: &Path) -> BuildResult<PathBuf> {
    let stage = root.join("target/package").join(WASM_TARGET);
    if stage.exists() {
        fs::remove_dir_all(&stage)
            .map_err(|error| format!("clear web stage {}: {error}", stage.display()))?;
    }
    Ok(stage)
}

fn copy_web_assets(root: &Path, stage: &Path) -> BuildResult<()> {
    for asset in WEB_ASSETS {
        copy_file(&root.join("web").join(asset), &stage.join(asset))?;
    }
    copy_tree(&root.join("web/pkg"), &stage.join("pkg"))?;
    copy_file(&root.join("LICENSE"), &stage.join("LICENSE"))
}

fn stream_with_owned_env(
    root: &Path,
    runner: &dyn Runner,
    program: &str,
    args: &[&str],
    env: &[(String, String)],
) -> BuildResult<()> {
    let refs: Vec<(&str, &str)> = env.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    runner.stream_env(root, program, args, &refs)
}

#[cfg(test)]
mod tests;
