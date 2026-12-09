// SPDX-License-Identifier: GPL-2.0-only

use crate::executable_names::{CLI_BINARY, GUI_BINARY};
use crate::{
    packaging::copy_tree,
    process::{BuildResult, Runner, execute},
    tree::all_files,
};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub(crate) struct SigningIdentity {
    pub(crate) developer_id: String,
    pub(crate) installer_id: Option<String>,
    pub(crate) keychain: String,
}

pub(crate) fn credentials() -> BuildResult<SigningIdentity> {
    let developer_id = required_env(
        "DEVELOPER_ID_APP",
        "expected macOS signing credentials; publication cannot skip this platform",
    )?;
    let keychain = required_env(
        "OBLIKOVATI_SIGNING_KEYCHAIN",
        "expected macOS signing credentials; publication cannot skip this platform",
    )?;
    let installer_id = optional_env("DEVELOPER_ID_INSTALLER");
    Ok(SigningIdentity {
        developer_id,
        installer_id,
        keychain,
    })
}

fn required_env(key: &str, message: &str) -> BuildResult<String> {
    optional_env(key).ok_or_else(|| format!("{key}: {message}"))
}

fn optional_env(key: &str) -> Option<String> {
    std::env::var(key).ok().filter(|value| !value.is_empty())
}

fn sign_code_with_entitlements(
    root: &Path,
    runner: &dyn Runner,
    path: &Path,
    identity: &SigningIdentity,
    entitlements: Option<&Path>,
) -> BuildResult<()> {
    let mut args = base_codesign_args(&identity.developer_id);
    if let Some(ent) = entitlements {
        args.push("--entitlements".into());
        args.push(ent.to_string_lossy().into_owned());
    }
    args.push(path.to_string_lossy().into_owned());
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    execute(runner, root, &refs)
}

fn base_codesign_args(developer_id: &str) -> Vec<String> {
    vec![
        "codesign".into(),
        "--force".into(),
        "--options".into(),
        "runtime".into(),
        "--timestamp".into(),
        "--sign".into(),
        developer_id.into(),
    ]
}

fn sign_code(
    root: &Path,
    runner: &dyn Runner,
    path: &Path,
    identity: &SigningIdentity,
) -> BuildResult<()> {
    sign_code_with_entitlements(root, runner, path, identity, None)
}

/// Sign inside-out: dylibs -> sandboxed `.appex` plugins -> main CLI/GUI executables.
pub(crate) fn sign_tree(
    root: &Path,
    runner: &dyn Runner,
    directory: &Path,
    identity: &SigningIdentity,
) -> BuildResult<()> {
    let files = all_files(directory)?;
    sign_matching_files(root, runner, &files, identity, is_dylib)?;
    sign_plugins(root, runner, directory, identity)?;
    sign_matching_files(root, runner, &files, identity, is_top_level_bin)
}

fn sign_matching_files(
    root: &Path,
    runner: &dyn Runner,
    files: &[PathBuf],
    identity: &SigningIdentity,
    predicate: fn(&Path) -> bool,
) -> BuildResult<()> {
    for file in files.iter().filter(|f| predicate(f)) {
        sign_code(root, runner, file, identity)?;
    }
    Ok(())
}

fn is_dylib(path: &Path) -> bool {
    path.extension().is_some_and(|e| e == "dylib")
}

fn is_top_level_bin(path: &Path) -> bool {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    [CLI_BINARY, GUI_BINARY].contains(&name.as_ref()) && !path.to_string_lossy().contains(".appex/")
}

fn sign_plugins(
    root: &Path,
    runner: &dyn Runner,
    directory: &Path,
    identity: &SigningIdentity,
) -> BuildResult<()> {
    let bundle_plugins = directory.join("Contents/PlugIns");
    if bundle_plugins.is_dir() {
        return sign_bundle_plugins(root, runner, &bundle_plugins, identity);
    }
    let stage_plugins = directory.join("PlugIns");
    if stage_plugins.is_dir() {
        return sign_stage_plugins(root, runner, &stage_plugins, identity);
    }
    Ok(())
}

fn sign_bundle_plugins(
    root: &Path,
    runner: &dyn Runner,
    plugins_dir: &Path,
    identity: &SigningIdentity,
) -> BuildResult<()> {
    let ent = root.join("packaging/macos/ThumbnailExtension/ThumbnailExtension.entitlements");
    let ent_opt = ent.is_file().then_some(ent.as_path());
    for appex in sorted_appex_dirs(plugins_dir)? {
        sign_appex_inner(root, runner, &appex, identity)?;
        sign_code_with_entitlements(root, runner, &appex, identity, ent_opt)?;
    }
    Ok(())
}

