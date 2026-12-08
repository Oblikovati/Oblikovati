// SPDX-License-Identifier: GPL-2.0-only
//! Deterministic FHS-compliant Linux `.deb` and `.rpm` package builders (`#4316`, `ADR-0049`).

pub(crate) mod completions;
#[cfg(test)]
mod tests;

use crate::{
    channel::{Channel, ChannelIdentity},
    distribution::sha256,
    executable_names::{CLI_BINARY, GUI_BINARY, THUMBNAILER_BINARY},
    packaging::{copy_file, copy_tree},
    platform::validate_version,
    process::{BuildResult, Runner},
    tree::{all_files, read_text, write_text},
};
use std::{
    fs,
    path::{Path, PathBuf},
};

const ALL_MIME_TYPES: &str = "application/x-oblikovati-part;application/x-oblikovati-assembly;application/x-oblikovati-drawing;application/x-oblikovati-presentation;application/x-oblikovati-ifeature;application/x-oblikovati-legacy;";

const RPM_SPEC_HEADER: &str = "\
Summary: Parametric, feature-based mechanical CAD application
License: GPL-2.0-only
URL: https://github.com/Oblikovati/Oblikovati
AutoReqProv: no
Requires: glibc, vulkan-loader, libX11, libwayland-client, shared-mime-info, hicolor-icon-theme";

const RPM_POST_HOOKS: &str = "\
%post
update-mime-database /usr/share/mime >/dev/null 2>&1 || :
update-desktop-database /usr/share/applications >/dev/null 2>&1 || :
gtk-update-icon-cache -q /usr/share/icons/hicolor >/dev/null 2>&1 || :

%postun
update-mime-database /usr/share/mime >/dev/null 2>&1 || :
update-desktop-database /usr/share/applications >/dev/null 2>&1 || :";

/// Resolved metadata for a Linux `.deb` or `.rpm` package build.
#[derive(Clone, Debug)]
pub(crate) struct LinuxPackageMeta {
    pub(crate) identity: ChannelIdentity,
    pub(crate) version: String,
    pub(crate) deb_arch: &'static str,
    pub(crate) rpm_arch: &'static str,
    pub(crate) source_date_epoch: String,
}

impl LinuxPackageMeta {
    /// Derive channel-aware `.deb`/`.rpm` package metadata from `target` and `version`.
    pub(crate) fn new(target: &str, version: &str, epoch: &str) -> BuildResult<Self> {
        validate_version(version)?;
        let (deb_arch, rpm_arch) = linux_arches(target)?;
        Ok(Self {
            identity: Channel::from_version(version).identity(),
            version: version.to_owned(),
            deb_arch,
            rpm_arch,
            source_date_epoch: epoch.trim().to_owned(),
        })
    }

    pub(crate) fn cli_bin_name(&self) -> String {
        if self.identity.channel == Channel::Stable {
            CLI_BINARY.into()
        } else {
            format!("{}-cli", self.identity.package_name)
        }
    }

    pub(crate) fn thumb_bin_name(&self) -> String {
        if self.identity.channel == Channel::Stable {
            THUMBNAILER_BINARY.into()
        } else {
            format!("{}-thumbnailer", self.identity.package_name)
        }
    }

    pub(crate) fn deb_filename(&self) -> String {
        format!(
            "{}_{}_{}.deb",
            self.identity.package_name,
            self.version.replace('-', "~"),
            self.deb_arch
        )
    }

    pub(crate) fn rpm_filename(&self) -> String {
        format!(
            "{}-{}-1.{}.rpm",
            self.identity.package_name,
            rpm_version(&self.version),
            self.rpm_arch
        )
    }
}

fn linux_arches(target: &str) -> BuildResult<(&'static str, &'static str)> {
    match target {
        "x86_64-unknown-linux-gnu" => Ok(("amd64", "x86_64")),
        "aarch64-unknown-linux-gnu" => Ok(("arm64", "aarch64")),
        other => Err(format!(
            "Linux package target {other:?}: expected x86_64 or aarch64 linux-gnu"
        )),
    }
}

