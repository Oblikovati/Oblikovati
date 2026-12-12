// SPDX-License-Identifier: GPL-2.0-only
//! AccessKit / AT-SPI widget discovery, label lookup, and accessible text extraction
//! for black-box `crates/bdd` acceptance tests (#4301).

use serde::{Deserialize, Serialize};
use std::process::Command;

/// One accessible widget node observed on the live application via AT-SPI / AccessKit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct A11yNode {
    pub name: String,
    pub role: String,
    #[serde(default)]
    pub bounds: Option<[i16; 4]>,
}

impl A11yNode {
    /// Center screen coordinate `[x, y]` of this widget when non-empty bounds are exposed.
    ///
    /// # Example
    /// ```
    /// use oblikovati_bdd::A11yNode;
    /// let node = A11yNode { name: "OK".into(), role: "push button".into(), bounds: Some([10, 20, 40, 20]) };
    /// assert_eq!(node.center(), Some([30, 30]));
    /// ```
    pub fn center(&self) -> Option<[i16; 2]> {
        let [x, y, w, h] = self.bounds?;
        if w <= 0 || h <= 0 {
            return None;
        }
        Some([x.saturating_add(w / 2), y.saturating_add(h / 2)])
    }
}

/// Parse a JSON array of [`A11yNode`] entries emitted by an accessibility tree probe.
///
/// # Example
/// ```
/// use oblikovati_bdd::parse_a11y_tree_json;
/// assert!(parse_a11y_tree_json("[]").unwrap().is_empty());
/// ```
pub fn parse_a11y_tree_json(raw: &str) -> Result<Vec<A11yNode>, String> {
    serde_json::from_str::<Vec<A11yNode>>(raw)
        .map_err(|e| format!("a11y tree JSON: expected array of A11yNode: {e}"))
}

/// Find the first accessible widget whose name matches `query` (exact case-insensitive first,
/// then case-insensitive substring fallback).
///
/// # Example
/// ```
/// use oblikovati_bdd::{A11yNode, find_widget_by_name};
/// let nodes = [A11yNode { name: "Apply".into(), role: "push button".into(), bounds: None }];
/// assert_eq!(find_widget_by_name(&nodes, "apply").unwrap().name, "Apply");
/// ```
pub fn find_widget_by_name<'a>(nodes: &'a [A11yNode], query: &str) -> Option<&'a A11yNode> {
    let needle = query.trim().to_ascii_lowercase();
    if needle.is_empty() {
        return None;
    }
    nodes
        .iter()
        .find(|n| n.name.trim().to_ascii_lowercase() == needle)
        .or_else(|| {
            nodes
                .iter()
                .find(|n| n.name.to_ascii_lowercase().contains(&needle))
        })
}

/// Concatenate all non-empty accessible widget names in tree order for dialog/panel assertions.
///
/// # Example
/// ```
/// use oblikovati_bdd::{A11yNode, collect_accessible_text};
/// let nodes = [A11yNode { name: "Sheet:1".into(), role: "label".into(), bounds: None }];
/// assert_eq!(collect_accessible_text(&nodes), "Sheet:1");
/// ```
pub fn collect_accessible_text(nodes: &[A11yNode]) -> String {
    nodes
        .iter()
        .map(|n| n.name.trim())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

const ATSPI_PROBE_SCRIPT: &str = r#"
import json, sys, pyatspi
target_pid = int(sys.argv[1])
desktop = pyatspi.Registry.getDesktop(0)
out = []
def walk(node, depth):
    if node is None or depth > 12:
        return
    bounds = None
    try:
        comp = node.queryComponent()
        ext = comp.getExtents(pyatspi.DESKTOP_COORDS)
        if ext.width > 0 and ext.height > 0:
            bounds = [int(ext.x), int(ext.y), int(ext.width), int(ext.height)]
    except Exception:
        pass
    out.append({"name": node.name or "", "role": node.getRoleName() or "", "bounds": bounds})
    for i in range(node.childCount):
        walk(node[i], depth + 1)
for app in desktop:
    if app is not None and app.get_process_id() == target_pid:
        walk(app, 0)
print(json.dumps(out))
"#;

/// Query live AT-SPI accessible widgets for `pid` on Linux when `pyatspi` and `org.a11y.Bus`
/// are available. Fails closed with an explicit diagnostic when AT-SPI is absent.
///
/// # Example
/// ```no_run
/// use oblikovati_bdd::query_atspi_widgets;
/// let _nodes = query_atspi_widgets(std::process::id());
/// ```
pub fn query_atspi_widgets(pid: u32) -> Result<Vec<A11yNode>, String> {
    if cfg!(not(target_os = "linux")) {
        return Err("AT-SPI widget discovery is only available on Linux".into());
    }
    let output = Command::new("python3")
        .args(["-c", ATSPI_PROBE_SCRIPT, &pid.to_string()])
        .output()
        .map_err(|e| format!("spawn python3 AT-SPI probe: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "AT-SPI probe failed for pid {pid}: {}",
            stderr.trim()
        ));
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    parse_a11y_tree_json(stdout.trim())
}
