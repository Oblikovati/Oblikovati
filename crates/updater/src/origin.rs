// SPDX-License-Identifier: GPL-2.0-only
//! Runtime `InstallOrigin` detection and Package-Manager Ownership Rule (ADR-0049).

use crate::ports::{CommandExecutor, FileSystem};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Release distribution channel.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum UpdateChannel {
    Stable,
    Nightly,
}

impl UpdateChannel {
    /// Parse a channel string (`stable` or `nightly`/`preview`).
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "stable" => Some(Self::Stable),
            "nightly" | "preview" => Some(Self::Nightly),
            _ => None,
        }
    }

    /// Canonical lowercase name.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Stable => "stable",
            Self::Nightly => "nightly",
        }
    }

    /// Linux `.deb`/`.rpm` package name for this channel.
    pub const fn linux_package_name(self) -> &'static str {
        match self {
            Self::Stable => "oblikovati",
            Self::Nightly => "oblikovati-nightly",
        }
    }

    /// Arch Linux AUR package name for this channel.
    pub const fn aur_package_name(self) -> &'static str {
        match self {
            Self::Stable => "oblikovati-bin",
            Self::Nightly => "oblikovati-nightly-bin",
        }
    }

    /// Windows MSI `UpgradeCode` GUID for this channel.
    pub const fn windows_upgrade_code(self) -> &'static str {
        match self {
            Self::Stable => "{8A4F2C1E-6B3D-4E91-9A02-7D1F5B8C4E01}",
            Self::Nightly => "{8A4F2C1E-6B3D-4E91-9A02-7D1F5B8C4E02}",
        }
    }

    /// macOS `CFBundleIdentifier` for this channel (`ADR-0049`).
    pub const fn macos_bundle_id(self) -> &'static str {
        match self {
            Self::Stable => "org.oblikovati.app",
            Self::Nightly => "org.oblikovati.preview",
        }
    }

    /// macOS `.app` bundle directory name for this channel (`ADR-0049`).
    pub const fn macos_app_name(self) -> &'static str {
        match self {
            Self::Stable => "Oblikovati.app",
            Self::Nightly => "Oblikovati Preview.app",
        }
    }

    /// Default signed release manifest HTTPS URL for this channel.
    pub const fn default_manifest_url(self) -> &'static str {
        match self {
            Self::Stable => "https://downloads.oblikovati.org/releases/stable/update-manifest.json",
            Self::Nightly => {
                "https://downloads.oblikovati.org/releases/nightly/update-manifest.json"
            }
        }
    }

    /// Default detached Ed25519 signature HTTPS URL for this channel.
    pub const fn default_signature_url(self) -> &'static str {
        match self {
            Self::Stable => {
                "https://downloads.oblikovati.org/releases/stable/update-manifest.json.sig"
            }
            Self::Nightly => {
                "https://downloads.oblikovati.org/releases/nightly/update-manifest.json.sig"
            }
        }
    }
}

/// Detected installation mechanism governing whether self-upgrade may mutate files.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InstallOrigin {
    LinuxDeb,
    LinuxRpm,
    LinuxPacmanAur,
    LinuxAppImage,
    LinuxStandalone,
    WindowsMsiPerUser,
    WindowsMsiPerMachine,
    WindowsPortable,
    MacOsAppBundle,
    MacOsHomebrewCask,
}

/// Structured native upgrade instructions emitted for package-manager-owned installs.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
pub struct PackageManagerAction {
    pub origin: InstallOrigin,
    pub command: String,
    pub privileged_command: Option<String>,
}

impl InstallOrigin {
    /// Returns `true` when an external OS package manager owns the installed files.
    pub const fn is_package_managed(self) -> bool {
        matches!(
            self,
            Self::LinuxDeb | Self::LinuxRpm | Self::LinuxPacmanAur | Self::MacOsHomebrewCask
        )
    }

    /// Human-readable origin badge for CLI and declarative Software Update UI.
    pub const fn badge_label(self) -> &'static str {
        match self {
            Self::LinuxDeb => "APT (.deb) Package",
            Self::LinuxRpm => "DNF/RPM Package",
            Self::LinuxPacmanAur => "AUR Package",
            Self::LinuxAppImage => "Linux AppImage",
            Self::LinuxStandalone => "Linux Standalone",
            Self::WindowsMsiPerUser => "Windows Per-User Setup",
            Self::WindowsMsiPerMachine => "Windows Per-Machine Setup",
            Self::WindowsPortable => "Windows Portable",
            Self::MacOsAppBundle => "macOS App Bundle",
            Self::MacOsHomebrewCask => "Homebrew Cask",
        }
    }

    /// Return exact package-manager upgrade command when owned by a system package manager.
    pub fn package_manager_action(self, channel: UpdateChannel) -> Option<PackageManagerAction> {
        let pkg = channel.linux_package_name();
        let aur = channel.aur_package_name();
        match self {
            Self::LinuxDeb => Some(PackageManagerAction {
                origin: self,
                command: format!(
                    "sudo apt-get update && sudo apt-get install --only-upgrade {pkg}"
                ),
                privileged_command: Some(format!("pkexec apt-get install -y --only-upgrade {pkg}")),
            }),
            Self::LinuxRpm => Some(PackageManagerAction {
                origin: self,
                command: format!("sudo dnf upgrade {pkg}"),
                privileged_command: Some(format!("pkexec dnf upgrade -y {pkg}")),
            }),
            Self::LinuxPacmanAur => Some(PackageManagerAction {
                origin: self,
                command: format!("paru -Syu {aur}"),
                privileged_command: None,
            }),
            Self::MacOsHomebrewCask => Some(PackageManagerAction {
                origin: self,
                command: format!("brew upgrade --cask {pkg}"),
                privileged_command: None,
            }),
            _ => None,
        }
    }
}