/// Stage an FHS-compliant Linux filesystem tree under `dest_root` (zero collisions across channels).
pub(crate) fn stage_fhs_tree(
    root: &Path,
    stage: &Path,
    meta: &LinuxPackageMeta,
    dest_root: &Path,
) -> BuildResult<()> {
    if dest_root.exists() {
        fs::remove_dir_all(dest_root).map_err(|e| format!("clear {}: {e}", dest_root.display()))?;
    }
    stage_binaries(stage, meta, dest_root)?;
    stage_private_libs(stage, meta, dest_root)?;
    stage_shared_resources(root, stage, meta, dest_root)?;
    stage_desktop_metadata(root, meta, dest_root)?;
    stage_completions(meta, dest_root)
}

/// Build a reproducible `.deb` package under `dist_dir` using `dpkg-deb --root-owner-group`.
pub(crate) fn build_deb(
    root: &Path,
    runner: &dyn Runner,
    stage: &Path,
    target: &str,
    version: &str,
    dist_dir: &Path,
) -> BuildResult<PathBuf> {
    let meta = LinuxPackageMeta::new(target, version, &git_epoch(root, runner)?)?;
    let pkg_root = root
        .join("target/linux-pkg/deb")
        .join(format!("{}-{}", meta.identity.package_name, meta.deb_arch));
    stage_fhs_tree(root, stage, &meta, &pkg_root)?;
    write_debian_control(&pkg_root, &meta)?;
    fs::create_dir_all(dist_dir).map_err(|e| format!("{}: {e}", dist_dir.display()))?;
    let out_deb = dist_dir.join(meta.deb_filename());
    run_dpkg_deb(root, runner, &pkg_root, &out_deb, &meta.source_date_epoch)?;
    sha256(&out_deb)?;
    Ok(out_deb)
}

fn run_dpkg_deb(
    root: &Path,
    runner: &dyn Runner,
    pkg_root: &Path,
    out_deb: &Path,
    epoch: &str,
) -> BuildResult<()> {
    let args = [
        "--root-owner-group",
        "--build",
        &pkg_root.to_string_lossy(),
        &out_deb.to_string_lossy(),
    ];
    runner.output_env(root, "dpkg-deb", &args, &[("SOURCE_DATE_EPOCH", epoch)])?;
    Ok(())
}

/// Build a reproducible `.rpm` package under `dist_dir` using `rpmbuild`.
pub(crate) fn build_rpm(
    root: &Path,
    runner: &dyn Runner,
    stage: &Path,
    target: &str,
    version: &str,
    dist_dir: &Path,
) -> BuildResult<PathBuf> {
    let meta = LinuxPackageMeta::new(target, version, &git_epoch(root, runner)?)?;
    let dir = format!("{}-{}", meta.identity.package_name, meta.rpm_arch);
    let rpm_top = root.join("target/linux-pkg/rpm").join(dir);
    let spec = prepare_rpm_build(root, stage, &meta, &rpm_top)?;
    fs::create_dir_all(dist_dir).map_err(|e| format!("{}: {e}", dist_dir.display()))?;
    run_rpmbuild(root, runner, &meta, &rpm_top, &spec)?;
    copy_built_rpm(&rpm_top, &meta, dist_dir)
}

fn copy_built_rpm(
    rpm_top: &Path,
    meta: &LinuxPackageMeta,
    dist_dir: &Path,
) -> BuildResult<PathBuf> {
    let name = meta.rpm_filename();
    let out_rpm = dist_dir.join(&name);
    copy_file(
        &rpm_top.join("RPMS").join(meta.rpm_arch).join(name),
        &out_rpm,
    )?;
    Ok(out_rpm)
}

fn prepare_rpm_build(
    root: &Path,
    stage: &Path,
    meta: &LinuxPackageMeta,
    rpm_top: &Path,
) -> BuildResult<PathBuf> {
    let payload_root = rpm_top.join("PAYLOAD");
    stage_fhs_tree(root, stage, meta, &payload_root)?;
    let spec_path = rpm_top.join(format!("{}.spec", meta.identity.package_name));
    write_text(&spec_path, &render_rpm_spec(meta, &payload_root)?)?;
    Ok(spec_path)
}

fn run_rpmbuild(
    root: &Path,
    runner: &dyn Runner,
    meta: &LinuxPackageMeta,
    rpm_top: &Path,
    spec_path: &Path,
) -> BuildResult<()> {
    let topdir = format!("_topdir {}", rpm_top.display());
    let spec = spec_path.to_string_lossy();
    let args = ["-bb", "--target", meta.rpm_arch, "--define", &topdir, &spec];
    let env = [("SOURCE_DATE_EPOCH", meta.source_date_epoch.as_str())];
    runner.output_env(root, "rpmbuild", &args, &env).map(|_| ())
}

