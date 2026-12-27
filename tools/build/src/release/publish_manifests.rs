// SPDX-License-Identifier: GPL-2.0-only
//! Manifest, checksum, package-manager, and Linux repository emitters for `cargo xtask release publish`.

use super::publish::{PublishOptions, resolve_rel};
use crate::{
    channel::Channel,
    distribution::{ReleaseManifest, sha256},
    linux_pkg::LinuxPackageMeta,
    linux_repo::{
        RepoOptions,
        apt::generate_apt_repo,
        aur::{AurOptions, write_aur_package},
        rpm::generate_rpm_repo,
    },
    macos_pkg::{
        cask::{CaskOptions, generate_cask},
        dmg_filename,
    },
    platform::ReleasePlatform,
    process::{BuildResult, Runner},
    tree::{all_files, read_text, write_text},
    update_manifest::{UPDATE_MANIFEST_FORMAT, UpdateArtifact, UpdateManifest, sign_manifest_file},
    windows_msi::winget::{WingetOptions, write_winget_manifests},
};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

const MISSING_SIGNING_KEY_ERR: &str = "release publish: missing Ed25519 signing key \
     (set OBLIKOVATI_UPDATE_SIGNING_KEY or pass --signing-key-file)";

pub(super) fn emit_signed_update_manifest(
    root: &Path,
    runner: &dyn Runner,
    opts: &PublishOptions,
    out_dir: &Path,
    url_base: &str,
) -> BuildResult<()> {
    let manifest = build_update_manifest(root, runner, opts, out_dir, url_base)?;
    let m_path = out_dir.join("update-manifest.json");
    let json = serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())? + "\n";
    write_text(&m_path, &json)?;
    let seed = load_signing_seed(root, opts)?.ok_or_else(|| MISSING_SIGNING_KEY_ERR.to_owned())?;
    let sig_path = out_dir.join("update-manifest.json.sig");
    sign_manifest_file(&m_path, &seed, &sig_path)?;
    copy_platform_update_manifest(opts.platform, out_dir, &json, &sig_path)
}

fn copy_platform_update_manifest(
    platform: ReleasePlatform,
    out_dir: &Path,
    json: &str,
    sig_path: &Path,
) -> BuildResult<()> {
    if platform != ReleasePlatform::All {
        let plat_m = out_dir.join(platform.update_manifest_filename());
        let plat_sig = PathBuf::from(format!("{}.sig", plat_m.display()));
        write_text(&plat_m, json)?;
        fs::copy(sig_path, &plat_sig).map_err(|e| format!("{}: {e}", plat_sig.display()))?;
    }
    Ok(())
}

fn build_update_manifest(
    root: &Path,
    runner: &dyn Runner,
    opts: &PublishOptions,
    out_dir: &Path,
    url_base: &str,
) -> BuildResult<UpdateManifest> {
    let rel = load_release_manifest(out_dir)?;
    let mut artifacts = collect_update_artifacts(out_dir, &rel.artifacts, url_base)?;
    if opts.platform != ReleasePlatform::All {
        artifacts
            .iter_mut()
            .for_each(|a| a.product_version = Some(rel.version.clone()));
    }
    let published = git_commit_epoch(root, runner)?;
    let notes = release_notes_sha(root, out_dir)?;
    Ok(assemble_update_manifest(rel, published, notes, artifacts))
}

fn assemble_update_manifest(
    rel: ReleaseManifest,
    published_at_unix: u64,
    release_notes_sha256: String,
    artifacts: Vec<crate::update_manifest::UpdateArtifact>,
) -> UpdateManifest {
    UpdateManifest {
        format: UPDATE_MANIFEST_FORMAT,
        channel: Channel::from_version(&rel.version),
        product_version: rel.version,
        published_at_unix,
        application_commit: rel.application_commit,
        minimum_from_version: None,
        api: rel.dependencies.api,
        kernel: rel.dependencies.kernel,
        release_notes_sha256,
        artifacts,
    }
}

fn load_release_manifest(out_dir: &Path) -> BuildResult<ReleaseManifest> {
    let raw = read_text(&out_dir.join("release-manifest.json"))?;
    serde_json::from_str(&raw).map_err(|e| format!("release-manifest.json: {e}"))
}

fn git_commit_epoch(root: &Path, runner: &dyn Runner) -> BuildResult<u64> {
    let raw = runner.output(root, "git", &["show", "-s", "--format=%ct", "HEAD"])?;
    Ok(raw.trim().parse::<u64>().unwrap_or(0))
}

fn collect_update_artifacts(
    out_dir: &Path,
    digests: &BTreeMap<String, String>,
    url_base: &str,
) -> BuildResult<Vec<UpdateArtifact>> {
    digests
        .iter()
        .filter(|(name, _)| !name.starts_with("oblikovati-rust-cli-"))
        .map(|(name, digest)| build_update_artifact(out_dir, name, digest, url_base))
        .collect()
}