/// Inputs describing the running process for hermetic `InstallOrigin` detection.
#[derive(Clone, Debug)]
pub struct OriginProbe {
    pub target_os: String,
    pub exe_path: PathBuf,
    pub channel: UpdateChannel,
}

impl OriginProbe {
    /// Construct a probe for the current host OS and executable path.
    pub fn current(exe_path: PathBuf, channel: UpdateChannel) -> Self {
        Self {
            target_os: std::env::consts::OS.to_owned(),
            exe_path,
            channel,
        }
    }
}

/// Detect the active `InstallOrigin` without mutating any system state.
pub fn detect_install_origin(
    probe: &OriginProbe,
    fs: &dyn FileSystem,
    cmd: &dyn CommandExecutor,
) -> InstallOrigin {
    match probe.target_os.as_str() {
        "linux" => detect_linux_origin(probe, fs, cmd),
        "windows" => detect_windows_origin(probe, cmd),
        "macos" => detect_macos_origin(probe, fs),
        _ => InstallOrigin::LinuxStandalone,
    }
}

fn detect_linux_origin(
    probe: &OriginProbe,
    fs: &dyn FileSystem,
    cmd: &dyn CommandExecutor,
) -> InstallOrigin {
    if fs.env_var("APPIMAGE").is_some() {
        return InstallOrigin::LinuxAppImage;
    }
    let pkg = probe.channel.linux_package_name();
    if has_dpkg_record(pkg, fs) {
        return InstallOrigin::LinuxDeb;
    }
    if has_rpm_owner(&probe.exe_path, cmd) {
        return InstallOrigin::LinuxRpm;
    }
    if has_pacman_record(probe.channel.aur_package_name(), fs) {
        return InstallOrigin::LinuxPacmanAur;
    }
    InstallOrigin::LinuxStandalone
}

fn has_dpkg_record(pkg: &str, fs: &dyn FileSystem) -> bool {
    let list_plain = PathBuf::from(format!("/var/lib/dpkg/info/{pkg}.list"));
    let list_amd64 = PathBuf::from(format!("/var/lib/dpkg/info/{pkg}:amd64.list"));
    let list_arm64 = PathBuf::from(format!("/var/lib/dpkg/info/{pkg}:arm64.list"));
    fs.exists(&list_plain) || fs.exists(&list_amd64) || fs.exists(&list_arm64)
}

fn has_rpm_owner(exe: &Path, cmd: &dyn CommandExecutor) -> bool {
    let exe_str = exe.to_string_lossy();
    cmd.run("rpm", &["-qf", &exe_str])
        .is_ok_and(|out| out.status == 0 && !out.stdout.trim().is_empty())
}

fn has_pacman_record(aur_pkg: &str, fs: &dyn FileSystem) -> bool {
    let local_dir = Path::new("/var/lib/pacman/local");
    let Ok(entries) = fs.list_dir(local_dir) else {
        return false;
    };
    let prefix = format!("{aur_pkg}-");
    entries.iter().any(|entry| {
        entry
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|name| name.starts_with(&prefix))
    })
}

fn detect_windows_origin(probe: &OriginProbe, cmd: &dyn CommandExecutor) -> InstallOrigin {
    let code = probe.channel.windows_upgrade_code();
    let hkcu = format!(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\{code}");
    if reg_key_exists(&hkcu, cmd) {
        return InstallOrigin::WindowsMsiPerUser;
    }
    let hklm = format!(r"HKLM\Software\Microsoft\Windows\CurrentVersion\Uninstall\{code}");
    if reg_key_exists(&hklm, cmd) {
        return InstallOrigin::WindowsMsiPerMachine;
    }
    InstallOrigin::WindowsPortable
}

fn reg_key_exists(key: &str, cmd: &dyn CommandExecutor) -> bool {
    cmd.run("reg", &["query", key])
        .is_ok_and(|out| out.status == 0)
}

fn detect_macos_origin(probe: &OriginProbe, fs: &dyn FileSystem) -> InstallOrigin {
    let pkg = probe.channel.linux_package_name();
    let arm_cask = PathBuf::from(format!("/opt/homebrew/Caskroom/{pkg}"));
    let intel_cask = PathBuf::from(format!("/usr/local/Caskroom/{pkg}"));
    if fs.exists(&arm_cask) || fs.exists(&intel_cask) {
        return InstallOrigin::MacOsHomebrewCask;
    }
    InstallOrigin::MacOsAppBundle
}