/// Render a deterministic RPM `.spec` file with explicit system requires and private `/usr/lib/<pkg>`.
pub(crate) fn render_rpm_spec(meta: &LinuxPackageMeta, payload_root: &Path) -> BuildResult<String> {
    let pkg = meta.identity.package_name;
    let ver = rpm_version(&meta.version);
    let ch = meta.identity.channel.as_str();
    let files_list = collect_rpm_file_list(payload_root)?;
    let payload = payload_root.display();
    Ok(format!(
        "Name: {pkg}\nVersion: {ver}\nRelease: 1\n{RPM_SPEC_HEADER}\n\n\
         %description\nOblikovati parametric mechanical CAD ({ch} channel).\n\n\
         %install\nmkdir -p %{{buildroot}}\ncp -a \"{payload}/.\" %{{buildroot}}/\n\n\
         %files\n{files_list}\n{RPM_POST_HOOKS}\n"
    ))
}

fn collect_rpm_file_list(payload_root: &Path) -> BuildResult<String> {
    let mut files_list = String::new();
    for file in all_files(payload_root)? {
        let rel = file
            .strip_prefix(payload_root)
            .map_err(|e| e.to_string())?
            .to_string_lossy()
            .replace('\\', "/");
        files_list.push_str(&format!("/{rel}\n"));
    }
    Ok(files_list)
}

fn stage_binaries(stage: &Path, meta: &LinuxPackageMeta, dest_root: &Path) -> BuildResult<()> {
    let (bin_dir, src_bin) = (dest_root.join("usr/bin"), stage.join("bin"));
    copy_if_present(
        &src_bin.join(CLI_BINARY),
        &bin_dir.join(meta.cli_bin_name()),
    )?;
    copy_if_present(
        &src_bin.join(GUI_BINARY),
        &bin_dir.join(meta.identity.package_name),
    )?;
    // Fail closed: stage_desktop_metadata registers /usr/share/thumbnailers/<pkg>.thumbnailer.
    let thumb_src = src_bin.join(THUMBNAILER_BINARY);
    if !thumb_src.is_file() {
        return Err(format!(
            "staged thumbnailer {}: required Linux thumbnailer binary is missing",
            thumb_src.display()
        ));
    }
    copy_file(&thumb_src, &bin_dir.join(meta.thumb_bin_name()))
}

fn copy_if_present(src: &Path, dst: &Path) -> BuildResult<()> {
    if !src.is_file() {
        return Ok(());
    }
    copy_file(src, dst)
}

fn stage_private_libs(stage: &Path, meta: &LinuxPackageMeta, dest_root: &Path) -> BuildResult<()> {
    let lib_src = stage.join("lib");
    if !lib_src.is_dir() {
        return Ok(());
    }
    let private_lib = dest_root.join("usr/lib").join(meta.identity.package_name);
    copy_tree(&lib_src, &private_lib)
}

fn stage_shared_resources(
    root: &Path,
    stage: &Path,
    meta: &LinuxPackageMeta,
    dest_root: &Path,
) -> BuildResult<()> {
    let share_pkg = dest_root.join("usr/share").join(meta.identity.package_name);
    copy_dir_if_present(&stage.join("share/oblikovati-rust"), &share_pkg)?;
    for meta_file in ["LICENSE", "release-manifest.json"] {
        copy_if_present(&stage.join(meta_file), &share_pkg.join(meta_file))?;
    }
    copy_dir_if_present(
        &root.join("packaging/resources/icons/hicolor"),
        &dest_root.join("usr/share/icons/hicolor"),
    )
}

fn copy_dir_if_present(src: &Path, dst: &Path) -> BuildResult<()> {
    if !src.is_dir() {
        return Ok(());
    }
    copy_tree(src, dst)
}

fn stage_desktop_metadata(
    root: &Path,
    meta: &LinuxPackageMeta,
    dest_root: &Path,
) -> BuildResult<()> {
    write_desktop_entry(meta, dest_root)?;
    let mime_src = root.join("packaging/resources/linux/org.oblikovati.xml");
    let mime_dst = dest_root.join(format!(
        "usr/share/mime/packages/{}.xml",
        meta.identity.desktop_id
    ));
    copy_if_present(&mime_src, &mime_dst)?;
    write_thumbnailer_entry(meta, dest_root)?;
    stage_metainfo(root, meta, dest_root)
}

