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
    let staging = stage_dmg_tree(root, runner, app, &channel)?;
    let output = root.join("dist").join(dmg_filename(version));
    ensure_parent(&output)?;
    run_hdiutil_create(root, runner, channel.display_name, &staging, &output)?;
    if let Some(id) = identity {
        signing::sign_and_notarize_dmg(root, runner, &output, id)?;
    }
    Ok(output)
}

fn stage_dmg_tree(
    root: &Path,
    runner: &dyn Runner,
    app: &Path,
    channel: &crate::channel::ChannelIdentity,
) -> BuildResult<PathBuf> {
    let staging = root.join("target/macos-dmg").join(channel.package_name);
    reset_dir(&staging)?;
    copy_tree(app, &staging.join(channel.macos_app_name))?;
    let link = staging.join("Applications").to_string_lossy().into_owned();
    execute(runner, root, &["ln", "-s", "/Applications", &link])?;
    Ok(staging)
}

fn run_hdiutil_create(
    root: &Path,
    runner: &dyn Runner,
    volname: &str,
    staging: &Path,
    output: &Path,
) -> BuildResult<()> {
    let (src, dst) = (staging.to_string_lossy(), output.to_string_lossy());
    execute(
        runner,
        root,
        &[
            "hdiutil",
            "create",
            "-volname",
            volname,
            "-srcfolder",
            &src,
            "-ov",
            "-format",
            "UDZO",
            &dst,
        ],
    )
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
    let comp_name = build_component_pkg(root, runner, app, &work, &channel, version)?;
    let dist_xml = work.join("distribution.xml");
    let xml = distribution_xml(
        channel.display_name,
        channel.macos_bundle_id,
        version,
        &comp_name,
    );
    write_text(&dist_xml, &xml)?;
    finalize_pkg(root, runner, &work, &dist_xml, version, identity)
}

fn build_component_pkg(
    root: &Path,
    runner: &dyn Runner,
    app: &Path,
    work: &Path,
    channel: &crate::channel::ChannelIdentity,
    version: &str,
) -> BuildResult<String> {
    let comp_name = format!("{}-component.pkg", channel.package_name);
    let comp_pkg = work.join(&comp_name);
    let pkg_ver = short_version(version)?;
    let pkg_id = format!("{}.pkg", channel.macos_bundle_id);
    run_pkgbuild(root, runner, app, &pkg_id, &pkg_ver, &comp_pkg)?;
    Ok(comp_name)
}

fn run_pkgbuild(
    root: &Path,
    runner: &dyn Runner,
    app: &Path,
    pkg_id: &str,
    pkg_ver: &str,
    comp_pkg: &Path,
) -> BuildResult<()> {
    let (app_s, comp_s) = (app.to_string_lossy(), comp_pkg.to_string_lossy());
    let args = [
        "pkgbuild",
        "--component",
        &app_s,
        "--install-location",
        "/Applications",
        "--identifier",
        pkg_id,
        "--version",
        pkg_ver,
        &comp_s,
    ];
    execute(runner, root, &args)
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
    let sign_installer = identity
        .and_then(|id| id.installer_id.as_deref())
        .is_some_and(|s| !s.is_empty());
    let unsigned = if sign_installer {
        work.join("unsigned-product.pkg")
    } else {
        final_pkg.clone()
    };
    run_productbuild(root, runner, dist_xml, work, &unsigned)?;
    if sign_installer && let Some(id) = identity {
        signing::sign_and_notarize_pkg(root, runner, &unsigned, &final_pkg, id)?;
    }
    Ok(final_pkg)
}

fn run_productbuild(
    root: &Path,
    runner: &dyn Runner,
    dist_xml: &Path,
    work: &Path,
    output: &Path,
) -> BuildResult<()> {
    let (xml_s, work_s, out_s) = (
        dist_xml.to_string_lossy(),
        work.to_string_lossy(),
        output.to_string_lossy(),
    );
    let args = [
        "productbuild",
        "--distribution",
        &xml_s,
        "--package-path",
        &work_s,
        &out_s,
    ];
    execute(runner, root, &args)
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
