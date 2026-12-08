// SPDX-License-Identifier: GPL-2.0-only

use crate::process::BuildResult;
use serde::Serialize;

#[derive(Clone, Copy, Debug, Serialize)]
pub(crate) struct Platform {
    pub(crate) target: &'static str,
    pub(crate) runner: &'static str,
    pub(crate) suffix: &'static str,
    pub(crate) head: bool,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct CiMatrixEntry {
    pub(crate) target: &'static str,
    pub(crate) runner: &'static str,
    pub(crate) suffix: &'static str,
    pub(crate) head: bool,
    pub(crate) shard: String,
}

pub(crate) const LINUX_NATIVE_SHARDS: usize = 4;

pub(crate) fn ci_matrix() -> Vec<CiMatrixEntry> {
    let mut entries = Vec::new();
    for entry in PLATFORMS {
        if entry.target == "x86_64-unknown-linux-gnu" {
            for shard in 1..=LINUX_NATIVE_SHARDS {
                entries.push(CiMatrixEntry {
                    target: entry.target,
                    runner: entry.runner,
                    suffix: entry.suffix,
                    head: entry.head,
                    shard: format!("hash:{shard}/{LINUX_NATIVE_SHARDS}"),
                });
            }
        } else {
            entries.push(CiMatrixEntry {
                target: entry.target,
                runner: entry.runner,
                suffix: entry.suffix,
                head: entry.head,
                shard: String::new(),
            });
        }
    }
    entries
}

pub(crate) const PLATFORMS: [Platform; 6] = [
    Platform {
        target: "x86_64-unknown-linux-gnu",
        runner: "ubuntu-24.04",
        suffix: "linux-amd64",
        head: true,
    },
    Platform {
        target: "aarch64-unknown-linux-gnu",
        runner: "ubuntu-24.04-arm",
        suffix: "linux-arm64",
        head: false,
    },
    Platform {
        target: "x86_64-pc-windows-msvc",
        runner: "windows-2025",
        suffix: "windows-amd64",
        head: true,
    },
    Platform {
        target: "aarch64-pc-windows-msvc",
        runner: "windows-11-arm",
        suffix: "windows-arm64",
        head: false,
    },
    Platform {
        target: "x86_64-apple-darwin",
        runner: "macos-26-intel",
        suffix: "macos-amd64",
        head: true,
    },
    Platform {
        target: "aarch64-apple-darwin",
        // #3795: actions/runner-images#13518 retired Sonoma on 2026-11-02.
        runner: "macos-26",
        suffix: "macos-arm64",
        head: true,
    },
];

pub(crate) fn platform(target: &str) -> BuildResult<Platform> {
    PLATFORMS
        .iter()
        .find(|platform| platform.target == target)
        .copied()
        .ok_or_else(|| {
            format!("target {target:?}: expected a target in the six-platform release matrix")
        })
}

pub(crate) fn validate_version(version: &str) -> BuildResult<()> {
    let pattern = regex::Regex::new(r"^[0-9]+\.[0-9]+\.[0-9]+\.[0-9]+(?:-nightly\.[0-9]{8})?$")
        .expect("constant product version pattern");
    if !pattern.is_match(version) {
        return Err(format!(
            "version {version:?}: expected MAJOR.API.MINOR.PATCH[-nightly.YYMMDDHH]"
        ));
    }
    Ok(())
}

pub(crate) fn artifact_names(version: &str) -> BuildResult<Vec<String>> {
    validate_version(version)?;
    let pkg = crate::channel::Channel::from_version(version)
        .identity()
        .package_name;
    let mut names = cli_artifact_names(version);
    for suffix in [
        "linux-amd64.AppImage",
        "windows-amd64.zip",
        "macos-universal.zip",
    ] {
        names.push(format!("oblikovati-rust-{version}-{suffix}"));
    }
    names.extend(native_installer_names(version, pkg)?);
    names.sort();
    Ok(names)
}

fn cli_artifact_names(version: &str) -> Vec<String> {
    PLATFORMS
        .iter()
        .map(|platform| {
            let extension = if platform.target.contains("windows") {
                "zip"
            } else {
                "tar.gz"
            };
            format!(
                "oblikovati-rust-cli-{version}-{}.{}",
                platform.suffix, extension
            )
        })
        .collect()
}

fn native_installer_names(version: &str, pkg: &str) -> BuildResult<Vec<String>> {
    let mut names = Vec::new();
    for target in ["x86_64-unknown-linux-gnu", "aarch64-unknown-linux-gnu"] {
        let meta = crate::linux_pkg::LinuxPackageMeta::new(target, version, "0")?;
        names.push(meta.deb_filename());
        names.push(meta.rpm_filename());
    }
    for suffix in ["windows-amd64", "windows-arm64"] {
        names.push(format!("{pkg}-{version}-{suffix}.msi"));
    }
    names.push(crate::macos_pkg::dmg_filename(version));
    names.push(crate::macos_pkg::pkg_filename(version));
    Ok(names)
}

#[cfg(test)]
#[path = "platform_tests.rs"]
mod tests;
