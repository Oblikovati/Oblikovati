// SPDX-License-Identifier: GPL-2.0-only

use crate::executable_names::APPLICATION_TARGETS;
use crate::{cargo_tree::Metadata, process::BuildResult, tree::read_text, version::api_field};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReleaseConfig {
    pub(crate) product: Product,
    pub(crate) api: ReleasedDependency,
    pub(crate) kernel: ReleasedDependency,
    pub(crate) linuxdeploy: Download,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub(crate) struct Product {
    pub(crate) major: u64,
    pub(crate) resources: String,
    #[serde(default)]
    pub(crate) preview_ready: bool,
    pub(crate) publication_ready: bool,
    pub(crate) document_schema: String,
    pub(crate) reference_key: String,
    pub(crate) c_abi: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReleasedDependency {
    pub(crate) repository: String,
    pub(crate) version: String,
    pub(crate) revision: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Download {
    pub(crate) url: String,
    pub(crate) sha256: String,
}

pub(crate) fn load(root: &Path) -> BuildResult<ReleaseConfig> {
    toml::from_str(&read_text(&root.join("release.toml"))?).map_err(|error| {
        format!("release.toml: expected the documented release configuration: {error}")
    })
}

pub(crate) fn hex_digest(value: &str, length: usize) -> bool {
    value.len() == length
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

pub(crate) fn validate_pin(dependency: &ReleasedDependency) -> BuildResult<()> {
    api_field(&dependency.version)?;
    if !hex_digest(&dependency.revision, 40) {
        return Err(format!(
            "{} revision {:?}: expected the released package's 40-digit commit",
            dependency.repository, dependency.revision
        ));
    }
    if !["Oblikovati/Oblikovati.API", "Oblikovati/Martensite"]
        .contains(&dependency.repository.as_str())
    {
        return Err(format!(
            "dependency repository {:?}: expected the API or kernel owner",
            dependency.repository
        ));
    }
    Ok(())
}

pub(crate) fn require_application(workspaces: &[Metadata]) -> BuildResult<()> {
    for (package_name, binary_name) in APPLICATION_TARGETS {
        let found = workspaces
            .iter()
            .flat_map(|workspace| &workspace.packages)
            .any(|package| {
                package.name == package_name
                    && package.targets.iter().any(|target| {
                        target.name == binary_name && target.kind.iter().any(|kind| kind == "bin")
                    })
            });
        if !found {
            return Err(format!(
                "application package {package_name:?}, binary {binary_name:?}: expected both required Rust targets"
            ));
        }
    }
    Ok(())
}

pub(crate) fn preview_ready(config: &ReleaseConfig) -> BuildResult<()> {
    if !config.product.preview_ready && !config.product.publication_ready {
        return Err(
            "preview-ready = false: preview publication is disabled in release.toml".into(),
        );
    }
    require_compatibility_ids(&config.product)?;
    require_pinned_linuxdeploy(&config.linuxdeploy)
}

pub(crate) fn publication_ready(config: &ReleaseConfig) -> BuildResult<()> {
    if !config.product.publication_ready {
        return Err("publication-ready = false: R9 application, package, install/update/rollback, and add-in acceptance is incomplete (#3560)".into());
    }
    require_compatibility_ids(&config.product)?;
    require_pinned_linuxdeploy(&config.linuxdeploy)
}

fn require_compatibility_ids(product: &Product) -> BuildResult<()> {
    for (name, value) in [
        ("document-schema", &product.document_schema),
        ("reference-key", &product.reference_key),
        ("c-abi", &product.c_abi),
    ] {
        if value.is_empty() || value == "pending" {
            return Err(format!(
                "{name} = {value:?}: expected a verified compatibility identifier"
            ));
        }
    }
    Ok(())
}

fn require_pinned_linuxdeploy(download: &Download) -> BuildResult<()> {
    if download.url.starts_with("https://") && hex_digest(&download.sha256, 64) {
        return Ok(());
    }
    Err(format!(
        "linuxdeploy url={:?} sha256={:?}: expected HTTPS URL and 64-char SHA-256 before publication",
        download.url, download.sha256
    ))
}

#[cfg(test)]
#[path = "release_config_tests.rs"]
pub(crate) mod tests;
