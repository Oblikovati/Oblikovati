// SPDX-License-Identifier: GPL-2.0-only
//! GPG-signed DNF/YUM RPM repository generator (`#4317`).

use super::RepoOptions;
use crate::{
    packaging::copy_file,
    process::{BuildResult, Runner, execute},
    tree::{all_files, write_text},
};
use std::{fs, path::Path};

const RPM_ARCHES: [&str; 2] = ["x86_64", "aarch64"];

/// Sign `.rpm` headers (`rpmsign`), build `repodata/repomd.xml` (`createrepo_c`),
/// detach-sign `repomd.xml.asc`, and emit `oblikovati.repo` (`gpgcheck=1`, `repo_gpgcheck=1`).
pub(crate) fn generate_rpm_repo(
    root: &Path,
    runner: &dyn Runner,
    opts: &RepoOptions,
) -> BuildResult<()> {
    let channel = opts.channel.as_str();
    let mut staged_any = false;
    for arch in RPM_ARCHES {
        let arch_dir = opts.out_dir.join(channel).join(arch);
        fs::create_dir_all(&arch_dir).map_err(|e| format!("{}: {e}", arch_dir.display()))?;
        let count = copy_arch_rpms(&opts.input_dir, &arch_dir, arch)?;
        staged_any |= count > 0;
        if let Some(key) = &opts.gpg_key {
            sign_arch_rpms(root, runner, &arch_dir, key)?;
        }
        execute(
            runner,
            root,
            &["createrepo_c", "--update", &arch_dir.to_string_lossy()],
        )?;
        if let Some(key) = &opts.gpg_key {
            sign_repomd(root, runner, &arch_dir, key)?;
        }
    }
    if !staged_any {
        return Err(format!(
            "rpm-repo input {}: expected at least one .rpm package",
            opts.input_dir.display()
        ));
    }
    write_text(
        &opts.out_dir.join("oblikovati.repo"),
        &render_dnf_repo(&opts.base_url, channel),
    )
}

/// Render a DNF/YUM `.repo` descriptor enforcing both package and metadata GPG verification.
pub(crate) fn render_dnf_repo(base_url: &str, channel: &str) -> String {
    format!(
        "[oblikovati-{channel}]\n\
         name=Oblikovati ({channel})\n\
         baseurl={base_url}/rpm/{channel}/$basearch\n\
         enabled=1\n\
         gpgcheck=1\n\
         repo_gpgcheck=1\n\
         gpgkey={base_url}/oblikovati-release.asc\n"
    )
}

fn copy_arch_rpms(input_dir: &Path, arch_dir: &Path, arch: &str) -> BuildResult<usize> {
    let suffix = format!(".{arch}.rpm");
    let mut count = 0;
    for file in all_files(input_dir)? {
        let name = file.file_name().unwrap_or_default().to_string_lossy();
        if name.ends_with(&suffix) {
            copy_file(&file, &arch_dir.join(name.as_ref()))?;
            count += 1;
        }
    }
    Ok(count)
}

fn sign_arch_rpms(root: &Path, runner: &dyn Runner, arch_dir: &Path, key: &str) -> BuildResult<()> {
    for file in all_files(arch_dir)? {
        if file.extension().is_some_and(|e| e == "rpm") {
            let key_def = format!("_gpg_name {key}");
            execute(
                runner,
                root,
                &[
                    "rpmsign",
                    "--define",
                    &key_def,
                    "--addsign",
                    &file.to_string_lossy(),
                ],
            )?;
        }
    }
    Ok(())
}

fn sign_repomd(root: &Path, runner: &dyn Runner, arch_dir: &Path, key: &str) -> BuildResult<()> {
    let repomd = arch_dir.join("repodata/repomd.xml");
    let asc = arch_dir.join("repodata/repomd.xml.asc");
    execute(
        runner,
        root,
        &[
            "gpg",
            "--batch",
            "--yes",
            "--local-user",
            key,
            "--detach-sign",
            "--armor",
            "--output",
            &asc.to_string_lossy(),
            &repomd.to_string_lossy(),
        ],
    )
}
