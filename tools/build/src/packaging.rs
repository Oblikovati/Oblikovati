// SPDX-License-Identifier: GPL-2.0-only

use crate::executable_names::{CLI_BINARY, CLI_PACKAGE, GUI_BINARY, GUI_PACKAGE, binary_filename};
use crate::{
    display_broker::{self, DisplayCommand},
    distribution::{new_manifest, sha256},
    platform::{Platform, platform, validate_version},
    process::{BuildResult, Runner},
    release_config::ReleaseConfig,
    tree::{all_files as source_files, relative_name, write_text},
};
use std::{
    fs,
    path::{Component, Path, PathBuf},
};

pub(crate) const REQUIRED_RESOURCES: &[&str] = &[
    "icons/oblikovati.svg",
    "icons/oblikovati.png",
    "icons/oblikovati.ico",
    "icons/Oblikovati.icns",
    "icons/hicolor/256x256/apps/oblikovati.png",
    "icons/hicolor/scalable/apps/oblikovati.svg",
    "icons/documents/opd.svg",
    "icons/documents/oad.svg",
    "icons/documents/odd.svg",
    "icons/documents/ord.svg",
    "icons/documents/oif.svg",
    "icons/documents/obk.svg",
    "fonts",
    "shaders",
    "templates",
    "catalogs",
    "NOTICES",
    "linux/org.oblikovati.Oblikovati.desktop",
    "linux/org.oblikovati.xml",
    "linux/oblikovati.thumbnailer",
    "linux/org.oblikovati.Oblikovati.metainfo.xml",
];

pub(crate) fn resources(root: &Path, config: &ReleaseConfig) -> BuildResult<PathBuf> {
    let relative = Path::new(&config.product.resources);
    if relative
        .components()
        .any(|component| !matches!(component, Component::Normal(_)))
        || relative.as_os_str().is_empty()
    {
        return Err(format!(
            "resources {:?}: expected a relative path inside the repository",
            config.product.resources
        ));
    }
    let directory = root.join(relative);
    for required in REQUIRED_RESOURCES {
        let path = directory.join(required);
        if !path.exists() || source_files(&path)?.is_empty() {
            return Err(format!(
                "resource {}: required nonempty application resource is missing",
                path.display()
            ));
        }
    }
    Ok(directory)
}

pub(crate) fn copy_tree(source: &Path, destination: &Path) -> BuildResult<()> {
    for file in source_files(source)? {
        let relative = relative_name(source, &file)?;
        copy_file(&file, &destination.join(relative))?;
    }
    Ok(())
}

pub(crate) fn copy_file(source: &Path, destination: &Path) -> BuildResult<()> {
    sha256(source)?;
    let parent = destination
        .parent()
        .ok_or_else(|| format!("{}: expected a parent directory", destination.display()))?;
    fs::create_dir_all(parent).map_err(|error| format!("{}: {error}", parent.display()))?;
    fs::copy(source, destination).map_err(|error| {
        format!(
            "copy {} to {}: {error}",
            source.display(),
            destination.display()
        )
    })?;
    Ok(())
}

pub(crate) fn build_product(
    root: &Path,
    runner: &dyn Runner,
    config: &ReleaseConfig,
    target: &str,
    version: &str,
) -> BuildResult<Platform> {
    validate_version(version)?;
    let platform = platform(target)?;
    let manifest = new_manifest(root, runner, config.clone(), version)?;
    let manifest_path = root.join("target/release-build.json");
    write_text(
        &manifest_path,
        &serde_json::to_string_pretty(&manifest).map_err(|error| error.to_string())?,
    )?;
    let mut args = vec![
        "build",
        "--locked",
        "--release",
        "--target",
        target,
        "-p",
        CLI_PACKAGE,
        "--bin",
        CLI_BINARY,
    ];
    if platform.head {
        args.extend(["-p", GUI_PACKAGE, "--bin", GUI_BINARY]);
    }
    let epoch = runner.output(root, "git", &["show", "-s", "--format=%ct", "HEAD"])?;
    print!(
        "{}",
        runner.output_env(
            root,
            "cargo",
            &args,
            &[
                (
                    "OBLIKOVATI_BUILD_MANIFEST",
                    &manifest_path.to_string_lossy()
                ),
                ("SOURCE_DATE_EPOCH", epoch.trim())
            ]
        )?
    );
    Ok(platform)
}