fn build_update_artifact(
    out_dir: &Path,
    name: &str,
    digest: &str,
    url_base: &str,
) -> BuildResult<UpdateArtifact> {
    let size_bytes = fs::metadata(out_dir.join(name))
        .map_err(|e| format!("{name}: {e}"))?
        .len();
    let (platform, arch, install_kind) = classify_artifact(name);
    Ok(UpdateArtifact {
        platform: platform.into(),
        arch: arch.into(),
        install_kind: install_kind.into(),
        url: github_release_asset_url(url_base, name),
        size_bytes,
        sha256: digest.to_owned(),
        product_version: None,
    })
}

/// GitHub Releases rewrites `~` in uploaded filenames (e.g. Debian/RPM `~nightly.`) to `.`.
fn github_release_asset_url(url_base: &str, filename: &str) -> String {
    let asset = if url_base.starts_with("https://github.com/") {
        filename.replace('~', ".")
    } else {
        filename.to_owned()
    };
    format!("{url_base}/{asset}")
}

fn classify_artifact(name: &str) -> (&'static str, &'static str, &'static str) {
    let platform = if name.contains("windows") {
        "windows"
    } else if name.contains("macos") {
        "macos"
    } else {
        "linux"
    };
    let arch = if name.contains("universal") {
        "universal"
    } else if name.contains("arm64") || name.contains("aarch64") {
        "aarch64"
    } else {
        "x86_64"
    };
    (platform, arch, artifact_install_kind(name))
}

fn artifact_install_kind(name: &str) -> &'static str {
    for (suffix, kind) in [
        (".deb", "deb"),
        (".rpm", "rpm"),
        (".AppImage", "appimage"),
        (".msi", "msi"),
        (".dmg", "dmg"),
        (".pkg", "pkg"),
        (".zip", "zip"),
        (".tar.gz", "tar.gz"),
        (".tgz", "tar.gz"),
    ] {
        if name.ends_with(suffix) {
            return kind;
        }
    }
    "standalone"
}

fn release_notes_sha(root: &Path, out_dir: &Path) -> BuildResult<String> {
    let changelog = root.join("CHANGELOG.md");
    if changelog.is_file() {
        return sha256(&changelog);
    }
    sha256(&out_dir.join("release-manifest.json"))
}

fn load_signing_seed(root: &Path, opts: &PublishOptions) -> BuildResult<Option<String>> {
    if let Some(path) = &opts.signing_key_file {
        return Ok(Some(read_text(&resolve_rel(root, path))?.trim().to_owned()));
    }
    Ok(std::env::var("OBLIKOVATI_UPDATE_SIGNING_KEY")
        .ok()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty()))
}

fn includes_platform(selected: ReleasePlatform, target: ReleasePlatform) -> bool {
    selected == ReleasePlatform::All || selected == target
}

pub(super) fn emit_package_manager_manifests(
    root: &Path,
    opts: &PublishOptions,
    out_dir: &Path,
    url_base: &str,
) -> BuildResult<()> {
    let ch = Channel::from_version(&opts.version);
    let pkg = ch.identity().package_name;
    let manifests = resolve_rel(root, &opts.manifests_out);
    if includes_platform(opts.platform, ReleasePlatform::Linux) {
        emit_aur_manifest(ch, &opts.version, out_dir, url_base, &manifests)?;
    }
    if includes_platform(opts.platform, ReleasePlatform::Windows) {
        emit_winget_manifest(ch, pkg, &opts.version, out_dir, url_base, &manifests)?;
    }
    if includes_platform(opts.platform, ReleasePlatform::Macos) {
        emit_cask_manifest(ch, &opts.version, out_dir, url_base, &manifests)?;
    }
    Ok(())
}

fn emit_aur_manifest(
    channel: Channel,
    version: &str,
    out_dir: &Path,
    url_base: &str,
    manifests: &Path,
) -> BuildResult<()> {
    let x86 = LinuxPackageMeta::new("x86_64-unknown-linux-gnu", version, "0")?.deb_filename();
    let arm = LinuxPackageMeta::new("aarch64-unknown-linux-gnu", version, "0")?.deb_filename();
    write_aur_package(&AurOptions {
        channel,
        version: version.to_owned(),
        out_dir: manifests.join("aur"),
        x86_64_url: github_release_asset_url(url_base, &x86),
        x86_64_sha256: sha256(&out_dir.join(&x86))?,
        aarch64_url: github_release_asset_url(url_base, &arm),
        aarch64_sha256: sha256(&out_dir.join(&arm))?,
    })
}

fn emit_winget_manifest(
    channel: Channel,
    pkg: &str,
    version: &str,
    out_dir: &Path,
    url_base: &str,
    manifests: &Path,
) -> BuildResult<()> {
    let x64 = format!("{pkg}-{version}-windows-amd64.msi");
    let arm = format!("{pkg}-{version}-windows-arm64.msi");
    write_winget_manifests(&WingetOptions {
        channel,
        version: version.to_owned(),
        out_dir: manifests.join("winget"),
        x64_url: format!("{url_base}/{x64}"),
        x64_sha256: sha256(&out_dir.join(&x64))?,
        arm64_url: format!("{url_base}/{arm}"),
        arm64_sha256: sha256(&out_dir.join(&arm))?,
    })
}

