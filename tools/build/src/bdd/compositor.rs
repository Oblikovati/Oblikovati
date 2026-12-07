// SPDX-License-Identifier: GPL-2.0-only
//! Compositor harness orchestration (X11/Xvfb, nested Weston, Labwc+Waybar, AT-SPI) with cleanup.

use super::args::Compositor;
use crate::{
    display_broker::{self, BrokerPlan, DisplayCommand},
    process::{BuildResult, Runner},
};
use std::path::Path;

const WESTON_SCRIPT: &str = r#"set -eu
for bin in weston weston-debug; do
  command -v "$bin" >/dev/null 2>&1 || { printf 'bdd wayland-weston: %s is missing\n' "$bin" >&2; exit 1; }
done
session=$(mktemp -d)
export XDG_RUNTIME_DIR="$session/runtime"
mkdir -m 700 "$XDG_RUNTIME_DIR"
weston_cfg="$session/weston.ini"
printf '[core]\nidle-time=0\n[shell]\nbinding-modifier=super\n' > "$weston_cfg"
weston --backend=x11-backend.so --debug --fullscreen --width=1440 --height=900 --config="$weston_cfg" --socket=wayland-0 >/dev/null 2>&1 &
wm_pid=$!
cleanup() { kill "$wm_pid" 2>/dev/null || :; wait "$wm_pid" 2>/dev/null || :; rm -rf -- "$session"; }
trap cleanup EXIT INT TERM
attempts=0
until [ -S "$XDG_RUNTIME_DIR/wayland-0" ]; do
  attempts=$((attempts + 1))
  if ! kill -0 "$wm_pid" 2>/dev/null || [ "$attempts" -ge 80 ]; then
    printf 'bdd wayland-weston: weston did not become ready\n' >&2; exit 1
  fi
  sleep 0.1
done
export WAYLAND_DISPLAY=wayland-0
export OBK_BDD_WESTON_DEBUG="$(command -v weston-debug)"
export OBK_BDD_WESTON_NESTED_X11=1
"$@"
"#;

const LABWC_SCRIPTS: &[&str] = &[
    "crates/bdd-legacy/tests/application/main-window-frame/labwc_run.sh",
    "crates/head/tests/application/main-window-frame/labwc_run.sh",
];
const ATSPI_SCRIPTS: &[&str] = &[
    "crates/bdd-legacy/tests/accessibility_atspi/frame_run.sh",
    "crates/head/tests/accessibility_atspi/frame_run.sh",
];

/// Context passed to compositor execution helpers.
pub(crate) struct CompositorRun<'a> {
    pub(crate) root: &'a Path,
    pub(crate) broker: &'a BrokerPlan,
    pub(crate) cargo_args: &'a [String],
    pub(crate) env_pairs: &'a [(String, String)],
}

/// Execute a native BDD command under the selected compositor harness with guaranteed teardown.
pub(crate) fn run_under_compositor(
    runner: &dyn Runner,
    compositor: Compositor,
    ctx: &CompositorRun<'_>,
) -> BuildResult<()> {
    let env_refs: Vec<(&str, &str)> = ctx
        .env_pairs
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    match compositor {
        Compositor::X11 => stream_x11(runner, ctx, &env_refs),
        Compositor::WaylandWeston => stream_weston(runner, ctx, &env_refs),
        Compositor::WaylandLabwc => stream_script(runner, ctx, LABWC_SCRIPTS, &env_refs),
        Compositor::AtSpi => stream_script(runner, ctx, ATSPI_SCRIPTS, &env_refs),
    }
}

fn stream_x11(
    runner: &dyn Runner,
    ctx: &CompositorRun<'_>,
    extra_env: &[(&str, &str)],
) -> BuildResult<()> {
    let cmd = DisplayCommand {
        root: ctx.root,
        workspace: ctx.root,
        program: "cargo",
        args: ctx.cargo_args,
        extra_env,
    };
    display_broker::stream_with_display(runner, ctx.broker, &cmd)
}

fn stream_weston(
    runner: &dyn Runner,
    ctx: &CompositorRun<'_>,
    extra_env: &[(&str, &str)],
) -> BuildResult<()> {
    let args = weston_args(ctx.cargo_args);
    let cmd = DisplayCommand {
        root: ctx.root,
        workspace: ctx.root,
        program: "sh",
        args: &args,
        extra_env,
    };
    display_broker::stream_with_display(runner, ctx.broker, &cmd)
}

fn weston_args(cargo_args: &[String]) -> Vec<String> {
    let mut args = vec![
        "-c".into(),
        WESTON_SCRIPT.into(),
        "weston".into(),
        "cargo".into(),
    ];
    args.extend(cargo_args.iter().cloned());
    args
}

fn stream_script(
    runner: &dyn Runner,
    ctx: &CompositorRun<'_>,
    candidates: &[&str],
    extra_env: &[(&str, &str)],
) -> BuildResult<()> {
    let script = require_script(ctx.root, candidates)?;
    let merged = merge_broker_and_extra(&ctx.broker.env, extra_env);
    let refs = as_env_refs(&merged);
    let args = script_args(&script, ctx.cargo_args);
    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
    println!("+ bash {}", arg_refs.join(" "));
    runner.stream_env(ctx.root, "bash", &arg_refs, &refs)
}

fn require_script(root: &Path, candidates: &[&str]) -> BuildResult<std::path::PathBuf> {
    for rel in candidates {
        let script = root.join(rel);
        if script.is_file() {
            return Ok(script);
        }
    }
    let first = root.join(candidates.first().copied().unwrap_or_default());
    Err(format!(
        "compositor harness {}: script is missing",
        first.display()
    ))
}

fn script_args(script: &Path, cargo_args: &[String]) -> Vec<String> {
    let mut args = vec![
        script.to_string_lossy().into_owned(),
        "--".into(),
        "cargo".into(),
    ];
    args.extend(cargo_args.iter().cloned());
    args
}

fn as_env_refs(pairs: &[(String, String)]) -> Vec<(&str, &str)> {
    pairs
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect()
}

fn merge_broker_and_extra(
    broker_env: &[(String, String)],
    extra: &[(&str, &str)],
) -> Vec<(String, String)> {
    let mut out = broker_env.to_vec();
    for &(k, v) in extra {
        if let Some((_, slot)) = out.iter_mut().find(|(ek, _)| ek == k) {
            *slot = v.to_owned();
        } else {
            out.push((k.to_owned(), v.to_owned()));
        }
    }
    out
}
