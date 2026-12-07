// SPDX-License-Identifier: GPL-2.0-only

use crate::executable_names::{CLI_BINARY, GUI_BINARY};
use crate::{
    process::{BuildResult, Runner, execute},
    tree::all_files,
};
use std::path::Path;

pub(crate) struct SigningIdentity {
    pub(crate) developer_id: String,
    pub(crate) installer_id: Option<String>,
    pub(crate) keychain: String,
}

pub(crate) fn credentials() -> BuildResult<SigningIdentity> {
    let get = |key: &str| {
        std::env::var(key).ok().filter(|value| !value.is_empty())
        .ok_or_else(|| format!("{key}: expected macOS signing credentials; publication cannot skip this platform"))
    };
    let installer_id = std::env::var("DEVELOPER_ID_INSTALLER")
        .ok()
        .filter(|value| !value.is_empty());
    Ok(SigningIdentity {
        developer_id: get("DEVELOPER_ID_APP")?,
        installer_id,
        keychain: get("OBLIKOVATI_SIGNING_KEYCHAIN")?,
    })
}

fn sign_code_with_entitlements(
    root: &Path,
    runner: &dyn Runner,
    path: &Path,
    identity: &SigningIdentity,
    entitlements: Option<&Path>,
) -> BuildResult<()> {
    let path_str = path.to_string_lossy().into_owned();
    let mut args = vec![
        "codesign".to_owned(),
        "--force".to_owned(),
        "--options".to_owned(),
        "runtime".to_owned(),
        "--timestamp".to_owned(),
        "--sign".to_owned(),
        identity.developer_id.clone(),
    ];
    if let Some(ent) = entitlements {
        args.push("--entitlements".to_owned());
        args.push(ent.to_string_lossy().into_owned());
    }
    args.push(path_str);
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    execute(runner, root, &refs)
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
    for file in files
        .iter()
        .filter(|f| f.extension().is_some_and(|e| e == "dylib"))
    {
        sign_code(root, runner, file, identity)?;
    }
    sign_plugins(root, runner, directory, identity)?;
    for file in files.iter().filter(|f| {
        let name = f.file_name().unwrap_or_default().to_string_lossy();
        [CLI_BINARY, GUI_BINARY].contains(&name.as_ref())
            && !f.to_string_lossy().contains(".appex/")
    }) {
        sign_code(root, runner, file, identity)?;
    }
    Ok(())
}

fn sign_plugins(
    root: &Path,
    runner: &dyn Runner,
    directory: &Path,
    identity: &SigningIdentity,
) -> BuildResult<()> {
    let plugins_dir = directory.join("Contents/PlugIns");
    if !plugins_dir.is_dir() {
        return Ok(());
    }
    let entitlements =
        root.join("packaging/macos/ThumbnailExtension/ThumbnailExtension.entitlements");
    let ent_opt = entitlements.is_file().then_some(entitlements.as_path());
    let mut entries: Vec<_> = std::fs::read_dir(&plugins_dir)
        .map_err(|err| format!("{}: {err}", plugins_dir.display()))?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "appex"))
        .collect();
    entries.sort();
    for appex in entries {
        sign_appex_inner(root, runner, &appex, identity)?;
        sign_code_with_entitlements(root, runner, &appex, identity, ent_opt)?;
    }
    Ok(())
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
    identity: &SigningIdentity,
) -> BuildResult<()> {
    // Apple credentials are stored by CI in a temporary keychain, never in command logs.
    execute(
        runner,
        root,
        &[
            "xcrun",
            "notarytool",
            "submit",
            &archive.to_string_lossy(),
            "--keychain-profile",
            "oblikovati-rust",
            "--keychain",
            &identity.keychain,
            "--wait",
        ],
    )
}

