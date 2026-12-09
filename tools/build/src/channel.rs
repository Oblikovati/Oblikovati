// SPDX-License-Identifier: GPL-2.0-only
//! Side-by-side `stable` vs `nightly` channel identities (ADR-0013, ADR-0049).

use crate::process::BuildResult;
use serde::{Deserialize, Serialize};

/// Supported Oblikovati distribution channels.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Channel {
    Stable,
    Nightly,
}

/// Complete OS-level identity set ensuring `stable` and `nightly` install side by side.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ChannelIdentity {
    pub(crate) channel: Channel,
    pub(crate) package_name: &'static str,
    pub(crate) aur_package: &'static str,
    pub(crate) desktop_id: &'static str,
    pub(crate) display_name: &'static str,
    pub(crate) macos_app_name: &'static str,
    pub(crate) macos_bundle_id: &'static str,
    pub(crate) windows_upgrade_code: &'static str,
    pub(crate) config_dir: &'static str,
}

const STABLE_IDENTITY: ChannelIdentity = ChannelIdentity {
    channel: Channel::Stable,
    package_name: "oblikovati",
    aur_package: "oblikovati-bin",
    desktop_id: "org.oblikovati.Oblikovati",
    display_name: "Oblikovati",
    macos_app_name: "Oblikovati.app",
    macos_bundle_id: "org.oblikovati.app",
    windows_upgrade_code: "{8A4F2C1E-6B3D-4E91-9A02-7D1F5B8C4E01}",
    config_dir: "oblikovati",
};

const NIGHTLY_IDENTITY: ChannelIdentity = ChannelIdentity {
    channel: Channel::Nightly,
    package_name: "oblikovati-nightly",
    aur_package: "oblikovati-nightly-bin",
    desktop_id: "org.oblikovati.Oblikovati.Nightly",
    display_name: "Oblikovati Preview",
    macos_app_name: "Oblikovati Preview.app",
    macos_bundle_id: "org.oblikovati.preview",
    windows_upgrade_code: "{8A4F2C1E-6B3D-4E91-9A02-7D1F5B8C4E02}",
    config_dir: "oblikovati-nightly",
};

impl Channel {
    /// Parse a channel name (`stable` or `nightly`/`preview`).
    pub(crate) fn parse(raw: &str) -> BuildResult<Self> {
        match raw {
            "stable" => Ok(Self::Stable),
            "nightly" | "preview" => Ok(Self::Nightly),
            other => Err(format!(
                "channel {other:?}: expected \"stable\" or \"nightly\""
            )),
        }
    }

    /// Infer the channel from a product version label.
    pub(crate) fn from_version(version: &str) -> Self {
        if version.contains("-nightly.") {
            Self::Nightly
        } else {
            Self::Stable
        }
    }

    /// Canonical lowercase label for manifests and directory layouts.
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Stable => "stable",
            Self::Nightly => "nightly",
        }
    }

    /// Return the non-colliding OS identity metadata for this channel.
    pub(crate) const fn identity(self) -> ChannelIdentity {
        match self {
            Self::Stable => STABLE_IDENTITY,
            Self::Nightly => NIGHTLY_IDENTITY,
        }
    }
}

#[cfg(test)]
#[path = "channel_tests.rs"]
mod tests;