fn emit_cask_manifest(
    channel: Channel,
    version: &str,
    out_dir: &Path,
    url_base: &str,
    manifests: &Path,
) -> BuildResult<()> {
    generate_cask(&CaskOptions {
        version: version.to_owned(),
        channel,
        dmg_path: out_dir.join(dmg_filename(version)),
        output_dir: manifests.join("homebrew"),
        url_base: url_base.to_owned(),
    })
    .map(|_| ())
}

pub(super) fn emit_optional_linux_repos(
    root: &Path,
    runner: &dyn Runner,
    opts: &PublishOptions,
    out_dir: &Path,
) -> BuildResult<()> {
    let Some(repo_dir) = linux_repo_dir(root, opts) else {
        return Ok(());
    };
    let apt = build_repo_options(root, opts, out_dir, repo_dir.join("apt"));
    generate_apt_repo(root, runner, &apt)?;
    let rpm = RepoOptions {
        out_dir: repo_dir.join("rpm"),
        ..apt
    };
    generate_rpm_repo(root, runner, &rpm)
}

fn linux_repo_dir(root: &Path, opts: &PublishOptions) -> Option<PathBuf> {
    opts.repo_out
        .as_deref()
        .filter(|_| includes_platform(opts.platform, ReleasePlatform::Linux))
        .map(|repo_out| resolve_rel(root, repo_out))
}

fn build_repo_options(
    root: &Path,
    opts: &PublishOptions,
    input_dir: &Path,
    out_dir: PathBuf,
) -> RepoOptions {
    RepoOptions {
        channel: Channel::from_version(&opts.version),
        input_dir: input_dir.to_path_buf(),
        out_dir,
        base_url: opts.repo_base_url.clone(),
        gpg_key: opts.gpg_key.clone(),
        keyring_pub: opts.keyring_pub.as_ref().map(|p| resolve_rel(root, p)),
        version: opts.version.clone(),
    }
}

pub(super) fn refresh_checksums(out_dir: &Path) -> BuildResult<()> {
    let mut entries = BTreeMap::new();
    for file in all_files(out_dir)? {
        let name = file.file_name().unwrap_or_default().to_string_lossy();
        if name != "checksums.txt" {
            entries.insert(name.into_owned(), sha256(&file)?);
        }
    }
    let sums: String = entries
        .iter()
        .map(|(name, digest)| format!("{digest}  {name}\n"))
        .collect();
    write_text(&out_dir.join("checksums.txt"), &sums)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collect_update_artifacts_excludes_cli_and_classifies_archives() {
        let dir = tempfile::tempdir().unwrap();
        let names = [
            "oblikovati-1.0_amd64.deb",
            "oblikovati-rust-1.0-linux-amd64.AppImage",
            "oblikovati-rust-1.0-linux-amd64.tar.gz",
            "oblikovati-rust-1.0-macos-universal.zip",
            "oblikovati-rust-1.0-windows-amd64.zip",
            "oblikovati-rust-cli-1.0-linux-amd64.tar.gz",
        ];
        let mut digests = BTreeMap::new();
        for name in names {
            fs::write(dir.path().join(name), b"bin").unwrap();
            digests.insert(name.to_owned(), "a".repeat(64));
        }
        let arts = collect_update_artifacts(dir.path(), &digests, "https://example.org").unwrap();
        assert_eq!(arts.len(), 5);
        assert!(arts.iter().all(|a| !a.url.contains("-cli-")));
        let kind_of = |suffix: &str| {
            arts.iter()
                .find(|a| a.url.ends_with(suffix))
                .unwrap()
                .install_kind
                .as_str()
        };
        assert_eq!(kind_of(".deb"), "deb");
        assert_eq!(kind_of(".AppImage"), "appimage");
        assert_eq!(kind_of("linux-amd64.tar.gz"), "tar.gz");
        assert_eq!(kind_of("macos-universal.zip"), "zip");
        assert_eq!(kind_of("windows-amd64.zip"), "zip");
    }

    #[test]
    fn github_release_asset_url_rewrites_debian_and_rpm_tildes_to_dots() {
        let gh = "https://github.com/Oblikovati/Oblikovati/releases/download/tag";
        assert_eq!(
            github_release_asset_url(
                gh,
                "oblikovati-nightly_0.0017000.1.0~nightly.26121016_amd64.deb"
            ),
            format!("{gh}/oblikovati-nightly_0.0017000.1.0.nightly.26121016_amd64.deb")
        );
        assert_eq!(
            github_release_asset_url("https://packages.oblikovati.org/apt", "a~b.deb"),
            "https://packages.oblikovati.org/apt/a~b.deb"
        );
    }
}
