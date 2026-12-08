// SPDX-License-Identifier: GPL-2.0-only
//! Multi-arch GPG-signed APT repository and `oblikovati-archive-keyring` builder (`#4317`).

use super::RepoOptions;
use crate::{
    distribution::sha256,
    packaging::copy_file,
    process::{BuildResult, Runner, execute},
    tree::{all_files, write_text},
};
use flate2::{Compression, write::GzEncoder};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
};

const APT_ARCHES: [&str; 2] = ["amd64", "arm64"];
const EMPTY_SHA256: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

/// Generate multi-arch `pool/`, `dists/<channel>/main/binary-{amd64,arm64}/Packages(.gz)`,
/// `Release`, optional GPG `InRelease`/`Release.gpg`, and DEB822 `.sources` + keyring `.deb`.
pub(crate) fn generate_apt_repo(
    root: &Path,
    runner: &dyn Runner,
    opts: &RepoOptions,
) -> BuildResult<()> {
    let debs = stage_channel_pool(opts)?;
    let dist_dir = opts.out_dir.join("dists").join(opts.channel.as_str());
    let release_entries = build_all_arch_indices(root, runner, &opts.out_dir, &dist_dir, &debs)?;
    write_and_sign_release(root, runner, opts, &dist_dir, &release_entries)?;
    write_deb822_sources(opts)?;
    if let Some(pub_key) = &opts.keyring_pub {
        build_keyring_deb(root, runner, opts, pub_key)?;
    }
    Ok(())
}

fn stage_channel_pool(opts: &RepoOptions) -> BuildResult<Vec<PathBuf>> {
    let pool_dir = opts
        .out_dir
        .join("pool/main/o")
        .join(opts.channel.identity().package_name);
    fs::create_dir_all(&pool_dir).map_err(|e| format!("{}: {e}", pool_dir.display()))?;
    stage_pool_debs(&opts.input_dir, &pool_dir)
}

fn build_all_arch_indices(
    root: &Path,
    runner: &dyn Runner,
    repo_root: &Path,
    dist_dir: &Path,
    debs: &[PathBuf],
) -> BuildResult<BTreeMap<String, (u64, String)>> {
    let mut entries = BTreeMap::new();
    for arch in APT_ARCHES {
        write_arch_packages(root, runner, repo_root, dist_dir, arch, debs, &mut entries)?;
    }
    Ok(entries)
}

fn write_and_sign_release(
    root: &Path,
    runner: &dyn Runner,
    opts: &RepoOptions,
    dist_dir: &Path,
    entries: &BTreeMap<String, (u64, String)>,
) -> BuildResult<()> {
    let release_path = dist_dir.join("Release");
    write_text(
        &release_path,
        &render_release(opts.channel.as_str(), entries),
    )?;
    if let Some(key) = &opts.gpg_key {
        sign_apt_release(root, runner, &release_path, dist_dir, key)?;
    }
    Ok(())
}

/// Render a DEB822 `/etc/apt/sources.list.d/oblikovati.sources` descriptor using `Signed-By:`.
pub(crate) fn render_deb822_sources(base_url: &str, channel: &str) -> String {
    format!(
        "Types: deb\n\
         URIs: {base_url}/apt\n\
         Suites: {channel}\n\
         Components: main\n\
         Architectures: amd64 arm64\n\
         Signed-By: /usr/share/keyrings/oblikovati-archive-keyring.gpg\n"
    )
}

fn stage_pool_debs(input_dir: &Path, pool_dir: &Path) -> BuildResult<Vec<PathBuf>> {
    let mut staged = Vec::new();
    for file in all_files(input_dir)? {
        if file.extension().is_some_and(|e| e == "deb") {
            let name = file
                .file_name()
                .ok_or_else(|| format!("{}: missing filename", file.display()))?;
            let dest = pool_dir.join(name);
            copy_file(&file, &dest)?;
            staged.push(dest);
        }
    }
    if staged.is_empty() {
        return Err(format!(
            "apt-repo input {}: expected at least one .deb package",
            input_dir.display()
        ));
    }
    Ok(staged)
}

fn write_arch_packages(
    root: &Path,
    runner: &dyn Runner,
    repo_root: &Path,
    dist_dir: &Path,
    arch: &str,
    debs: &[PathBuf],
    release_entries: &mut BTreeMap<String, (u64, String)>,
) -> BuildResult<()> {
    let bin_dir = dist_dir.join("main").join(format!("binary-{arch}"));
    fs::create_dir_all(&bin_dir).map_err(|e| format!("{}: {e}", bin_dir.display()))?;
    let index = collect_arch_stanzas(root, runner, repo_root, debs, arch)?;
    let pkg_path = bin_dir.join("Packages");
    let gz_path = bin_dir.join("Packages.gz");
    write_text(&pkg_path, &index)?;
    fs::write(&gz_path, gzip_bytes(index.as_bytes())?)
        .map_err(|e| format!("{}: {e}", gz_path.display()))?;
    record_release_entry(dist_dir, &pkg_path, release_entries)?;
    record_release_entry(dist_dir, &gz_path, release_entries)
}

fn collect_arch_stanzas(
    root: &Path,
    runner: &dyn Runner,
    repo_root: &Path,
    debs: &[PathBuf],
    arch: &str,
) -> BuildResult<String> {
    let mut index = String::new();
    for deb in debs {
        if let Some(stanza) = deb_stanza_for_arch(root, runner, repo_root, deb, arch)? {
            index.push_str(&stanza);
            index.push('\n');
        }
    }
    Ok(index)
}

