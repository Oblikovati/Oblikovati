// SPDX-License-Identifier: GPL-2.0-only
//! The application window inside the private Weston session of `xtask bdd run` (#4406).
//!
//! Weston runs in a window of the private X11 display, thus XTest input goes through it to the
//! application. A Wayland client does not know its position: the scene graph of Weston has it.

use crate::{a11y::A11yNode, input::OsWindowInfo};

/// The `weston-debug` program, when the test runs inside the private Weston session.
fn debug_program() -> Option<String> {
    std::env::var("OBK_BDD_WESTON_NESTED_X11")
        .is_ok_and(|value| value == "1")
        .then(|| std::env::var("OBK_BDD_WESTON_DEBUG").unwrap_or_else(|_| "weston-debug".into()))
}

pub(crate) fn is_active() -> bool {
    debug_program().is_some()
}

/// Find the top-level window of process `pid`; `None` before Weston shows it.
pub(crate) fn find_window(pid: u32) -> Result<Option<OsWindowInfo>, String> {
    let program = debug_program().ok_or("expected a private Weston session, got none")?;
    let output = std::process::Command::new(&program)
        .arg("scene-graph")
        .output()
        .map_err(|cause| format!("run {program:?} scene-graph: {cause}"))?;
    let graph = String::from_utf8_lossy(&output.stdout);
    if !output.status.success() || !graph.contains("scene graph") {
        return Err(format!(
            "{program:?} scene-graph: expected the scene graph, got {} {graph:?}",
            output.status
        ));
    }
    parse_window(&graph, pid)
}

/// Read the title and the position of the top-level window from a scene graph.
pub(crate) fn parse_window(graph: &str, pid: u32) -> Result<Option<OsWindowInfo>, String> {
    let owner = format!("role xdg_toplevel, PID {pid},");
    let mut lines = graph.lines().skip_while(|line| !line.contains(&owner));
    let Some(view) = lines.next() else {
        return Ok(None);
    };
    let title = view.split('\'').nth(1).unwrap_or_default().to_owned();
    let position = lines.next().unwrap_or_default();
    let numbers = position
        .split(|c: char| !c.is_ascii_digit() && c != '-')
        .filter_map(|text| text.parse::<i16>().ok())
        .collect::<Vec<_>>();
    let [left, top, right, bottom] = numbers[..] else {
        return Err(format!(
            "scene graph of Weston: expected \"position: (x, y) -> (x, y)\", got {position:?}"
        ));
    };
    Ok(Some(OsWindowInfo {
        window_id: 0,
        title,
        bounds: [left, top, right - left, bottom - top],
    }))
}

/// AT-SPI gives the bounds in the window; the input needs them on the display.
pub(crate) fn move_to_display(nodes: &mut [A11yNode], window: &OsWindowInfo) {
    for bounds in nodes.iter_mut().filter_map(|node| node.bounds.as_mut()) {
        bounds[0] = bounds[0].saturating_add(window.bounds[0]);
        bounds[1] = bounds[1].saturating_add(window.bounds[1]);
    }
}
