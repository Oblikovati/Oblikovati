// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `cargo xtask doctor`.

use super::*;
use crate::{process::tests::FakeRunner, tree::tests::FixtureTree};

#[test]
fn classifies_vulkan_icds_and_parses_disk_headroom() {
    let tree = FixtureTree::new();
    tree.put("icd/lvp_icd.x86_64.json", "{}");
    let lvp = inspect_vulkan(&[tree.root().join("icd")], None);
    assert_eq!(lvp.mode, "lavapipe");
    assert_eq!(lvp.lavapipe_icds.len(), 1);

    tree.put("icd/nvidia_icd.json", "{}");
    let hw = inspect_vulkan(&[tree.root().join("icd")], None);
    assert_eq!(hw.mode, "hardware");
    assert_eq!(hw.hardware_icds.len(), 1);

    let none = inspect_vulkan(&[tree.root().join("missing")], None);
    assert_eq!(none.mode, "none");

    let df_out = "Filesystem 1024-blocks Used Available Capacity Mounted on\n/dev/sda1 1000000 100000 4194304 10% /\n";
    assert_eq!(parse_df_available_mb(df_out), Some(4096));
    assert_eq!(parse_df_available_mb("short"), None);
}

#[test]
fn collects_full_doctor_report_and_formats_text_and_json() {
    let tree = FixtureTree::new();
    tree.put("bin/Xvfb", "");
    tree.put("bin/openbox", "");
    let runner = FakeRunner::default();
    runner.replies.borrow_mut().extend([
        Ok("kache 2.0.0\n".into()),
        Ok("{\"hits\":42}\n".into()),
        Ok("fs 10 1 8388608 1% /\n".into()),
        Ok(".githooks\n".into()),
        Ok("rustc 1.101.0 (hash)\n".into()),
        Ok("cargo-nextest 0.9.100\n".into()),
        Ok("kache 2.0.0\n".into()),
        Ok("1.7.7\n".into()),
        Ok("10.9.0\n".into()),
        Ok("cargo-llvm-cov 0.9.1\n".into()),
    ]);
    let path_str = tree.root().join("bin").to_string_lossy().into_owned();
    let report = collect(tree.root(), &runner, &[], &path_str);
    assert!(report.kache.healthy);
    assert!(report.disk.sufficient);
    assert_eq!(report.hooks_path.as_deref(), Some(".githooks"));
    assert!(report.display.xvfb && report.display.openbox);
    assert!(report.tools.iter().all(|tool| tool.ok));
    let rendered = format_report(&report);
    assert!(rendered.contains("CPU cores:") && rendered.contains("tool rustc: [ok]"));
    assert!(run(tree.root(), &runner, &["--invalid"]).is_err());
}
