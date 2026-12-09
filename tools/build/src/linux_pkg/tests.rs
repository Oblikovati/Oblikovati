// SPDX-License-Identifier: GPL-2.0-only
//! Unit and live `dpkg-deb` tests for Linux `.deb` and `.rpm` package builders (`#4316`).

use super::*;
use crate::{
    packaging::tests::resources_fixture,
    process::{SystemRunner, tests::FakeRunner},
    tree::{all_files, relative_name, tests::FixtureTree},
};
use std::collections::BTreeSet;

fn seed_stage(tree: &FixtureTree) -> PathBuf {
    resources_fixture(tree);
    tree.put("stage/bin/oblikovati", "gui-elf");
    tree.put("stage/bin/oblikovati-cli", "cli-elf");
    tree.put("stage/bin/oblikovati-thumbnailer", "thumb-elf");
    tree.put("stage/lib/libTKernel.so.7", "private-martensite-lib");
    tree.put("stage/LICENSE", "GPL-2.0-only");
    tree.put("stage/release-manifest.json", "{}");
    tree.root().join("stage")
}

#[test]
fn stable_and_nightly_fhs_trees_have_zero_file_collisions_and_private_lib_dir() {
    let tree = FixtureTree::new();
    let stage = seed_stage(&tree);

    let stable_meta =
        LinuxPackageMeta::new("x86_64-unknown-linux-gnu", "0.0016900.1.0", "1796700000").unwrap();
    let nightly_meta = LinuxPackageMeta::new(
        "x86_64-unknown-linux-gnu",
        "0.0016900.1.0-nightly.26120712",
        "1796700000",
    )
    .unwrap();

    let stable_root = tree.root().join("fhs-stable");
    let nightly_root = tree.root().join("fhs-nightly");
    stage_fhs_tree(tree.root(), &stage, &stable_meta, &stable_root).unwrap();
    stage_fhs_tree(tree.root(), &stage, &nightly_meta, &nightly_root).unwrap();

    assert!(
        stable_root
            .join("usr/lib/oblikovati/libTKernel.so.7")
            .is_file()
    );
    assert!(
        nightly_root
            .join("usr/lib/oblikovati-nightly/libTKernel.so.7")
            .is_file()
    );
    assert!(!stable_root.join("usr/lib/libTKernel.so.7").exists());
    assert!(stable_root.join("usr/bin/oblikovati-thumbnailer").is_file());
    assert!(
        stable_root
            .join("usr/share/bash-completion/completions/oblikovati-cli")
            .is_file()
    );

    let paths = |dir: &Path| -> BTreeSet<String> {
        all_files(dir)
            .unwrap()
            .iter()
            .map(|p| relative_name(dir, p).unwrap())
            .filter(|rel| !rel.starts_with("usr/share/icons/hicolor/"))
            .collect()
    };
    let overlap: Vec<_> = paths(&stable_root)
        .intersection(&paths(&nightly_root))
        .cloned()
        .collect();
    assert!(overlap.is_empty(), "channel path collisions: {overlap:?}");

    let arm_meta =
        LinuxPackageMeta::new("aarch64-unknown-linux-gnu", "0.0016900.1.0", "1796700000").unwrap();
    assert_eq!(arm_meta.deb_arch, "arm64");
    assert_eq!(arm_meta.rpm_arch, "aarch64");
    assert!(LinuxPackageMeta::new("x86_64-pc-windows-msvc", "0.0016900.1.0", "0").is_err());
}

#[test]
fn builds_real_deb_with_dpkg_deb_and_renders_valid_rpm_spec() {
    let tree = FixtureTree::new();
    let stage = seed_stage(&tree);
    let dist = tree.root().join("dist");

    // Test real dpkg-deb on Linux host when installed!
    if Path::new("/usr/bin/dpkg-deb").is_file() {
        let runner = FakeRunner::default();
        runner
            .replies
            .borrow_mut()
            .push_back(Ok("1796700000".into()));
        let meta = LinuxPackageMeta::new("x86_64-unknown-linux-gnu", "0.0016900.1.0", "1796700000")
            .unwrap();
        let pkg_root = tree.root().join("deb-stage");
        stage_fhs_tree(tree.root(), &stage, &meta, &pkg_root).unwrap();
        write_debian_control(&pkg_root, &meta).unwrap();
        fs::create_dir_all(&dist).unwrap();
        let out_deb = dist.join(meta.deb_filename());
        SystemRunner
            .output_env(
                tree.root(),
                "dpkg-deb",
                &[
                    "--root-owner-group",
                    "--build",
                    &pkg_root.to_string_lossy(),
                    &out_deb.to_string_lossy(),
                ],
                &[("SOURCE_DATE_EPOCH", "1796700000")],
            )
            .unwrap();
        let info = SystemRunner
            .output(
                tree.root(),
                "dpkg-deb",
                &["--info", &out_deb.to_string_lossy()],
            )
            .unwrap();
        assert!(info.contains("Package: oblikovati"));
        assert!(info.contains("libvulkan1"));
        assert!(info.contains("shared-mime-info"));
        let contents = SystemRunner
            .output(
                tree.root(),
                "dpkg-deb",
                &["--contents", &out_deb.to_string_lossy()],
            )
            .unwrap();
        assert!(contents.contains("./usr/lib/oblikovati/libTKernel.so.7"));
        assert!(contents.contains("./usr/bin/oblikovati-thumbnailer"));
    }

    // RPM spec check
    let rpm_meta =
        LinuxPackageMeta::new("aarch64-unknown-linux-gnu", "0.0016900.1.0", "1796700000").unwrap();
    let payload = tree.root().join("rpm-payload");
    stage_fhs_tree(tree.root(), &stage, &rpm_meta, &payload).unwrap();
    let spec = render_rpm_spec(&rpm_meta, &payload).unwrap();
    assert!(spec.contains("AutoReqProv: no"));
    assert!(spec.contains("vulkan-loader"));
    assert!(spec.contains("/usr/lib/oblikovati/libTKernel.so.7"));
}

#[test]
fn stage_fhs_tree_fails_closed_when_thumbnailer_binary_is_missing() {
    let tree = FixtureTree::new();
    resources_fixture(&tree);
    tree.put("stage/bin/oblikovati", "gui-elf");
    tree.put("stage/bin/oblikovati-cli", "cli-elf");
    let meta =
        LinuxPackageMeta::new("x86_64-unknown-linux-gnu", "0.0016900.1.0", "1796700000").unwrap();
    let err = stage_fhs_tree(
        tree.root(),
        &tree.root().join("stage"),
        &meta,
        &tree.root().join("fhs"),
    )
    .unwrap_err();
    assert!(err.contains("oblikovati-thumbnailer"), "{err}");
}