fn sign_stage_plugins(
    root: &Path,
    runner: &dyn Runner,
    plugins_dir: &Path,
    identity: &SigningIdentity,
) -> BuildResult<()> {
    // Single-arch stages do not yet carry Info.plist; sign only Mach-O binaries in __LINKEDIT
    // so universal `macos::merge` never sees per-arch `_CodeSignature/CodeResources` sidecars.
    for appex in sorted_appex_dirs(plugins_dir)? {
        sign_appex_inner(root, runner, &appex, identity)?;
    }
    Ok(())
}

fn sorted_appex_dirs(plugins_dir: &Path) -> BuildResult<Vec<PathBuf>> {
    let mut entries: Vec<_> = std::fs::read_dir(plugins_dir)
        .map_err(|err| format!("{}: {err}", plugins_dir.display()))?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "appex"))
        .collect();
    entries.sort();
    Ok(entries)
}

fn sign_appex_inner(
    root: &Path,
    runner: &dyn Runner,
    appex: &Path,
    identity: &SigningIdentity,
) -> BuildResult<()> {
    let macos_dir = appex.join("Contents/MacOS");
    if !macos_dir.is_dir() {
        return Ok(());
    }
    for bin in all_files(&macos_dir)? {
        sign_code(root, runner, &bin, identity)?;
    }
    Ok(())
}

fn notarize(
    root: &Path,
    runner: &dyn Runner,
    archive: &Path,
    id: &SigningIdentity,
) -> BuildResult<()> {
    // Apple credentials are stored by CI in a temporary keychain, never in command logs.
    let target = archive.to_string_lossy();
    let mut args = vec!["xcrun", "notarytool", "submit", &target];
    args.extend([
        "--keychain-profile",
        "oblikovati-rust",
        "--keychain",
        &id.keychain,
        "--wait",
    ]);
    execute(runner, root, &args)
}

pub(crate) fn sign_stage(
    root: &Path,
    runner: &dyn Runner,
    stage: &Path,
    identity: &SigningIdentity,
) -> BuildResult<()> {
    sign_tree(root, runner, stage, identity)?;
    let notarize_tree = stage_cli_notarization_tree(root, stage)?;
    let archive = root.join("target/notarize-cli.zip");
    ditto_zip(root, runner, &notarize_tree, &archive)?;
    notarize(root, runner, &archive, identity)
}

fn stage_cli_notarization_tree(root: &Path, stage: &Path) -> BuildResult<PathBuf> {
    let dest = root.join("target/notarize-cli-stage");
    if dest.exists() {
        fs::remove_dir_all(&dest).map_err(|e| format!("{}: {e}", dest.display()))?;
    }
    fs::create_dir_all(&dest).map_err(|e| format!("{}: {e}", dest.display()))?;
    for sub in ["bin", "lib"] {
        let src = stage.join(sub);
        if src.is_dir() {
            copy_tree(&src, &dest.join(sub))?;
        }
    }
    Ok(dest)
}

pub(crate) fn sign_app(
    root: &Path,
    runner: &dyn Runner,
    app: &Path,
    output: &Path,
    identity: &SigningIdentity,
) -> BuildResult<()> {
    sign_tree(root, runner, app, identity)?;
    sign_code(root, runner, app, identity)?;
    verify_codesign(root, runner, app)?;
    ditto_zip(root, runner, app, output)?;
    notarize(root, runner, output, identity)?;
    staple_and_validate(root, runner, app)?;
    ditto_zip(root, runner, app, output)
}

fn verify_codesign(root: &Path, runner: &dyn Runner, path: &Path) -> BuildResult<()> {
    let target = path.to_string_lossy();
    execute(
        runner,
        root,
        &["codesign", "--verify", "--deep", "--strict", &target],
    )
}

fn ditto_zip(root: &Path, runner: &dyn Runner, src: &Path, dst: &Path) -> BuildResult<()> {
    let (s, d) = (src.to_string_lossy(), dst.to_string_lossy());
    execute(runner, root, &["ditto", "-c", "-k", "--keepParent", &s, &d])
}

fn staple_and_validate(root: &Path, runner: &dyn Runner, path: &Path) -> BuildResult<()> {
    let target = path.to_string_lossy();
    execute(runner, root, &["xcrun", "stapler", "staple", &target])?;
    execute(runner, root, &["xcrun", "stapler", "validate", &target])
}

/// Sign, notarize, staple, and Gatekeeper-verify a universal `.dmg` disk image.
pub(crate) fn sign_and_notarize_dmg(
    root: &Path,
    runner: &dyn Runner,
    dmg: &Path,
    identity: &SigningIdentity,
) -> BuildResult<()> {
    sign_code(root, runner, dmg, identity)?;
    notarize(root, runner, dmg, identity)?;
    staple_and_validate(root, runner, dmg)?;
    assess_spctl(root, runner, dmg, "open", Some("context:primary-signature"))
}

