// SPDX-License-Identifier: GPL-2.0-only
//! Multi-platform `update-manifest.json` and `release-manifest.json` merger (`#4343`).

use super::publish::resolve_rel;
use crate::{
    channel::Channel,
    distribution::{ReleaseManifest, sha256},
    platform::ReleasePlatform,
    process::BuildResult,
    tree::{read_text, write_text},
    update_manifest::{
        UpdateArtifact, UpdateManifest, compare_product_versions, sign_manifest_file,
    },
};
use std::{
    cmp::Ordering,
    collections::BTreeMap,
    path::{Path, PathBuf},
};

const SPECIFIC_PLATFORMS: [ReleasePlatform; 3] = [
    ReleasePlatform::Linux,
    ReleasePlatform::Windows,
    ReleasePlatform::Macos,
];

/// Options for `cargo xtask release merge-feeds <nightly|stable>`.
#[derive(Debug, Clone)]
pub(crate) struct MergeFeedsOptions {
    pub(crate) channel: Channel,
    pub(crate) site_dir: PathBuf,
    pub(crate) signing_key_file: Option<PathBuf>,
}

/// Parse CLI args and run `cargo xtask release merge-feeds <nightly|stable> --site-dir <dir>`.
pub(crate) fn run_merge_feeds_cli(root: &Path, args: &[&str]) -> BuildResult<()> {
    let opts = parse_merge_feeds_args(root, args)?;
    run_merge_feeds(root, &opts)
}

const MERGE_FEEDS_USAGE: &str =
    "release merge-feeds: expected <nightly|stable> --site-dir <dir> [--signing-key-file <path>]";

fn parse_merge_feeds_args(root: &Path, args: &[&str]) -> BuildResult<MergeFeedsOptions> {
    let [channel_raw, rest @ ..] = args else {
        return Err(MERGE_FEEDS_USAGE.into());
    };
    let channel = Channel::parse(channel_raw)?;
    let (mut site_dir, mut key_file) = (None, None);
    for pair in rest.chunks(2) {
        apply_merge_feeds_flag(root, pair, &mut site_dir, &mut key_file)?;
    }
    let site_dir = site_dir.ok_or("release merge-feeds: missing --site-dir <dir>")?;
    Ok(MergeFeedsOptions {
        channel,
        site_dir,
        signing_key_file: key_file,
    })
}

fn apply_merge_feeds_flag(
    root: &Path,
    pair: &[&str],
    site_dir: &mut Option<PathBuf>,
    key_file: &mut Option<PathBuf>,
) -> BuildResult<()> {
    let [flag, val] = pair else {
        return Err(format!("release merge-feeds {}: expected value", pair[0]));
    };
    match *flag {
        "--site-dir" => *site_dir = Some(resolve_rel(root, Path::new(val))),
        "--signing-key-file" => *key_file = Some(resolve_rel(root, Path::new(val))),
        _ => return Err(format!("release merge-feeds {flag:?}: unexpected flag")),
    }
    Ok(())
}

/// Merge per-platform subdirectories under `<site_dir>/releases/<channel>/<platform>/` into `<site_dir>/releases/<channel>/`.
pub(crate) fn run_merge_feeds(root: &Path, opts: &MergeFeedsOptions) -> BuildResult<()> {
    let channel_dir = opts.site_dir.join("releases").join(opts.channel.as_str());
    let updates = load_site_update_manifests(&channel_dir, opts.channel)?;
    let seed = resolve_signing_seed(root, opts.signing_key_file.as_deref())?;
    let merged_update = merge_update_manifests(&updates)?;
    write_signed_update(&channel_dir, &merged_update, &seed)?;
    let releases = load_site_release_manifests(&channel_dir)?;
    if !releases.is_empty() {
        let merged_rel = merge_release_manifests(&releases)?;
        write_merged_release_and_checksums(&channel_dir, &merged_rel)?;
    }
    Ok(())
}