fn write_desktop_entry(meta: &LinuxPackageMeta, dest_root: &Path) -> BuildResult<()> {
    let id = meta.identity;
    let desktop = format!(
        "[Desktop Entry]\nType=Application\nVersion=1.5\nName={}\nExec={} %F\nIcon=oblikovati\nTerminal=false\nCategories=Graphics;3DGraphics;Engineering;\nMimeType={ALL_MIME_TYPES}\nStartupNotify=true\n",
        id.display_name, id.package_name
    );
    write_text(
        &dest_root.join(format!("usr/share/applications/{}.desktop", id.desktop_id)),
        &desktop,
    )
}

fn write_thumbnailer_entry(meta: &LinuxPackageMeta, dest_root: &Path) -> BuildResult<()> {
    let thumb = format!(
        "[Thumbnailer Entry]\nTryExec={0}\nExec={0} --size %s %i %o\nMimeType={ALL_MIME_TYPES}\n",
        meta.thumb_bin_name()
    );
    write_text(
        &dest_root.join(format!(
            "usr/share/thumbnailers/{}.thumbnailer",
            meta.identity.package_name
        )),
        &thumb,
    )
}

fn stage_metainfo(root: &Path, meta: &LinuxPackageMeta, dest_root: &Path) -> BuildResult<()> {
    let src = root.join("packaging/resources/linux/org.oblikovati.Oblikovati.metainfo.xml");
    if !src.is_file() {
        return Ok(());
    }
    let text = read_text(&src)?.replace("org.oblikovati.Oblikovati", meta.identity.desktop_id);
    write_text(
        &dest_root.join(format!(
            "usr/share/metainfo/{}.metainfo.xml",
            meta.identity.desktop_id
        )),
        &text,
    )
}

fn stage_completions(meta: &LinuxPackageMeta, dest_root: &Path) -> BuildResult<()> {
    let cli = meta.cli_bin_name();
    write_text(
        &dest_root.join(format!("usr/share/bash-completion/completions/{cli}")),
        &completions::bash_completion(&cli),
    )?;
    write_text(
        &dest_root.join(format!("usr/share/zsh/site-functions/_{cli}")),
        &completions::zsh_completion(&cli),
    )?;
    write_text(
        &dest_root.join(format!("usr/share/fish/vendor_completions.d/{cli}.fish")),
        &completions::fish_completion(&cli),
    )
}

fn write_debian_control(pkg_root: &Path, meta: &LinuxPackageMeta) -> BuildResult<()> {
    let debian = pkg_root.join("DEBIAN");
    write_text(&debian.join("control"), &render_debian_control(meta))?;
    write_debian_hooks(&debian)
}

fn render_debian_control(meta: &LinuxPackageMeta) -> String {
    format!(
        "Package: {}\n\
         Version: {}\n\
         Section: graphics\n\
         Priority: optional\n\
         Architecture: {}\n\
         Maintainer: Oblikovati Project <maintainers@oblikovati.org>\n\
         Depends: libc6, libvulkan1, libx11-6, libwayland-client0, shared-mime-info, hicolor-icon-theme\n\
         Description: Parametric, feature-based mechanical CAD application ({} channel)\n",
        meta.identity.package_name,
        meta.version.replace('-', "~"),
        meta.deb_arch,
        meta.identity.channel.as_str()
    )
}

fn write_debian_hooks(debian: &Path) -> BuildResult<()> {
    let hook = "#!/bin/sh\nset -e\nupdate-mime-database /usr/share/mime >/dev/null 2>&1 || true\nupdate-desktop-database /usr/share/applications >/dev/null 2>&1 || true\n";
    for script in ["postinst", "postrm"] {
        let path = debian.join(script);
        write_text(&path, hook)?;
        set_exec_mode(&path)?;
    }
    Ok(())
}

fn rpm_version(version: &str) -> String {
    version.replace('-', "~")
}

fn git_epoch(root: &Path, runner: &dyn Runner) -> BuildResult<String> {
    let out = runner.output(root, "git", &["show", "-s", "--format=%ct", "HEAD"])?;
    Ok(out.trim().to_owned())
}

#[cfg(unix)]
fn set_exec_mode(path: &Path) -> BuildResult<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))
        .map_err(|e| format!("chmod {}: {e}", path.display()))
}

#[cfg(not(unix))]
fn set_exec_mode(_path: &Path) -> BuildResult<()> {
    Ok(())
}