pub(crate) fn sign_stage(
    root: &Path,
    runner: &dyn Runner,
    stage: &Path,
    identity: &SigningIdentity,
) -> BuildResult<()> {
    sign_tree(root, runner, stage, identity)?;
    let archive = root.join("target/notarize-cli.zip");
    execute(
        runner,
        root,
        &[
            "ditto",
            "-c",
            "-k",
            "--keepParent",
            &stage.to_string_lossy(),
            &archive.to_string_lossy(),
        ],
    )?;
    notarize(root, runner, &archive, identity)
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
    execute(
        runner,
        root,
        &[
            "codesign",
            "--verify",
            "--deep",
            "--strict",
            &app.to_string_lossy(),
        ],
    )?;
    ditto_zip(root, runner, app, output)?;
    notarize(root, runner, output, identity)?;
    staple_and_validate(root, runner, app)?;
    ditto_zip(root, runner, app, output)
}

fn ditto_zip(root: &Path, runner: &dyn Runner, src: &Path, dst: &Path) -> BuildResult<()> {
    execute(
        runner,
        root,
        &[
            "ditto",
            "-c",
            "-k",
            "--keepParent",
            &src.to_string_lossy(),
            &dst.to_string_lossy(),
        ],
    )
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
    execute(
        runner,
        root,
        &[
            "spctl",
            "--assess",
            "--type",
            "open",
            "--context",
            "context:primary-signature",
            "--verbose=4",
            &dmg.to_string_lossy(),
        ],
    )
}

/// Sign with Developer ID Installer (`productsign`), notarize, staple, and verify a `.pkg`.
pub(crate) fn sign_and_notarize_pkg(
    root: &Path,
    runner: &dyn Runner,
    unsigned_pkg: &Path,
    signed_pkg: &Path,
    identity: &SigningIdentity,
) -> BuildResult<()> {
    let installer_id = identity
        .installer_id
        .as_deref()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            "DEVELOPER_ID_INSTALLER: expected macOS Developer ID Installer signing identity"
                .to_owned()
        })?;
    execute(
        runner,
        root,
        &[
            "productsign",
            "--sign",
            installer_id,
            "--timestamp",
            &unsigned_pkg.to_string_lossy(),
            &signed_pkg.to_string_lossy(),
        ],
    )?;
    notarize(root, runner, signed_pkg, identity)?;
    staple_and_validate(root, runner, signed_pkg)?;
    execute(
        runner,
        root,
        &[
            "spctl",
            "--assess",
            "--type",
            "install",
            "--verbose=4",
            &signed_pkg.to_string_lossy(),
        ],
    )
}

#[derive(Clone, Debug)]
pub(crate) struct WindowsSigningCredentials {
    pub(crate) pfx_path: String,
    pub(crate) password: String,
    pub(crate) timestamp_url: String,
}

pub(crate) fn windows_credentials() -> BuildResult<WindowsSigningCredentials> {
    let get = |key: &str| {
        std::env::var(key)
            .ok()
            .filter(|v| !v.is_empty())
            .ok_or_else(|| format!("{key}: expected Windows Authenticode signing credentials"))
    };
    let timestamp_url = std::env::var("WINDOWS_TIMESTAMP_URL")
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| "http://timestamp.digicert.com".into());
    Ok(WindowsSigningCredentials {
        pfx_path: get("WINDOWS_CERT_PFX_PATH")?,
        password: get("WINDOWS_CERT_PASSWORD")?,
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
    execute(
        runner,
        root,
        &[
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
            &target,
        ],
    )?;
    execute(runner, root, &["signtool", "verify", "/pa", "/v", &target])
}

pub(crate) fn sign_windows_tree(
    root: &Path,
    runner: &dyn Runner,
    directory: &Path,
    creds: &WindowsSigningCredentials,
) -> BuildResult<()> {
    for file in all_files(directory)? {
        let lower = file
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_ascii_lowercase();
        if lower.ends_with(".exe") || lower.ends_with(".dll") {
            sign_windows_file(root, runner, &file, creds)?;
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "signing_tests.rs"]
mod tests;