fn deb_stanza_for_arch(
    root: &Path,
    runner: &dyn Runner,
    repo_root: &Path,
    deb: &Path,
    arch: &str,
) -> BuildResult<Option<String>> {
    let control = runner.output(root, "dpkg-deb", &["--field", &deb.to_string_lossy()])?;
    if !control_matches_arch(&control, arch) {
        return Ok(None);
    }
    let rel = relative_unix_path(repo_root, deb)?;
    let size = file_size(deb)?;
    let digest = sha256(deb)?;
    Ok(Some(format!(
        "{}\nFilename: {rel}\nSize: {size}\nSHA256: {digest}\n",
        control.trim()
    )))
}

fn control_matches_arch(control: &str, arch: &str) -> bool {
    let expected = format!("Architecture: {arch}");
    control.lines().any(|line| {
        let trimmed = line.trim();
        trimmed == expected || trimmed == "Architecture: all"
    })
}

fn relative_unix_path(base: &Path, path: &Path) -> BuildResult<String> {
    Ok(path
        .strip_prefix(base)
        .map_err(|e| e.to_string())?
        .to_string_lossy()
        .replace('\\', "/"))
}

fn file_size(path: &Path) -> BuildResult<u64> {
    fs::metadata(path)
        .map(|m| m.len())
        .map_err(|e| format!("{}: {e}", path.display()))
}

fn record_release_entry(
    dist_dir: &Path,
    path: &Path,
    entries: &mut BTreeMap<String, (u64, String)>,
) -> BuildResult<()> {
    let rel = relative_unix_path(dist_dir, path)?;
    let size = file_size(path)?;
    let digest = if size == 0 {
        EMPTY_SHA256.into()
    } else {
        sha256(path)?
    };
    entries.insert(rel, (size, digest));
    Ok(())
}

fn render_release(channel: &str, entries: &BTreeMap<String, (u64, String)>) -> String {
    let mut out = format!(
        "Origin: Oblikovati\n\
         Label: Oblikovati {channel}\n\
         Suite: {channel}\n\
         Codename: {channel}\n\
         Architectures: amd64 arm64\n\
         Components: main\n\
         SHA256:\n"
    );
    for (rel, (size, digest)) in entries {
        out.push_str(&format!(" {digest} {size:>10} {rel}\n"));
    }
    out
}

fn sign_apt_release(
    root: &Path,
    runner: &dyn Runner,
    release_path: &Path,
    dist_dir: &Path,
    gpg_key: &str,
) -> BuildResult<()> {
    let rel = release_path.to_string_lossy();
    let inrel = dist_dir.join("InRelease").to_string_lossy().into_owned();
    let gpg_out = dist_dir.join("Release.gpg").to_string_lossy().into_owned();
    gpg_sign(root, runner, gpg_key, &["--clearsign"], &inrel, &rel)?;
    gpg_sign(
        root,
        runner,
        gpg_key,
        &["--detach-sign", "--armor"],
        &gpg_out,
        &rel,
    )
}

fn gpg_sign(
    root: &Path,
    runner: &dyn Runner,
    gpg_key: &str,
    mode: &[&str],
    output: &str,
    input: &str,
) -> BuildResult<()> {
    let mut args = vec!["gpg", "--batch", "--yes", "--local-user", gpg_key];
    args.extend_from_slice(mode);
    args.extend_from_slice(&["--output", output, input]);
    execute(runner, root, &args)
}

fn write_deb822_sources(opts: &RepoOptions) -> BuildResult<()> {
    let text = render_deb822_sources(&opts.base_url, opts.channel.as_str());
    write_text(&opts.out_dir.join("oblikovati.sources"), &text)
}

fn build_keyring_deb(
    root: &Path,
    runner: &dyn Runner,
    opts: &RepoOptions,
    pub_key: &Path,
) -> BuildResult<()> {
    let stage = root.join("target/linux-pkg/keyring-deb");
    stage_keyring_tree(&stage, opts, pub_key)?;
    let out = opts.out_dir.join(format!(
        "oblikovati-archive-keyring_{}_all.deb",
        opts.version
    ));
    let (s, o) = (stage.to_string_lossy(), out.to_string_lossy());
    execute(
        runner,
        root,
        &["dpkg-deb", "--root-owner-group", "--build", &s, &o],
    )
}

fn stage_keyring_tree(stage: &Path, opts: &RepoOptions, pub_key: &Path) -> BuildResult<()> {
    if stage.exists() {
        fs::remove_dir_all(stage).map_err(|e| format!("{}: {e}", stage.display()))?;
    }
    copy_file(
        pub_key,
        &stage.join("usr/share/keyrings/oblikovati-archive-keyring.gpg"),
    )?;
    write_text(
        &stage.join("etc/apt/sources.list.d/oblikovati.sources"),
        &render_deb822_sources(&opts.base_url, opts.channel.as_str()),
    )?;
    write_text(
        &stage.join("DEBIAN/control"),
        &keyring_control(&opts.version),
    )
}

fn keyring_control(version: &str) -> String {
    format!(
        "Package: oblikovati-archive-keyring\n\
         Version: {version}\n\
         Section: misc\n\
         Priority: optional\n\
         Architecture: all\n\
         Maintainer: Oblikovati Project <maintainers@oblikovati.org>\n\
         Description: GnuPG archive keyring and DEB822 source list for Oblikovati\n"
    )
}

fn gzip_bytes(data: &[u8]) -> BuildResult<Vec<u8>> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder
        .write_all(data)
        .map_err(|e| format!("gzip write: {e}"))?;
    encoder.finish().map_err(|e| format!("gzip finish: {e}"))
}
