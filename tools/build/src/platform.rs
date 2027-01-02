// SPDX-License-Identifier: GPL-2.0-only

use crate::process::BuildResult;
use serde::Serialize;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum ReleasePlatform {
    #[default]
    All,
    Linux,
    Windows,
    Macos,
}

impl ReleasePlatform {
    pub(crate) fn parse(raw: &str) -> BuildResult<Self> {
        match raw {
            "all" | "" => Ok(Self::All),
            "linux" => Ok(Self::Linux),
            "windows" => Ok(Self::Windows),
            "macos" => Ok(Self::Macos),
            other => Err(format!(
                "release platform {other:?}: expected all, linux, windows, or macos"
            )),
        }
    }

    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Linux => "linux",
            Self::Windows => "windows",
            Self::Macos => "macos",
        }
    }

    pub(crate) fn matches_target(self, target: &str) -> bool {
        match self {
            Self::All => true,
            Self::Linux => target.contains("linux"),
            Self::Windows => target.contains("windows"),
            Self::Macos => target.contains("apple-darwin"),
        }
    }

    pub(crate) fn matches_artifact(self, filename: &str) -> bool {
        match self {
            Self::All => true,
            Self::Macos => filename.contains("-macos-"),
            Self::Windows => filename.contains("-windows-"),
            Self::Linux => !filename.contains("-macos-") && !filename.contains("-windows-"),
        }
    }

    pub(crate) const fn release_manifest_filename(self) -> &'static str {
        match self {
            Self::All => "release-manifest.json",
            Self::Linux => "release-manifest-linux.json",
            Self::Windows => "release-manifest-windows.json",
            Self::Macos => "release-manifest-macos.json",
        }
    }

    pub(crate) const fn update_manifest_filename(self) -> &'static str {
        match self {
            Self::All => "update-manifest.json",
            Self::Linux => "update-manifest-linux.json",
            Self::Windows => "update-manifest-windows.json",
            Self::Macos => "update-manifest-macos.json",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub(crate) struct VerifyUpgradeMatrixEntry {
    pub(crate) platform: &'static str,
    pub(crate) runner: &'static str,
}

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

/// Number of nextest hash partitions per target in the cross-platform `ci-native` matrix.
pub(crate) const CI_NATIVE_SHARDS: usize = 4;

pub(crate) fn platforms_for(filter: ReleasePlatform) -> Vec<Platform> {
    PLATFORMS
        .into_iter()
        .filter(|entry| filter.matches_target(entry.target))
        .collect()
}

#[cfg(test)]
pub(crate) fn ci_matrix() -> Vec<CiMatrixEntry> {
    ci_matrix_for(ReleasePlatform::All)
}

pub(crate) fn ci_matrix_for(filter: ReleasePlatform) -> Vec<CiMatrixEntry> {
    let mut entries = Vec::new();
    for entry in platforms_for(filter) {
        push_ci_entries(&mut entries, entry);
    }
    entries
}

/// The target that a pull request does not test. About 500 tests fail there in each job (#4481), and
/// its jobs use the places of the others for hours. The nightly build and `rust` still test it.
const NOT_IN_PULL_REQUESTS: &str = "aarch64-pc-windows-msvc";

/// The native jobs for the GitHub event with the name `event`.
pub(crate) fn ci_matrix_for_event(filter: ReleasePlatform, event: &str) -> Vec<CiMatrixEntry> {
    let mut entries = ci_matrix_for(filter);
    if event == "pull_request" {
        entries.retain(|entry| entry.target != NOT_IN_PULL_REQUESTS);
    }
    entries
}

pub(crate) fn verify_upgrade_matrix_for(filter: ReleasePlatform) -> Vec<VerifyUpgradeMatrixEntry> {
    const ALL_VERIFY: [VerifyUpgradeMatrixEntry; 3] = [
        VerifyUpgradeMatrixEntry {
            platform: "linux",
            runner: "ubuntu-24.04",
        },
        VerifyUpgradeMatrixEntry {
            platform: "windows",
            runner: "windows-2025",
        },
        VerifyUpgradeMatrixEntry {
            platform: "macos",
            runner: "macos-26",
        },
    ];
    ALL_VERIFY
        .into_iter()
        .filter(|e| filter == ReleasePlatform::All || e.platform == filter.as_str())
        .collect()
}

fn push_ci_entries(entries: &mut Vec<CiMatrixEntry>, entry: Platform) {
    for shard in 1..=CI_NATIVE_SHARDS {
        entries.push(ci_entry(entry, format!("hash:{shard}/{CI_NATIVE_SHARDS}")));
    }
}

fn ci_entry(entry: Platform, shard: String) -> CiMatrixEntry {
    CiMatrixEntry {
        target: entry.target,
        runner: entry.runner,
        suffix: entry.suffix,
        head: entry.head,
        shard,
    }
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
        head: true,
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
        head: true,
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

pub(crate) fn artifact_names_for(
    version: &str,
    filter: ReleasePlatform,
) -> BuildResult<Vec<String>> {
    Ok(artifact_names(version)?
        .into_iter()
        .filter(|name| filter.matches_artifact(name))
        .collect())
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
#[path = "platform_private_dependencies_tests.rs"]
mod private_dependencies_tests;

#[cfg(test)]
#[path = "platform_tests.rs"]
mod tests;
