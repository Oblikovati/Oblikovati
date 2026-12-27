// SPDX-License-Identifier: GPL-2.0-only
//! Tier-aware hardware-GPU / Lavapipe Vulkan and managed Xvfb+Openbox display broker.

use crate::{
    doctor::{collect_icd_paths, default_icd_dirs, is_lavapipe},
    env::find_on_path,
    process::{BuildResult, Runner},
};
use std::path::{Path, PathBuf};

const MAX_LOCAL_SLOTS: usize = 8;
const CI_MAX_SLOTS: usize = 2;

/// Observed host capabilities used to compute a deterministic display/GPU execution plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct HostCapabilities {
    pub(crate) is_linux: bool,
    pub(crate) is_ci: bool,
    pub(crate) cpu_cores: usize,
    pub(crate) total_ram_mb: Option<u64>,
    pub(crate) has_display: bool,
    pub(crate) active_xvfb_slots: Option<usize>,
    pub(crate) has_xvfb_stack: bool,
    pub(crate) has_hardware_gpu: bool,
    pub(crate) lavapipe_icds: Vec<PathBuf>,
    pub(crate) explicit_vk_icd: Option<String>,
}

/// Deterministic display/Vulkan plan executed for Stage 2 display crates and Stage 3 BDD.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct BrokerPlan {
    pub(crate) renderer_mode: String,
    pub(crate) display_mode: String,
    pub(crate) slots: usize,
    pub(crate) use_xvfb_wrapper: bool,
    pub(crate) nextest_profile: Option<String>,
    pub(crate) env: Vec<(String, String)>,
}

/// Detect the current host and return a managed display/GPU execution plan.
pub(crate) fn plan(root: &Path, software_vulkan: bool) -> BuildResult<BrokerPlan> {
    let caps = detect_host(root);
    plan_for_host(&caps, software_vulkan)
}

/// Detect the current host and return a single-display plan (foreground desktop unless forced headless).
pub(crate) fn plan_single_display(
    root: &Path,
    force_headless: bool,
    software_vulkan: bool,
) -> BuildResult<BrokerPlan> {
    let caps = detect_host(root);
    plan_single_for_host(&caps, force_headless, software_vulkan)
}

/// Compute a pure single-display plan (for `cargo xtask app` or serial `cargo xtask bdd`).
pub(crate) fn plan_single_for_host(
    caps: &HostCapabilities,
    force_headless: bool,
    software_vulkan: bool,
) -> BuildResult<BrokerPlan> {
    let (display_mode, use_xvfb_wrapper) = resolve_single_display(caps, force_headless)?;
    // Xvfb has no DRI3, and a hardware driver cannot show its pictures without it (#4406).
    let private = display_mode == "managed-xvfb" && caps.explicit_vk_icd.is_none();
    let software = software_vulkan || (private && !caps.lavapipe_icds.is_empty());
    let (renderer_mode, vk_icd_override) = resolve_renderer(caps, software)?;
    let env = build_broker_env(vk_icd_override, None);
    Ok(BrokerPlan {
        renderer_mode: renderer_mode.to_owned(),
        display_mode: display_mode.to_owned(),
        slots: 1,
        use_xvfb_wrapper,
        nextest_profile: None,
        env,
    })
}

fn resolve_single_display(
    caps: &HostCapabilities,
    force_headless: bool,
) -> BuildResult<(&'static str, bool)> {
    if !caps.is_linux {
        return Ok(("native-desktop", false));
    }
    if caps.active_xvfb_slots.is_some() {
        return Ok(("managed-xvfb", false));
    }
    if !force_headless && caps.has_display {
        return Ok(("native-desktop", false));
    }
    if caps.has_xvfb_stack {
        return Ok(("managed-xvfb", true));
    }
    Err(
        "managed Xvfb display requires Xvfb, openbox, and xprop; `--desktop` gives your own \
         desktop to the tests"
            .into(),
    )
}

/// Compute a pure display/GPU plan from explicit host capabilities.
pub(crate) fn plan_for_host(
    caps: &HostCapabilities,
    software_vulkan: bool,
) -> BuildResult<BrokerPlan> {
    let (renderer_mode, vk_icd_override) = resolve_renderer(caps, software_vulkan)?;
    let (display_mode, slots, use_xvfb_wrapper) = resolve_display(caps)?;
    let nextest_profile = select_nextest_profile(caps.is_linux, display_mode, slots);
    let env = build_broker_env(vk_icd_override, nextest_profile.as_deref());
    Ok(BrokerPlan {
        renderer_mode: renderer_mode.to_owned(),
        display_mode: display_mode.to_owned(),
        slots,
        use_xvfb_wrapper,
        nextest_profile,
        env,
    })
}

