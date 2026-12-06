// SPDX-License-Identifier: GPL-2.0-only
//! Developer environment diagnostics (`cargo xtask doctor [--json]`).

use crate::{
    bootstrap::{ACTIONLINT_VERSION, LLVM_COV_VERSION},
    env::{find_on_path, git_common_dir, shared_kache_dir},
    process::{BuildResult, Runner},
};
use serde::Serialize;
use std::path::{Path, PathBuf};

const MIN_DISK_MB: u64 = 2048;

#[derive(Debug, Serialize, PartialEq, Eq)]
pub(crate) struct DoctorReport {
    pub(crate) cpu_cores: usize,
    pub(crate) vulkan: VulkanStatus,
    pub(crate) display: DisplayStatus,
    pub(crate) kache: KacheStatus,
    pub(crate) disk: DiskStatus,
    pub(crate) hooks_path: Option<String>,
    pub(crate) tools: Vec<ToolStatus>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub(crate) struct VulkanStatus {
    pub(crate) mode: String,
    pub(crate) hardware_icds: Vec<String>,
    pub(crate) lavapipe_icds: Vec<String>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub(crate) struct DisplayStatus {
    pub(crate) display: Option<String>,
    pub(crate) wayland_display: Option<String>,
    pub(crate) xvfb: bool,
    pub(crate) openbox: bool,
    pub(crate) weston: bool,
    pub(crate) labwc: bool,
    pub(crate) at_spi: bool,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub(crate) struct KacheStatus {
    pub(crate) version: Option<String>,
    pub(crate) healthy: bool,
    pub(crate) cache_dir: String,
    pub(crate) stats: Option<String>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub(crate) struct DiskStatus {
    pub(crate) available_mb: Option<u64>,
    pub(crate) sufficient: bool,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub(crate) struct ToolStatus {
    pub(crate) name: String,
    pub(crate) expected: String,
    pub(crate) actual: Option<String>,
    pub(crate) ok: bool,
}

/// Run `cargo xtask doctor [--json]` and render the environment health report.
pub(crate) fn run(root: &Path, runner: &dyn Runner, args: &[&str]) -> BuildResult<()> {
    let json = match args {
        [] => false,
        ["--json"] => true,
        _ => return Err(format!("doctor {args:?}: expected optional --json")),
    };
    let icd_dirs = default_icd_dirs();
    let path_env = std::env::var("PATH").unwrap_or_default();
    let report = collect(root, runner, &icd_dirs, &path_env);
    if json {
        let text = serde_json::to_string_pretty(&report).map_err(|err| err.to_string())?;
        println!("{text}");
    } else {
        print!("{}", format_report(&report));
    }
    Ok(())
}

pub(crate) fn collect(
    root: &Path,
    runner: &dyn Runner,
    icd_dirs: &[PathBuf],
    path_env: &str,
) -> DoctorReport {
    let cpu_cores = std::thread::available_parallelism()
        .map(usize::from)
        .unwrap_or(1);
    DoctorReport {
        cpu_cores,
        vulkan: inspect_vulkan(icd_dirs, std::env::var("VK_ICD_FILENAMES").ok().as_deref()),
        display: inspect_display(path_env),
        kache: inspect_kache(root, runner),
        disk: inspect_disk(root, runner),
        hooks_path: probe_hooks_path(root, runner),
        tools: inspect_tools(root, runner),
    }
}

fn default_icd_dirs() -> Vec<PathBuf> {
    vec![
        PathBuf::from("/usr/share/vulkan/icd.d"),
        PathBuf::from("/etc/vulkan/icd.d"),
    ]
}

fn inspect_vulkan(icd_dirs: &[PathBuf], vk_env: Option<&str>) -> VulkanStatus {
    let mut hardware_icds = Vec::new();
    let mut lavapipe_icds = Vec::new();
    for path in collect_icd_paths(icd_dirs, vk_env) {
        let label = path.to_string_lossy().into_owned();
        if is_lavapipe(&label) {
            lavapipe_icds.push(label);
        } else {
            hardware_icds.push(label);
        }
    }
    let mode = vulkan_mode(&hardware_icds, &lavapipe_icds).to_owned();
    VulkanStatus {
        mode,
        hardware_icds,
        lavapipe_icds,
    }
}

fn collect_icd_paths(icd_dirs: &[PathBuf], vk_env: Option<&str>) -> Vec<PathBuf> {
    let mut found = Vec::new();
    if let Some(raw) = vk_env.filter(|value| !value.is_empty()) {
        for entry in std::env::split_paths(raw) {
            if entry.is_file() {
                found.push(entry);
            }
        }
        return found;
    }
    for dir in icd_dirs {
        collect_json_files(dir, &mut found);
    }
    found.sort();
    found
}

fn collect_json_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().is_some_and(|ext| ext == "json") {
            out.push(path);
        }
    }
}

fn is_lavapipe(label: &str) -> bool {
    let lower = label.to_ascii_lowercase();
    lower.contains("lvp") || lower.contains("lavapipe")
}

fn vulkan_mode(hardware: &[String], lavapipe: &[String]) -> &'static str {
    if !hardware.is_empty() {
        "hardware"
    } else if !lavapipe.is_empty() {
        "lavapipe"
    } else {
        "none"
    }
}

fn inspect_display(path_env: &str) -> DisplayStatus {
    let display = std::env::var("DISPLAY").ok().filter(|v| !v.is_empty());
    let wayland_display = std::env::var("WAYLAND_DISPLAY")
        .ok()
        .filter(|v| !v.is_empty());
    DisplayStatus {
        display,
        wayland_display,
        xvfb: find_on_path("Xvfb", path_env).is_some()
            || find_on_path("xvfb-run", path_env).is_some(),
        openbox: find_on_path("openbox", path_env).is_some(),
        weston: find_on_path("weston", path_env).is_some(),
        labwc: find_on_path("labwc", path_env).is_some(),
        at_spi: detect_at_spi(path_env),
    }
}

fn detect_at_spi(path_env: &str) -> bool {
    let bus_present = std::env::var_os("DBUS_SESSION_BUS_ADDRESS").is_some();
    let launcher = find_on_path("at-spi-bus-launcher", path_env).is_some()
        || Path::new("/usr/libexec/at-spi-bus-launcher").is_file()
        || Path::new("/usr/lib/at-spi2-core/at-spi-bus-launcher").is_file();
    bus_present || launcher
}

fn inspect_kache(root: &Path, runner: &dyn Runner) -> KacheStatus {
    let cache_dir = shared_kache_dir(root, git_common_dir(root).as_deref())
        .to_string_lossy()
        .into_owned();
    let version = trimmed_output(runner, root, "kache", &["--version"]);
    let stats = trimmed_output(runner, root, "kache", &["stats", "--json"]);
    let healthy = version
        .as_deref()
        .is_some_and(|v| v.starts_with("kache 2.0.0"))
        && stats.is_some();
    KacheStatus {
        version,
        healthy,
        cache_dir,
        stats,
    }
}

fn trimmed_output(runner: &dyn Runner, root: &Path, bin: &str, args: &[&str]) -> Option<String> {
    runner
        .output(root, bin, args)
        .ok()
        .map(|out| out.trim().to_owned())
        .filter(|out| !out.is_empty())
}

fn inspect_disk(root: &Path, runner: &dyn Runner) -> DiskStatus {
    let path_str = root.to_string_lossy();
    let available_mb = runner
        .output(root, "df", &["-k", &path_str])
        .ok()
        .and_then(|out| parse_df_available_mb(&out));
    DiskStatus {
        available_mb,
        sufficient: available_mb.is_some_and(|mb| mb >= MIN_DISK_MB),
    }
}

fn parse_df_available_mb(output: &str) -> Option<u64> {
    let line = output.lines().rev().find(|l| !l.trim().is_empty())?;
    let cols: Vec<&str> = line.split_whitespace().collect();
    if cols.len() < 4 {
        return None;
    }
    let kib: u64 = cols[3].parse().ok()?;
    Some(kib / 1024)
}

fn probe_hooks_path(root: &Path, runner: &dyn Runner) -> Option<String> {
    runner
        .output(root, "git", &["config", "--get", "core.hooksPath"])
        .ok()
        .map(|out| out.trim().to_owned())
        .filter(|out| !out.is_empty())
}

const TOOL_SPECS: [(&str, &str, &[&str], &str); 5] = [
    ("rustc", "rustc", &["--version"], "rustc 1.99.0 "),
    (
        "cargo-nextest",
        "cargo",
        &["nextest", "--version"],
        "cargo-nextest ",
    ),
    ("kache", "kache", &["--version"], "kache 2.0.0"),
    (
        "actionlint",
        "actionlint",
        &["-version"],
        ACTIONLINT_VERSION,
    ),
    ("npm", "npm", &["--version"], ""),
];

fn inspect_tools(root: &Path, runner: &dyn Runner) -> Vec<ToolStatus> {
    let llvm = format!("cargo-llvm-cov {LLVM_COV_VERSION}");
    let mut tools: Vec<ToolStatus> = TOOL_SPECS
        .iter()
        .map(|&spec| probe_tool(root, runner, spec))
        .collect();
    tools.insert(
        2,
        probe_tool(
            root,
            runner,
            ("cargo-llvm-cov", "cargo", &["llvm-cov", "--version"], &llvm),
        ),
    );
    tools
}

fn probe_tool(root: &Path, runner: &dyn Runner, spec: (&str, &str, &[&str], &str)) -> ToolStatus {
    let (name, program, args, prefix) = spec;
    let actual = first_line_output(runner, root, program, args);
    let ok = actual
        .as_deref()
        .is_some_and(|line| line.starts_with(prefix));
    let expected = if prefix.is_empty() {
        "installed"
    } else {
        prefix.trim()
    };
    ToolStatus {
        name: name.to_owned(),
        expected: expected.to_owned(),
        actual,
        ok,
    }
}

fn first_line_output(
    runner: &dyn Runner,
    root: &Path,
    program: &str,
    args: &[&str],
) -> Option<String> {
    runner
        .output(root, program, args)
        .ok()
        .and_then(|out| out.lines().next().map(|l| l.trim().to_owned()))
        .filter(|out| !out.is_empty())
}

fn format_report(report: &DoctorReport) -> String {
    let mut out = format!(
        "CPU cores: {}\nVulkan: {} (hardware={}, lavapipe={})\n",
        report.cpu_cores,
        report.vulkan.mode,
        report.vulkan.hardware_icds.len(),
        report.vulkan.lavapipe_icds.len()
    );
    out.push_str(&format_display_and_cache(report));
    for tool in &report.tools {
        let status = if tool.ok { "ok" } else { "MISSING/MISMATCH" };
        let actual = tool.actual.as_deref().unwrap_or("<missing>");
        out.push_str(&format!("  tool {}: [{status}] {actual}\n", tool.name));
    }
    out
}

fn format_display_and_cache(report: &DoctorReport) -> String {
    let d = &report.display;
    let disk = report
        .disk
        .available_mb
        .map_or_else(|| "unknown".into(), |mb| format!("{mb} MiB"));
    let line1 = format!(
        "Display: DISPLAY={:?} WAYLAND_DISPLAY={:?} Xvfb={} Openbox={} Weston={} Labwc={} AT-SPI={}\n",
        d.display, d.wayland_display, d.xvfb, d.openbox, d.weston, d.labwc, d.at_spi
    );
    format!(
        "{line1}Kache: healthy={} dir={}\nDisk: {disk} (sufficient={})\nGit hooksPath: {:?}\n",
        report.kache.healthy, report.kache.cache_dir, report.disk.sufficient, report.hooks_path
    )
}

#[cfg(test)]
mod tests {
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
            Ok("rustc 1.99.0 (hash)\n".into()),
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
}