/// Merge previously uploaded sibling-platform manifests from `peer_dir` with `out_dir` before `gh release upload`.
pub(crate) fn merge_peer_manifests_into_out_dir(
    peer_dir: &Path,
    out_dir: &Path,
    current: ReleasePlatform,
    signing_seed: &str,
) -> BuildResult<()> {
    let (updates, releases) = collect_peer_manifests(peer_dir, out_dir, current)?;
    if !updates.is_empty() {
        let merged = merge_update_manifests(&updates)?;
        write_signed_update(out_dir, &merged, signing_seed)?;
    }
    if !releases.is_empty() {
        let merged_rel = merge_release_manifests(&releases)?;
        let json = serde_json::to_string_pretty(&merged_rel).map_err(|e| e.to_string())? + "\n";
        write_text(&out_dir.join("release-manifest.json"), &json)?;
    }
    Ok(())
}

fn collect_peer_manifests(
    peer_dir: &Path,
    out_dir: &Path,
    current: ReleasePlatform,
) -> BuildResult<(Vec<UpdateManifest>, Vec<ReleaseManifest>)> {
    let (mut updates, mut releases) = (Vec::new(), Vec::new());
    for plat in SPECIFIC_PLATFORMS {
        let dir = if plat == current { out_dir } else { peer_dir };
        let up = dir.join(plat.update_manifest_filename());
        let rel = dir.join(plat.release_manifest_filename());
        push_if_present(&mut updates, &up, parse_update_manifest)?;
        push_if_present(&mut releases, &rel, parse_release_manifest)?;
    }
    Ok((updates, releases))
}

fn push_if_present<T>(
    list: &mut Vec<T>,
    path: &Path,
    parser: fn(&Path) -> BuildResult<T>,
) -> BuildResult<()> {
    if path.is_file() {
        list.push(parser(path)?);
    }
    Ok(())
}

fn load_site_update_manifests(
    channel_dir: &Path,
    expected: Channel,
) -> BuildResult<Vec<UpdateManifest>> {
    let mut found = Vec::new();
    for plat in SPECIFIC_PLATFORMS {
        let path = channel_dir.join(plat.as_str()).join("update-manifest.json");
        if path.is_file() {
            let parsed = parse_update_manifest(&path)?;
            verify_manifest_channel(&path, &parsed, expected)?;
            found.push(parsed);
        }
    }
    if found.is_empty() {
        let msg = "expected at least one platform update-manifest.json";
        return Err(format!("merge-feeds {}: {msg}", channel_dir.display()));
    }
    Ok(found)
}

fn verify_manifest_channel(
    path: &Path,
    manifest: &UpdateManifest,
    expected: Channel,
) -> BuildResult<()> {
    if manifest.channel != expected {
        return Err(format!(
            "{}: channel {:?} does not match {:?}",
            path.display(),
            manifest.channel.as_str(),
            expected.as_str()
        ));
    }
    Ok(())
}

fn load_site_release_manifests(channel_dir: &Path) -> BuildResult<Vec<ReleaseManifest>> {
    let mut found = Vec::new();
    for plat in SPECIFIC_PLATFORMS {
        let path = channel_dir
            .join(plat.as_str())
            .join("release-manifest.json");
        push_if_present(&mut found, &path, parse_release_manifest)?;
    }
    Ok(found)
}

fn parse_update_manifest(path: &Path) -> BuildResult<UpdateManifest> {
    let raw = read_text(path)?;
    serde_json::from_str(&raw).map_err(|err| format!("{}: {err}", path.display()))
}

fn parse_release_manifest(path: &Path) -> BuildResult<ReleaseManifest> {
    let raw = read_text(path)?;
    serde_json::from_str(&raw).map_err(|err| format!("{}: {err}", path.display()))
}

pub(crate) fn merge_update_manifests(manifests: &[UpdateManifest]) -> BuildResult<UpdateManifest> {
    let newest = select_newest_update_manifest(manifests)?;
    let mut by_key: BTreeMap<(String, String, String), UpdateArtifact> = BTreeMap::new();
    for item in manifests {
        for art in &item.artifacts {
            let stamped = stamp_artifact_version(art, &item.product_version);
            insert_newest_artifact(&mut by_key, stamped)?;
        }
    }
    let artifacts = by_key.into_values().collect();
    Ok(UpdateManifest {
        artifacts,
        ..newest.clone()
    })
}