/// Scale display-parallel Xvfb slots dynamically from CPU cores and RAM (capped at 2 in CI).
pub(crate) fn compute_display_slots(
    cpu_cores: usize,
    total_ram_mb: Option<u64>,
    is_ci: bool,
) -> usize {
    if is_ci {
        return CI_MAX_SLOTS;
    }
    let cpu_slots = (cpu_cores / 4).max(1);
    let ram_slots = total_ram_mb.map_or(2, |mb| ((mb / 1024) / 4).max(1) as usize);
    cpu_slots.min(ram_slots).clamp(1, MAX_LOCAL_SLOTS)
}

/// Command invocation parameters passed to [`stream_with_display`].
pub(crate) struct DisplayCommand<'a> {
    pub(crate) root: &'a Path,
    pub(crate) workspace: &'a Path,
    pub(crate) program: &'a str,
    pub(crate) args: &'a [String],
    pub(crate) extra_env: &'a [(&'a str, &'a str)],
}

/// Stream a command under the broker's managed display and Vulkan environment.
pub(crate) fn stream_with_display(
    runner: &dyn Runner,
    broker: &BrokerPlan,
    cmd: &DisplayCommand<'_>,
) -> BuildResult<()> {
    let mut env_owned = merge_env(&broker.env, cmd.extra_env);
    append_macos_vulkan_env(&mut env_owned);
    let env_refs: Vec<(&str, &str)> = env_owned
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    if broker.use_xvfb_wrapper {
        return stream_wrapped_xvfb(runner, broker.slots, cmd, &env_refs);
    }
    let args: Vec<&str> = cmd.args.iter().map(String::as_str).collect();
    println!("+ {} {}", cmd.program, args.join(" "));
    runner.stream_env(cmd.workspace, cmd.program, &args, &env_refs)
}

fn stream_wrapped_xvfb(
    runner: &dyn Runner,
    slots: usize,
    cmd: &DisplayCommand<'_>,
    env_refs: &[(&str, &str)],
) -> BuildResult<()> {
    let wrapper = cmd.root.join("tools/with-xvfb.sh");
    let wrapper_str = wrapper.to_string_lossy().into_owned();
    let slots_str = slots.to_string();
    let mut args = vec!["--window-manager", "--slots", &slots_str, cmd.program];
    args.extend(cmd.args.iter().map(String::as_str));
    println!("+ {wrapper_str} {}", args.join(" "));
    runner.stream_env(cmd.workspace, &wrapper_str, &args, env_refs)
}

pub(crate) fn detect_host(root: &Path) -> HostCapabilities {
    let explicit_vk =
        non_empty_env("VK_DRIVER_FILES").or_else(|| non_empty_env("VK_ICD_FILENAMES"));
    let (hardware_icds, lavapipe_icds) = split_icds(&default_icd_dirs(), explicit_vk.as_deref());
    let path_env = std::env::var("PATH").unwrap_or_default();
    let is_linux = cfg!(target_os = "linux");
    HostCapabilities {
        is_linux,
        is_ci: is_ci_env(),
        cpu_cores: available_cores(),
        total_ram_mb: read_linux_ram_mb(),
        has_display: has_desktop_display(),
        active_xvfb_slots: parse_active_xvfb_slots(),
        has_xvfb_stack: has_managed_xvfb_stack(root, &path_env),
        has_hardware_gpu: detect_hardware_gpu(is_linux, &hardware_icds),
        lavapipe_icds,
        explicit_vk_icd: explicit_vk,
    }
}

fn available_cores() -> usize {
    std::thread::available_parallelism()
        .map(usize::from)
        .unwrap_or(1)
}

fn has_desktop_display() -> bool {
    non_empty_env("DISPLAY").is_some() || non_empty_env("WAYLAND_DISPLAY").is_some()
}

fn split_icds(icd_dirs: &[PathBuf], vk_env: Option<&str>) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let mut hardware = Vec::new();
    let mut lavapipe = Vec::new();
    for path in collect_icd_paths(icd_dirs, vk_env) {
        if is_lavapipe(&path.to_string_lossy()) {
            lavapipe.push(path);
        } else {
            hardware.push(path);
        }
    }
    (hardware, lavapipe)
}

fn detect_hardware_gpu(is_linux: bool, hardware_icds: &[PathBuf]) -> bool {
    if !is_linux {
        return true;
    }
    !hardware_icds.is_empty() && has_dri_render_node(Path::new("/dev/dri"))
}

pub(crate) fn has_dri_render_node(dri_dir: &Path) -> bool {
    let Ok(entries) = std::fs::read_dir(dri_dir) else {
        return false;
    };
    entries.flatten().any(|entry| {
        entry
            .file_name()
            .to_str()
            .is_some_and(|name| name.starts_with("renderD"))
    })
}

fn resolve_renderer(
    caps: &HostCapabilities,
    software_vulkan: bool,
) -> BuildResult<(&'static str, Option<String>)> {
    if software_vulkan && caps.lavapipe_icds.is_empty() {
        return Err("--software-vulkan requested, but no Lavapipe Vulkan ICD was found".into());
    }
    if wants_software_vulkan(caps, software_vulkan) && !caps.lavapipe_icds.is_empty() {
        let icd = (software_vulkan || caps.explicit_vk_icd.is_none())
            .then(|| join_icd_paths(&caps.lavapipe_icds));
        return Ok(("lavapipe", icd));
    }
    let mode = if caps.has_hardware_gpu {
        "hardware"
    } else {
        "default"
    };
    Ok((mode, None))
}