/// Sign with Developer ID Installer (`productsign`), notarize, staple, and verify a `.pkg`.
pub(crate) fn sign_and_notarize_pkg(
    root: &Path,
    runner: &dyn Runner,
    unsigned_pkg: &Path,
    signed_pkg: &Path,
    identity: &SigningIdentity,
) -> BuildResult<()> {
    let installer_id = require_installer_id(identity)?;
    run_productsign(root, runner, installer_id, unsigned_pkg, signed_pkg)?;
    notarize(root, runner, signed_pkg, identity)?;
    staple_and_validate(root, runner, signed_pkg)?;
    assess_spctl(root, runner, signed_pkg, "install", None)
}

fn assess_spctl(
    root: &Path,
    runner: &dyn Runner,
    path: &Path,
    kind: &str,
    context: Option<&str>,
) -> BuildResult<()> {
    let target = path.to_string_lossy();
    let mut args = vec!["spctl", "--assess", "--type", kind];
    if let Some(ctx) = context {
        args.extend(["--context", ctx]);
    }
    args.extend(["--verbose=4", &target]);
    execute(runner, root, &args)
}

fn require_installer_id(identity: &SigningIdentity) -> BuildResult<&str> {
    identity
        .installer_id
        .as_deref()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            "DEVELOPER_ID_INSTALLER: expected macOS Developer ID Installer signing identity"
                .to_owned()
        })
}

fn run_productsign(
    root: &Path,
    runner: &dyn Runner,
    installer_id: &str,
    unsigned_pkg: &Path,
    signed_pkg: &Path,
) -> BuildResult<()> {
    let (u, s) = (unsigned_pkg.to_string_lossy(), signed_pkg.to_string_lossy());
    let args = ["productsign", "--sign", installer_id, "--timestamp", &u, &s];
    execute(runner, root, &args)
}

#[derive(Clone, Debug)]
pub(crate) struct WindowsSigningCredentials {
    pub(crate) pfx_path: String,
    pub(crate) password: String,
    pub(crate) timestamp_url: String,
}

pub(crate) fn optional_windows_credentials() -> BuildResult<Option<WindowsSigningCredentials>> {
    match (
        optional_env("WINDOWS_CERT_PFX_PATH"),
        optional_env("WINDOWS_CERT_PASSWORD"),
    ) {
        (None, None) => Ok(None),
        (Some(pfx_path), Some(password)) => {
            let timestamp_url = optional_env("WINDOWS_TIMESTAMP_URL")
                .unwrap_or_else(|| "http://timestamp.digicert.com".into());
            Ok(Some(WindowsSigningCredentials {
                pfx_path,
                password,
                timestamp_url,
            }))
        }
        _ => windows_credentials().map(Some),
    }
}

pub(crate) fn windows_credentials() -> BuildResult<WindowsSigningCredentials> {
    let msg = "expected Windows Authenticode signing credentials";
    let pfx_path = required_env("WINDOWS_CERT_PFX_PATH", msg)?;
    let password = required_env("WINDOWS_CERT_PASSWORD", msg)?;
    let timestamp_url = optional_env("WINDOWS_TIMESTAMP_URL")
        .unwrap_or_else(|| "http://timestamp.digicert.com".into());
    Ok(WindowsSigningCredentials {
        pfx_path,
        password,
        timestamp_url,
    })
}

pub(crate) fn sign_windows_file(
    root: &Path,
    runner: &dyn Runner,
    path: &Path,
    creds: &WindowsSigningCredentials,
) -> BuildResult<()> {
    let target = path.to_string_lossy();
    let args = windows_signtool_args(creds, &target);
    execute(runner, root, &args)?;
    execute(runner, root, &["signtool", "verify", "/pa", "/v", &target])
}

fn windows_signtool_args<'a>(
    creds: &'a WindowsSigningCredentials,
    target: &'a str,
) -> [&'a str; 13] {
    [
        "signtool",
        "sign",
        "/fd",
        "SHA256",
        "/tr",
        &creds.timestamp_url,
        "/td",
        "SHA256",
        "/f",
        &creds.pfx_path,
        "/p",
        &creds.password,
        target,
    ]
}

pub(crate) fn sign_windows_tree(
    root: &Path,
    runner: &dyn Runner,
    directory: &Path,
    creds: &WindowsSigningCredentials,
) -> BuildResult<()> {
    for file in all_files(directory)? {
        if is_windows_pe(&file) {
            sign_windows_file(root, runner, &file, creds)?;
        }
    }
    Ok(())
}

fn is_windows_pe(path: &Path) -> bool {
    let lower = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
    lower.ends_with(".exe") || lower.ends_with(".dll")
}

#[cfg(test)]
#[path = "signing_tests.rs"]
mod tests;