fn insert_newest_artifact(
    by_key: &mut BTreeMap<(String, String, String), UpdateArtifact>,
    candidate: UpdateArtifact,
) -> BuildResult<()> {
    let key = (
        candidate.platform.clone(),
        candidate.arch.clone(),
        candidate.install_kind.clone(),
    );
    if let Some(existing) = by_key.get(&key)
        && !is_newer_artifact(&candidate, existing)?
    {
        return Ok(());
    }
    by_key.insert(key, candidate);
    Ok(())
}

fn is_newer_artifact(candidate: &UpdateArtifact, existing: &UpdateArtifact) -> BuildResult<bool> {
    match (
        candidate.product_version.as_deref(),
        existing.product_version.as_deref(),
    ) {
        (Some(cand), Some(prev)) => Ok(compare_product_versions(cand, prev)? == Ordering::Greater),
        (Some(_), None) => Ok(true),
        _ => Ok(false),
    }
}

fn stamp_artifact_version(art: &UpdateArtifact, version: &str) -> UpdateArtifact {
    let mut stamped = art.clone();
    if stamped.product_version.is_none() {
        stamped.product_version = Some(version.to_owned());
    }
    stamped
}

fn select_newest_update_manifest(manifests: &[UpdateManifest]) -> BuildResult<&UpdateManifest> {
    let mut best = manifests
        .first()
        .ok_or("merge_update_manifests: expected nonempty slice")?;
    for candidate in &manifests[1..] {
        let cmp = compare_product_versions(&candidate.product_version, &best.product_version)?;
        if cmp == Ordering::Greater
            || (cmp == Ordering::Equal && candidate.published_at_unix > best.published_at_unix)
        {
            best = candidate;
        }
    }
    Ok(best)
}

pub(crate) fn merge_release_manifests(
    manifests: &[ReleaseManifest],
) -> BuildResult<ReleaseManifest> {
    let newest = select_newest_release_manifest(manifests)?;
    let mut artifacts = BTreeMap::new();
    for item in manifests {
        for (name, digest) in &item.artifacts {
            artifacts.insert(name.clone(), digest.clone());
        }
    }
    Ok(ReleaseManifest {
        artifacts,
        ..newest.clone()
    })
}

fn select_newest_release_manifest(manifests: &[ReleaseManifest]) -> BuildResult<&ReleaseManifest> {
    let mut best = manifests
        .first()
        .ok_or("merge_release_manifests: expected nonempty slice")?;
    for candidate in &manifests[1..] {
        if compare_product_versions(&candidate.version, &best.version)? == Ordering::Greater {
            best = candidate;
        }
    }
    Ok(best)
}

fn write_signed_update(
    dir: &Path,
    manifest: &UpdateManifest,
    signing_seed: &str,
) -> BuildResult<()> {
    let path = dir.join("update-manifest.json");
    let json = serde_json::to_string_pretty(manifest).map_err(|e| e.to_string())? + "\n";
    write_text(&path, &json)?;
    sign_manifest_file(&path, signing_seed, &dir.join("update-manifest.json.sig"))
}

const MERGED_META_FILES: &[&str] = &[
    "release-manifest.json",
    "update-manifest.json",
    "update-manifest.json.sig",
];

fn write_merged_release_and_checksums(dir: &Path, manifest: &ReleaseManifest) -> BuildResult<()> {
    let json = serde_json::to_string_pretty(manifest).map_err(|e| e.to_string())? + "\n";
    write_text(&dir.join("release-manifest.json"), &json)?;
    let mut entries = manifest.artifacts.clone();
    for &meta in MERGED_META_FILES {
        let path = dir.join(meta);
        if path.is_file() {
            entries.insert(meta.to_owned(), sha256(&path)?);
        }
    }
    let sums: String = entries.iter().map(|(n, d)| format!("{d}  {n}\n")).collect();
    write_text(&dir.join("checksums.txt"), &sums)
}

pub(super) fn resolve_signing_seed(
    root: &Path,
    signing_key_file: Option<&Path>,
) -> BuildResult<String> {
    if let Some(path) = signing_key_file {
        return Ok(read_text(&resolve_rel(root, path))?.trim().to_owned());
    }
    std::env::var("OBLIKOVATI_UPDATE_SIGNING_KEY")
        .ok()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            "release: missing Ed25519 signing key (set OBLIKOVATI_UPDATE_SIGNING_KEY or pass --signing-key-file)".to_owned()
        })
}
