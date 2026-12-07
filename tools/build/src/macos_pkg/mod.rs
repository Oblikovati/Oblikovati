// SPDX-License-Identifier: GPL-2.0-only
//! macOS universal `.dmg` disk image and `.pkg` installer builders (ADR-0049, #4319).

pub(crate) mod cask;

use crate::{
    channel::Channel,
    macos::short_version,
    packaging::copy_tree,
    platform::validate_version,
    process::{BuildResult, Runner, execute},
    signing::{self, SigningIdentity},
    tree::write_text,
};
use std::{
    fs,
    path::{Path, PathBuf},
};

/// Canonical universal `.dmg` filename for `version`.
pub(crate) fn dmg_filename(version: &str) -> String {
    let pkg = Channel::from_version(version).identity().package_name;
    format!("{pkg}-{version}-macos-universal.dmg")
}

/// Canonical universal `.pkg` filename for `version`.
pub(crate) fn pkg_filename(version: &str) -> String {
    let pkg = Channel::from_version(version).identity().package_name;
    format!("{pkg}-{version}-macos-universal.pkg")
}

/// Build a drag-to-`/Applications` universal `.dmg` using `hdiutil`, signing & notarizing if `identity` is provided.
pub(crate) fn build_dmg(
    root: &Path,
    runner: &dyn Runner,
    app: &Path,
    version: &str,
    identity: Option<&SigningIdentity>,
) -> BuildResult<PathBuf> {
    validate_version(version)?;
    let channel = Channel::from_version(version).identity();
    let staging = root.join("target/macos-dmg").join(channel.package_name);
    reset_dir(&staging)?;
    copy_tree(app, &staging.join(channel.macos_app_name))?;
    execute(
        runner,
        root,
        &[
            "ln",
            "-s",
            "/Applications",
            &staging.join("Applications").to_string_lossy(),
        ],
    )?;
    let output = root.join("dist").join(dmg_filename(version));
    ensure_parent(&output)?;
    execute(
        runner,
        root,
        &[
            "hdiutil",
            "create",
            "-volname",
            channel.display_name,
            "-srcfolder",
            &staging.to_string_lossy(),
            "-ov",
            "-format",
            "UDZO",
            &output.to_string_lossy(),
        ],
    )?;
    if let Some(id) = identity {
        signing::sign_and_notarize_dmg(root, runner, &output, id)?;
    }
    Ok(output)
}

/// Build an enterprise MDM-ready universal `.pkg` using `pkgbuild` + `productbuild` (+ `productsign` when signed).
pub(crate) fn build_pkg(
    root: &Path,
    runner: &dyn Runner,
    app: &Path,
    version: &str,
    identity: Option<&SigningIdentity>,
) -> BuildResult<PathBuf> {
    validate_version(version)?;
    let channel = Channel::from_version(version).identity();
    let work = root.join("target/macos-pkg").join(channel.package_name);
    reset_dir(&work)?;
    let comp_name = format!("{}-component.pkg", channel.package_name);
    let comp_pkg = work.join(&comp_name);
    let pkg_ver = short_version(version)?;
    execute(
        runner,
        root,
        &[
            "pkgbuild",
            "--component",
            &app.to_string_lossy(),
            "--install-location",
            "/Applications",
            "--identifier",
            &format!("{}.pkg", channel.macos_bundle_id),
            "--version",
            &pkg_ver,
            &comp_pkg.to_string_lossy(),
        ],
    )?;
    let dist_xml = work.join("distribution.xml");
    write_text(
        &dist_xml,
        &distribution_xml(
            channel.display_name,
            channel.macos_bundle_id,
            version,
            &comp_name,
        ),
    )?;
    finalize_pkg(root, runner, &work, &dist_xml, version, identity)
}

fn finalize_pkg(
    root: &Path,
    runner: &dyn Runner,
    work: &Path,
    dist_xml: &Path,
    version: &str,
    identity: Option<&SigningIdentity>,
) -> BuildResult<PathBuf> {
    let final_pkg = root.join("dist").join(pkg_filename(version));
    ensure_parent(&final_pkg)?;
    let unsigned = if identity.is_some() {
        work.join("unsigned-product.pkg")
    } else {
        final_pkg.clone()
    };
    execute(
        runner,
        root,
        &[
            "productbuild",
            "--distribution",
            &dist_xml.to_string_lossy(),
            "--package-path",
            &work.to_string_lossy(),
            &unsigned.to_string_lossy(),
        ],
    )?;
    if let Some(id) = identity {
        signing::sign_and_notarize_pkg(root, runner, &unsigned, &final_pkg, id)?;
    }
    Ok(final_pkg)
}

fn distribution_xml(title: &str, bundle_id: &str, version: &str, component_pkg: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n\
<installer-gui-script minSpecVersion=\"2\">\n\
  <title>{title} {version}</title>\n\
  <options customize=\"never\" require-scripts=\"false\" hostArchitectures=\"x86_64,arm64\"/>\n\
  <choices-outline>\n\
    <line choice=\"default\">\n\
      <line choice=\"{bundle_id}.pkg\"/>\n\
    </line>\n\
  </choices-outline>\n\
  <choice id=\"default\"/>\n\
  <choice id=\"{bundle_id}.pkg\" visible=\"false\">\n\
    <pkg-ref id=\"{bundle_id}.pkg\"/>\n\
  </choice>\n\
  <pkg-ref id=\"{bundle_id}.pkg\" version=\"{version}\" onConclusion=\"none\">{component_pkg}</pkg-ref>\n\
</installer-gui-script>\n"
    )
}

fn reset_dir(dir: &Path) -> BuildResult<()> {
    if dir.exists() {
        fs::remove_dir_all(dir).map_err(|err| format!("{}: {err}", dir.display()))?;
    }
    fs::create_dir_all(dir).map_err(|err| format!("{}: {err}", dir.display()))
}

fn ensure_parent(path: &Path) -> BuildResult<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|err| format!("{}: {err}", parent.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
