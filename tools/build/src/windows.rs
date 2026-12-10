// SPDX-License-Identifier: GPL-2.0-only

use crate::{
    packaging::copy_file,
    platform::Platform,
    process::{BuildResult, Runner},
    tree::all_files as source_files,
};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

const MSVC_REDIST_PREFIXES: &[&str] = &["vcruntime140", "msvcp140", "concrt140", "vccorlib140"];

const KNOWN_SYSTEM_DLLS: &[&str] = &[
    "advapi32.dll",
    "avrt.dll",
    "bcrypt.dll",
    "bcryptprimitives.dll",
    "cabinet.dll",
    "cfgmgr32.dll",
    "combase.dll",
    "comctl32.dll",
    "comdlg32.dll",
    "credui.dll",
    "crypt32.dll",
    "cryptnet.dll",
    "cryptui.dll",
    "d2d1.dll",
    "d3d11.dll",
    "d3d12.dll",
    "d3d9.dll",
    "d3dcompiler_47.dll",
    "dbghelp.dll",
    "dcomp.dll",
    "dnsapi.dll",
    "dwmapi.dll",
    "dwrite.dll",
    "dxcore.dll",
    "dxgi.dll",
    "gdi32.dll",
    "gdiplus.dll",
    "hid.dll",
    "imm32.dll",
    "iphlpapi.dll",
    "kernel32.dll",
    "kernelbase.dll",
    "mpr.dll",
    "msi.dll",
    "msimg32.dll",
    "mswsock.dll",
    "ncrypt.dll",
    "netapi32.dll",
    "normaliz.dll",
    "ntdll.dll",
    "ole32.dll",
    "oleacc.dll",
    "oleaut32.dll",
    "opengl32.dll",
    "powrprof.dll",
    "propsys.dll",
    "psapi.dll",
    "rpcrt4.dll",
    "rstrtmgr.dll",
    "sechost.dll",
    "secur32.dll",
    "setupapi.dll",
    "shcore.dll",
    "shell32.dll",
    "shlwapi.dll",
    "sspicli.dll",
    "ucrtbase.dll",
    "uiautomationcore.dll",
    "urlmon.dll",
    "user32.dll",
    "userenv.dll",
    "usp10.dll",
    "uxtheme.dll",
    "version.dll",
    "vulkan-1.dll",
    "wevtapi.dll",
    "windowscodecs.dll",
    "winhttp.dll",
    "wininet.dll",
    "winmm.dll",
    "winscard.dll",
    "wintrust.dll",
    "wldap32.dll",
    "ws2_32.dll",
    "wtsapi32.dll",
    "xinput1_4.dll",
    "xmllite.dll",
];

/// Host Windows directories consulted when resolving OS system DLLs and MSVC CRT redistributables.
#[derive(Clone, Debug, Default)]
pub(crate) struct WindowsDllEnv {
    pub(crate) system32: Option<PathBuf>,
    pub(crate) redist_dirs: Vec<PathBuf>,
}

impl WindowsDllEnv {
    pub(crate) fn detect(target: &str) -> Self {
        let system32 = detect_host_system32(target);
        let redist_dirs = detect_msvc_redist_dirs(target, system32.as_deref());
        Self {
            system32,
            redist_dirs,
        }
    }
}

pub(crate) fn is_msvc_redist_dll(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    let Some(stem) = lower.strip_suffix(".dll") else {
        return false;
    };
    MSVC_REDIST_PREFIXES
        .iter()
        .any(|prefix| stem == *prefix || stem.starts_with(&format!("{prefix}_")))
}

pub(crate) fn system_dll(name: &str) -> bool {
    if is_msvc_redist_dll(name) {
        return false;
    }
    let lower = name.to_ascii_lowercase();
    lower.starts_with("api-ms-win-")
        || lower.starts_with("ext-ms-win-")
        || KNOWN_SYSTEM_DLLS.binary_search(&lower.as_str()).is_ok()
}

pub(crate) fn is_system_dll(name: &str, system32: Option<&Path>) -> bool {
    if is_msvc_redist_dll(name) {
        return false;
    }
    if system_dll(name) {
        return true;
    }
    system32.is_some_and(|dir| find_dll_in_dir(dir, name).is_some())
}

fn imports(output: &str) -> Vec<String> {
    output
        .lines()
        .filter_map(|line| line.trim().strip_prefix("Name: "))
        .filter(|name| name.to_ascii_lowercase().ends_with(".dll"))
        .map(str::to_owned)
        .collect()
}

pub(crate) fn bundle(
    root: &Path,
    runner: &dyn Runner,
    platform: Platform,
    stage: &Path,
) -> BuildResult<()> {
    let env = WindowsDllEnv::detect(platform.target);
    bundle_with_env(root, runner, platform, stage, &env)
}

pub(crate) fn bundle_with_env(
    root: &Path,
    runner: &dyn Runner,
    platform: Platform,
    stage: &Path,
    env: &WindowsDllEnv,
) -> BuildResult<()> {
    let sysroot = runner.output(root, "rustc", &["--print", "sysroot"])?;
    let readobj = Path::new(sysroot.trim())
        .join("lib/rustlib")
        .join(platform.target)
        .join("bin/llvm-readobj.exe");
    let mut pending = source_files(&stage.join("bin"))?;
    let mut copied = BTreeSet::new();
    while let Some(binary) = pending.pop() {
        let output = runner.output(
            root,
            &readobj.to_string_lossy(),
            &["--coff-imports", &binary.to_string_lossy()],
        )?;
        stage_imported_dlls(
            root,
            platform,
            stage,
            env,
            &output,
            &mut copied,
            &mut pending,
        )?;
    }
    Ok(())
}