pub(crate) fn stage_product(
    root: &Path,
    config: &ReleaseConfig,
    platform: Platform,
) -> BuildResult<PathBuf> {
    let stage = root.join("target/package").join(platform.target);
    if stage.exists() {
        fs::remove_dir_all(&stage)
            .map_err(|error| format!("clear generated stage {}: {error}", stage.display()))?;
    }
    for name in [CLI_BINARY, GUI_BINARY]
        .iter()
        .take(if platform.head { 2 } else { 1 })
    {
        let binary = binary_filename(name, platform.target);
        copy_file(
            &root
                .join("target")
                .join(platform.target)
                .join("release")
                .join(&binary),
            &stage.join("bin").join(binary),
        )?;
    }
    copy_file(&root.join("LICENSE"), &stage.join("LICENSE"))?;
    copy_file(
        &root.join("target/release-build.json"),
        &stage.join("release-manifest.json"),
    )?;
    copy_tree(
        &resources(root, config)?,
        &stage.join("share/oblikovati-rust"),
    )?;
    Ok(stage)
}

pub(crate) fn smoke(
    root: &Path,
    runner: &dyn Runner,
    platform: Platform,
    installed: &Path,
    version: &str,
) -> BuildResult<()> {
    let directory = if installed
        .extension()
        .is_some_and(|extension| extension == "app")
    {
        "Contents/MacOS"
    } else {
        "bin"
    };
    let executable = installed
        .join(directory)
        .join(if platform.target.contains("windows") {
            "oblikovati-cli.exe"
        } else {
            "oblikovati-cli"
        });
    let output = runner.output(installed, &executable.to_string_lossy(), &["--version"])?;
    if !output.contains(version) {
        return Err(format!("installed version {output:?}: expected {version}"));
    }
    // The application owns this test: it must open the installed GUI and exercise C ABI add-ins.
    let script = root
        .join("packaging/smoke")
        .join(format!("{}.sh", platform.target));
    if !script.is_file() {
        return Err(format!(
            "{}: required native package smoke test has not been ported",
            script.display()
        ));
    }
    run_smoke_script(root, runner, platform, installed, &script)
}

fn run_smoke_script(
    root: &Path,
    runner: &dyn Runner,
    platform: Platform,
    installed: &Path,
    script: &Path,
) -> BuildResult<()> {
    let args = [
        script.to_string_lossy().into_owned(),
        installed.to_string_lossy().into_owned(),
    ];
    if uses_managed_linux_smoke(root, platform) {
        return run_linux_smoke(root, runner, installed, &args);
    }
    run_direct_smoke(runner, installed, &args)
}

fn uses_managed_linux_smoke(root: &Path, platform: Platform) -> bool {
    platform.target.contains("linux") && platform.head && root.join("tools/with-xvfb.sh").is_file()
}

fn run_direct_smoke(runner: &dyn Runner, installed: &Path, args: &[String; 2]) -> BuildResult<()> {
    let env = [("XMODIFIERS", "@im=none")];
    print!(
        "{}",
        runner.output_env(installed, "bash", &[&args[0], &args[1]], &env)?
    );
    Ok(())
}

fn run_linux_smoke(
    root: &Path,
    runner: &dyn Runner,
    installed: &Path,
    args: &[String],
) -> BuildResult<()> {
    let broker = display_broker::plan_single_display(root, true, false)?;
    let cmd = DisplayCommand {
        root,
        workspace: installed,
        program: "bash",
        args,
        extra_env: &[("XMODIFIERS", "@im=none")],
    };
    display_broker::stream_with_display(runner, &broker, &cmd)
}

#[cfg(test)]
#[path = "packaging_tests.rs"]
pub(crate) mod tests;
