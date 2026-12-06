// SPDX-License-Identifier: GPL-2.0-only
//! Foreground and headless-display desktop application launcher (`cargo xtask app`).

use crate::{
    display_broker::{self, BrokerPlan, DisplayCommand},
    env::{git_common_dir, resolve_env},
    process::{BuildResult, Runner},
    quality,
};
use std::{
    net::TcpListener,
    path::{Path, PathBuf},
};

/// Parsed options for `cargo xtask app`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct AppOptions {
    pub(crate) headless_display: bool,
    pub(crate) software_vulkan: bool,
    pub(crate) mcp_bridge: bool,
    pub(crate) mcp_addr: Option<String>,
    pub(crate) addins_dir: Option<String>,
    pub(crate) open_paths: Vec<String>,
    pub(crate) extra_args: Vec<String>,
}

/// Dispatch `cargo xtask app [--headless-display] [--software-vulkan] [--mcp-bridge] [--open <path>] [-- args...]`.
pub(crate) fn run(root: &Path, runner: &dyn Runner, args: &[&str]) -> BuildResult<()> {
    let opts = parse_args(args)?;
    let broker =
        display_broker::plan_single_display(root, opts.headless_display, opts.software_vulkan)?;
    launch_with_plan(root, runner, &opts, &broker)
}

/// Build `oblikovati` and launch it under the resolved display/Vulkan and optional MCPBridge environment.
pub(crate) fn launch_with_plan(
    root: &Path,
    runner: &dyn Runner,
    opts: &AppOptions,
    broker: &BrokerPlan,
) -> BuildResult<()> {
    quality::gui(root, runner)?;
    let binary = resolve_desktop_binary(root)?;
    let app_args = build_binary_args(opts);
    let extra_owned = build_mcp_env(opts)?;
    print_launch_banner(&binary, broker, &extra_owned);
    stream_binary(root, runner, broker, &binary, &app_args, &extra_owned)
}

fn stream_binary(
    root: &Path,
    runner: &dyn Runner,
    broker: &BrokerPlan,
    binary: &Path,
    app_args: &[String],
    extra_owned: &[(String, String)],
) -> BuildResult<()> {
    let refs = env_ref_pairs(extra_owned);
    let program = binary.to_string_lossy().into_owned();
    let cmd = DisplayCommand {
        root,
        workspace: root,
        program: &program,
        args: app_args,
        extra_env: &refs,
    };
    display_broker::stream_with_display(runner, broker, &cmd)
}

fn env_ref_pairs(owned: &[(String, String)]) -> Vec<(&str, &str)> {
    owned
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect()
}

pub(crate) fn parse_args(args: &[&str]) -> BuildResult<AppOptions> {
    let mut opts = AppOptions::default();
    let mut idx = 0;
    while idx < args.len() {
        if args[idx] == "--" {
            opts.extra_args
                .extend(args[idx + 1..].iter().map(|s| (*s).to_owned()));
            break;
        }
        idx = consume_arg(args, idx, &mut opts)?;
    }
    Ok(opts)
}

fn consume_arg(args: &[&str], idx: usize, opts: &mut AppOptions) -> BuildResult<usize> {
    if consume_bool_flag(args[idx], opts) {
        return Ok(idx + 1);
    }
    match args[idx] {
        "--mcp-addr" => consume_mcp_addr(args, idx, opts),
        "--addins-dir" => consume_value(args, idx, "--addins-dir", |v| opts.addins_dir = Some(v)),
        "--open" => consume_value(args, idx, "--open", |v| opts.open_paths.push(v)),
        other => Err(format!(
            "app {other:?}: expected [--headless-display] [--software-vulkan] [--mcp-bridge] [--mcp-addr <addr>] [--addins-dir <dir>] [--open <path>] [-- args...]"
        )),
    }
}

fn consume_bool_flag(flag: &str, opts: &mut AppOptions) -> bool {
    match flag {
        "--headless-display" => opts.headless_display = true,
        "--software-vulkan" => opts.software_vulkan = true,
        "--mcp-bridge" => opts.mcp_bridge = true,
        _ => return false,
    }
    true
}

fn consume_mcp_addr(args: &[&str], idx: usize, opts: &mut AppOptions) -> BuildResult<usize> {
    opts.mcp_bridge = true;
    consume_value(args, idx, "--mcp-addr", |v| opts.mcp_addr = Some(v))
}

fn consume_value(
    args: &[&str],
    idx: usize,
    flag: &str,
    assign: impl FnOnce(String),
) -> BuildResult<usize> {
    let value = args
        .get(idx + 1)
        .filter(|v| !v.is_empty() && !v.starts_with('-'))
        .ok_or_else(|| format!("app {flag}: expected a value"))?;
    assign((*value).to_owned());
    Ok(idx + 2)
}

pub(crate) fn build_binary_args(opts: &AppOptions) -> Vec<String> {
    let mut args = opts.extra_args.clone();
    if !opts.open_paths.is_empty() {
        args.push("--".into());
        args.extend(opts.open_paths.iter().cloned());
    }
    args
}

fn build_mcp_env(opts: &AppOptions) -> BuildResult<Vec<(String, String)>> {
    let mut env = Vec::new();
    if opts.mcp_bridge {
        let addr = resolve_mcp_addr(opts.mcp_addr.as_deref())?;
        env.push(("OBK_MCP_ADDR".into(), addr));
    }
    if let Some(dir) = &opts.addins_dir {
        env.push(("OBK_ADDINS_DIR".into(), dir.clone()));
    }
    Ok(env)
}

fn resolve_mcp_addr(explicit: Option<&str>) -> BuildResult<String> {
    if let Some(addr) = explicit {
        return Ok(addr.to_owned());
    }
    if let Ok(existing) = std::env::var("OBK_MCP_ADDR")
        && !existing.is_empty()
    {
        return Ok(existing);
    }
    let listener = TcpListener::bind("127.0.0.1:0")
        .map_err(|err| format!("allocate MCPBridge loopback port: {err}"))?;
    let port = listener
        .local_addr()
        .map_err(|err| format!("read MCPBridge loopback address: {err}"))?
        .port();
    Ok(format!("127.0.0.1:{port}"))
}

pub(crate) fn resolve_desktop_binary(root: &Path) -> BuildResult<PathBuf> {
    let common = git_common_dir(root);
    let resolved = resolve_env(root, common.as_deref(), &|k| std::env::var(k).ok(), &[])?;
    let target_dir = resolved
        .into_iter()
        .find(|(k, _)| k == "CARGO_TARGET_DIR")
        .map(|(_, v)| PathBuf::from(v))
        .or_else(|| std::env::var_os("CARGO_TARGET_DIR").map(PathBuf::from))
        .unwrap_or_else(|| root.join("target"));
    let name = if cfg!(windows) {
        "oblikovati.exe"
    } else {
        "oblikovati"
    };
    Ok(target_dir.join("debug").join(name))
}

fn print_launch_banner(binary: &Path, broker: &BrokerPlan, extra_env: &[(String, String)]) {
    println!(
        "Launching {} (display={}, renderer={})",
        binary.display(),
        broker.display_mode,
        broker.renderer_mode
    );
    if let Some((_, addr)) = extra_env.iter().find(|(k, _)| k == "OBK_MCP_ADDR") {
        println!("MCPBridge endpoint: OBK_MCP_ADDR={addr}");
    }
}

#[cfg(test)]
mod tests;