fn stage_imported_dlls(
    root: &Path,
    platform: Platform,
    stage: &Path,
    env: &WindowsDllEnv,
    readobj_output: &str,
    copied: &mut BTreeSet<String>,
    pending: &mut Vec<PathBuf>,
) -> BuildResult<()> {
    for name in imports(readobj_output) {
        if is_system_dll(&name, env.system32.as_deref()) {
            continue;
        }
        if !copied.insert(name.to_ascii_lowercase()) {
            continue;
        }
        let source = resolve_dll_source(root, platform.target, &name, env);
        let destination = stage.join("bin").join(&name);
        copy_file(&source, &destination)?;
        pending.push(destination);
    }
    Ok(())
}

fn resolve_dll_source(root: &Path, target: &str, name: &str, env: &WindowsDllEnv) -> PathBuf {
    let release_dir = root.join("target").join(target).join("release");
    for candidate_dir in [&release_dir, &release_dir.join("deps")] {
        if let Some(found) = find_dll_in_dir(candidate_dir, name) {
            return found;
        }
    }
    if is_msvc_redist_dll(name) {
        for redist_dir in &env.redist_dirs {
            if let Some(found) = find_dll_in_dir(redist_dir, name) {
                return found;
            }
        }
    }
    release_dir.join(name)
}

fn find_dll_in_dir(dir: &Path, name: &str) -> Option<PathBuf> {
    let direct = dir.join(name);
    if direct.is_file() {
        return Some(direct);
    }
    let entries = fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let candidate = entry.path();
        if entry
            .file_name()
            .to_string_lossy()
            .eq_ignore_ascii_case(name)
            && candidate.is_file()
        {
            return Some(candidate);
        }
    }
    None
}

fn msvc_arch(target: &str) -> Option<&'static str> {
    match target {
        "x86_64-pc-windows-msvc" => Some("x64"),
        "aarch64-pc-windows-msvc" => Some("arm64"),
        _ => None,
    }
}

fn target_matches_host_arch(target: &str) -> bool {
    (target.starts_with("x86_64-") && cfg!(target_arch = "x86_64"))
        || (target.starts_with("aarch64-") && cfg!(target_arch = "aarch64"))
}

fn detect_host_system32(target: &str) -> Option<PathBuf> {
    if !cfg!(target_os = "windows") || !target_matches_host_arch(target) {
        return None;
    }
    let sysroot = std::env::var_os("SystemRoot")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    let sys32 = sysroot.join("System32");
    sys32.is_dir().then_some(sys32)
}

fn detect_msvc_redist_dirs(target: &str, system32: Option<&Path>) -> Vec<PathBuf> {
    let Some(arch) = msvc_arch(target) else {
        return Vec::new();
    };
    let mut dirs = Vec::new();
    if let Some(vc_redist) = std::env::var_os("VCToolsRedistDir") {
        dirs.extend(collect_vc_crt_dirs(&PathBuf::from(vc_redist).join(arch)));
    }
    for env_key in ["ProgramFiles", "ProgramFiles(x86)"] {
        if let Some(prog) = std::env::var_os(env_key) {
            let vs_root = PathBuf::from(prog).join("Microsoft Visual Studio");
            dirs.extend(collect_vs_install_crt_dirs(&vs_root, arch));
        }
    }
    if let Some(sys32) = system32 {
        dirs.push(sys32.to_path_buf());
    }
    dirs
}

pub(crate) fn collect_vc_crt_dirs(redist_arch_dir: &Path) -> Vec<PathBuf> {
    sorted_subdirs_desc(redist_arch_dir)
        .into_iter()
        .filter(|dir| is_vc_crt_folder(dir))
        .collect()
}

fn is_vc_crt_folder(dir: &Path) -> bool {
    let name = dir
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
    name.starts_with("microsoft.vc") && name.ends_with(".crt")
}

pub(crate) fn collect_vs_install_crt_dirs(vs_root: &Path, arch: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for year_dir in sorted_subdirs_desc(vs_root) {
        for edition_dir in sorted_subdirs_desc(&year_dir) {
            out.extend(collect_msvc_version_crt_dirs(&edition_dir, arch));
        }
    }
    out
}

fn collect_msvc_version_crt_dirs(edition_dir: &Path, arch: &str) -> Vec<PathBuf> {
    let msvc_root = edition_dir.join("VC/Redist/MSVC");
    let mut out = Vec::new();
    for ver_dir in sorted_subdirs_desc(&msvc_root) {
        out.extend(collect_vc_crt_dirs(&ver_dir.join(arch)));
    }
    out
}

fn sorted_subdirs_desc(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut subdirs: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    subdirs.sort_by(|a, b| b.cmp(a));
    subdirs
}

#[cfg(test)]
#[path = "windows_tests.rs"]
mod tests;