fn wants_software_vulkan(caps: &HostCapabilities, software_vulkan: bool) -> bool {
    software_vulkan || (caps.is_ci && caps.explicit_vk_icd.is_none()) || !caps.has_hardware_gpu
}

fn resolve_display(caps: &HostCapabilities) -> BuildResult<(&'static str, usize, bool)> {
    if !caps.is_linux {
        return Ok(("native-desktop", 1, false));
    }
    if let Some(active) = caps.active_xvfb_slots {
        return Ok(("managed-xvfb", active.clamp(1, MAX_LOCAL_SLOTS), false));
    }
    if caps.has_xvfb_stack {
        let slots = compute_display_slots(caps.cpu_cores, caps.total_ram_mb, caps.is_ci);
        return Ok(("managed-xvfb", slots, true));
    }
    if caps.has_display {
        return Ok(("native-desktop", 1, false));
    }
    Err(
        "required DISPLAY or WAYLAND_DISPLAY is missing and Xvfb/openbox/xprop are unavailable"
            .into(),
    )
}

fn select_nextest_profile(is_linux: bool, display_mode: &str, slots: usize) -> Option<String> {
    if !is_linux || display_mode != "managed-xvfb" || slots <= 1 {
        return None;
    }
    if slots > CI_MAX_SLOTS {
        return Some("parallel-display-local".into());
    }
    Some("parallel-display".into())
}

fn build_broker_env(
    vk_icd_override: Option<String>,
    nextest_profile: Option<&str>,
) -> Vec<(String, String)> {
    let mut env = vec![("XMODIFIERS".into(), "@im=none".into())];
    if let Some(icd) = vk_icd_override {
        env.push(("VK_DRIVER_FILES".into(), icd.clone()));
        env.push(("VK_ICD_FILENAMES".into(), icd));
    }
    if let Some(profile) = nextest_profile {
        env.push(("NEXTEST_PROFILE".into(), profile.to_owned()));
    }
    env
}

fn merge_env(base: &[(String, String)], extra: &[(&str, &str)]) -> Vec<(String, String)> {
    let mut merged = base.to_vec();
    for &(key, value) in extra {
        if let Some((_, slot)) = merged.iter_mut().find(|(k, _)| k == key) {
            *slot = value.to_owned();
        } else {
            merged.push((key.to_owned(), value.to_owned()));
        }
    }
    merged
}

fn append_macos_vulkan_env(env: &mut Vec<(String, String)>) {
    if !cfg!(target_os = "macos") {
        return;
    }
    let brew_lib = Path::new("/opt/homebrew/lib/libvulkan.1.dylib");
    if brew_lib.is_file() && !env.iter().any(|(k, _)| k == "DYLD_FALLBACK_LIBRARY_PATH") {
        let base = std::env::var("DYLD_FALLBACK_LIBRARY_PATH")
            .unwrap_or_else(|_| "/usr/local/lib:/usr/lib".into());
        if !base.split(':').any(|p| p == "/opt/homebrew/lib") {
            env.push((
                "DYLD_FALLBACK_LIBRARY_PATH".into(),
                format!("/opt/homebrew/lib:{base}"),
            ));
        }
    }
}

fn has_managed_xvfb_stack(root: &Path, path_env: &str) -> bool {
    root.join("tools/with-xvfb.sh").is_file()
        && find_on_path("Xvfb", path_env).is_some()
        && find_on_path("openbox", path_env).is_some()
        && find_on_path("xprop", path_env).is_some()
}

fn join_icd_paths(paths: &[PathBuf]) -> String {
    std::env::join_paths(paths)
        .map(|joined| joined.to_string_lossy().into_owned())
        .unwrap_or_else(|_| {
            paths
                .first()
                .map_or_else(String::new, |p| p.to_string_lossy().into_owned())
        })
}

fn read_linux_ram_mb() -> Option<u64> {
    let text = std::fs::read_to_string("/proc/meminfo").ok()?;
    parse_meminfo_total_mb(&text)
}

pub(crate) fn parse_meminfo_total_mb(text: &str) -> Option<u64> {
    let line = text.lines().find(|l| l.starts_with("MemTotal:"))?;
    let kib: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kib / 1024)
}

fn parse_active_xvfb_slots() -> Option<usize> {
    non_empty_env("OBK_XVFB_SLOTS")?
        .parse::<usize>()
        .ok()
        .filter(|&n| n > 0)
}

fn is_ci_env() -> bool {
    non_empty_env("CI").is_some_and(|v| v.eq_ignore_ascii_case("true") || v == "1")
        || non_empty_env("GITHUB_ACTIONS").is_some()
}

fn non_empty_env(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.is_empty())
}

#[cfg(test)]
mod tests;
#[cfg(all(test, target_os = "linux"))]
mod wrapper_tests;
