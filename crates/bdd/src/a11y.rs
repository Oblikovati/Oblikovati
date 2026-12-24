// SPDX-License-Identifier: GPL-2.0-only
//! Cross-platform AccessKit widget discovery (Linux AT-SPI, Windows UI Automation,
//! macOS Accessibility), label lookup, and accessible text extraction for `crates/bdd` (#4301).

use serde::{Deserialize, Serialize};
use std::process::Command;

fn default_enabled() -> bool {
    true
}

/// One accessible widget node observed on the live application via OS accessibility APIs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct A11yNode {
    pub name: String,
    pub role: String,
    #[serde(default)]
    pub bounds: Option<[i16; 4]>,
    #[serde(default = "default_enabled")]
    pub enabled: bool,
    #[serde(default)]
    pub checked: bool,
    /// The content of a field or the chosen row of a list, such as "8 mm".
    #[serde(default)]
    pub value: String,
}

impl A11yNode {
    /// Center screen coordinate `[x, y]` of this widget when non-empty bounds are exposed.
    ///
    /// # Example
    /// ```
    /// use oblikovati_bdd::A11yNode;
    /// let node = A11yNode { name: "OK".into(), role: "push button".into(), bounds: Some([10, 20, 40, 20]), enabled: true, checked: false, value: String::new() };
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

/// Canonical role followed by every platform spelling (AT-SPI, UI Automation, macOS AX) of it.
pub(crate) const ROLE_ALIASES: &[(&str, &[&str])] = &[
    (
        "button",
        &["push button", "button", "controltype.button", "axbutton"],
    ),
    (
        "tab",
        &[
            "page tab",
            "tab",
            "controltype.tabitem",
            "axradiobutton",
            "axtabbutton",
        ],
    ),
    (
        "check box",
        &[
            "check box",
            "checkbox",
            "controltype.checkbox",
            "axcheckbox",
        ],
    ),
    ("frame", &["frame", "controltype.window", "axwindow"]),
    ("dialog", &["dialog", "axdialog", "axsheet"]),
    (
        "status bar",
        &[
            "status bar",
            "statusbar",
            "controltype.statusbar",
            "axapplicationstatus",
        ],
    ),
    (
        "list item",
        &[
            "list item",
            "menu item",
            // A menu row with a check mark is still a menu row.
            "check menu item",
            "controltype.listitem",
            "controltype.menuitem",
            "axmenuitem",
        ],
    ),
    (
        "tree item",
        &["tree item", "controltype.treeitem", "axrow", "axoutlinerow"],
    ),
    (
        "tool bar",
        &["tool bar", "toolbar", "controltype.toolbar", "axtoolbar"],
    ),
    (
        "text",
        &[
            "text",
            "entry",
            "text input",
            "controltype.edit",
            "axtextfield",
        ],
    ),
    (
        "label",
        &["label", "static text", "controltype.text", "axstatictext"],
    ),
];

fn normalize_role(role: &str) -> String {
    let lowered = role.trim().to_ascii_lowercase();
    ROLE_ALIASES
        .iter()
        .find(|(_, spellings)| spellings.contains(&lowered.as_str()))
        .map_or(lowered.clone(), |(canonical, _)| (*canonical).to_owned())
}

/// Parse a JSON array of [`A11yNode`] entries emitted by an accessibility tree probe.
///
/// # Example
/// ```
/// use oblikovati_bdd::parse_a11y_tree_json;
/// assert!(parse_a11y_tree_json("[]").unwrap().is_empty());
/// ```
pub fn parse_a11y_tree_json(raw: &str) -> Result<Vec<A11yNode>, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "null" {
        return Ok(Vec::new());
    }
    let mut nodes = serde_json::from_str::<Vec<A11yNode>>(trimmed)
        .map_err(|e| format!("a11y tree JSON: expected array of A11yNode: {e}"))?;
    for node in &mut nodes {
        node.role = normalize_role(&node.role);
    }
    Ok(nodes)
}

/// Find the first accessible widget whose name matches `query` (exact case-insensitive first,
/// then case-insensitive substring fallback).
///
/// # Example
/// ```
/// use oblikovati_bdd::{A11yNode, find_widget_by_name};
/// let nodes = [A11yNode { name: "Apply".into(), role: "push button".into(), bounds: None, enabled: true, checked: false, value: String::new() }];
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
/// let nodes = [A11yNode { name: "Sheet:1".into(), role: "label".into(), bounds: None, enabled: true, checked: false, value: String::new() }];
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

#[cfg(any(target_os = "linux", test))]
const ATSPI_PROBE_SCRIPT: &str = r#"
import json, sys
import gi
gi.require_version('Atspi', '2.0')
from gi.repository import Atspi
target_pid = int(sys.argv[1])
desktop = Atspi.get_desktop(0)
out = []
def walk(node, depth):
    if node is None or depth > 12:
        return
    bounds = None
    try:
        comp = node.get_component_iface()
        if comp is not None:
            ext = comp.get_extents(Atspi.CoordType.SCREEN)
            if ext.width > 0 and ext.height > 0:
                bounds = [int(ext.x), int(ext.y), int(ext.width), int(ext.height)]
    except Exception:
        pass
    enabled = True
    checked = False
    try:
        st = node.get_state_set()
        enabled = bool(st.contains(Atspi.StateType.ENABLED))
        # A button that stays down, for example the header of an open section, is PRESSED.
        states = (Atspi.StateType.CHECKED, Atspi.StateType.SELECTED, Atspi.StateType.PRESSED)
        checked = any(st.contains(state) for state in states)
    except Exception:
        pass
    try:
        name = node.get_name() or ""
    except Exception:
        name = ""
    try:
        role = node.get_role_name() or ""
    except Exception:
        role = ""
    value = ""
    try:
        if role != "label" and node.get_text_iface() is not None:
            value = Atspi.Text.get_text(node, 0, Atspi.Text.get_character_count(node)) or ""
        else:
            value = node.get_description() or ""
    except Exception:
        pass
    out.append({"name": name, "role": role, "bounds": bounds, "enabled": enabled, "checked": checked, "value": value})
    try:
        count = node.get_child_count()
        for i in range(count):
            walk(node.get_child_at_index(i), depth + 1)
    except Exception:
        pass
try:
    n_apps = desktop.get_child_count()
    for i in range(n_apps):
        app = desktop.get_child_at_index(i)
        if app is not None and app.get_process_id() == target_pid:
            walk(app, 0)
except Exception:
    pass
print(json.dumps(out))
"#;

#[cfg(any(target_os = "windows", test))]
const WINDOWS_UIA_PROBE_SCRIPT: &str = r#"
param([int]$TargetPid)
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$root = [System.Windows.Automation.AutomationElement]::RootElement
$cond = New-Object System.Windows.Automation.PropertyCondition(
    [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $TargetPid)
$wins = $root.FindAll([System.Windows.Automation.TreeScope]::Children, $cond)
$out = New-Object System.Collections.ArrayList
$walker = [System.Windows.Automation.TreeWalker]::RawViewWalker
function Walk-Node($node, [int]$depth) {
    if ($null -eq $node -or $depth -gt 12) { return }
    $r = $node.Current.BoundingRectangle
    $b = $null
    if (-not $r.IsEmpty -and $r.Width -gt 0 -and $r.Height -gt 0) {
        $b = @([int]$r.X, [int]$r.Y, [int]$r.Width, [int]$r.Height)
    }
    $chk = $false
    $tp = $null
    if ($node.TryGetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern, [ref]$tp)) {
        $chk = ($tp.Current.ToggleState -eq [System.Windows.Automation.ToggleState]::On)
    }
    $sp = $null
    if (-not $chk -and $node.TryGetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern, [ref]$sp)) {
        $chk = [bool]$sp.Current.IsSelected
    }
    $val = ''
    $vp = $null
    if ($node.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$vp)) {
        $val = [string]$vp.Current.Value
    }
    [void]$out.Add([PSCustomObject]@{
        name = [string]$node.Current.Name
        role = if ($depth -gt 0 -and [string]$node.Current.ControlType.ProgrammaticName -eq 'ControlType.Window') { 'dialog' } else { [string]$node.Current.ControlType.ProgrammaticName }
        bounds = $b
        enabled = [bool]$node.Current.IsEnabled
        checked = $chk
        value = $val
    })
    $child = $walker.GetFirstChild($node)
    while ($null -ne $child) {
        Walk-Node $child ($depth + 1)
        $child = $walker.GetNextSibling($child)
    }
}
foreach ($w in $wins) { Walk-Node $w 0 }
ConvertTo-Json -InputObject @($out) -Compress -Depth 4
"#;

#[cfg(any(target_os = "macos", test))]
pub(crate) const MACOS_A11Y_PROBE_SCRIPT: &str = r#"
function run(argv) {
  var targetPid = parseInt(argv[0], 10);
  var se = Application('System Events');
  var procs = se.processes.whose({unixId: targetPid});
  var out = [];
  function readRole(el) {
    var role = '', subrole = '';
    try { role = String(el.role() || ''); } catch (e) {}
    try { subrole = String(el.subrole() || ''); } catch (e) {}
    if (subrole === 'AXDialog' || subrole === 'AXApplicationStatus' || subrole === 'AXOutlineRow' || subrole === 'AXTabButton') return subrole;
    return role;
  }
  function readName(el, role) {
    var name = '';
    try { name = String(el.name() || el.title() || ''); } catch (e) {}
    if (!name && (role === 'AXStaticText' || role === 'AXApplicationStatus')) {
      try { name = String(el.value() || ''); } catch (e) {}
    }
    return name;
  }
  function readBounds(el) {
    try {
      var p = el.position(), s = el.size();
      if (s && s[0] > 0 && s[1] > 0) return [Math.round(p[0]), Math.round(p[1]), Math.round(s[0]), Math.round(s[1])];
    } catch (e) {}
    return null;
  }
  function walk(el, depth) {
    if (!el || depth > 12) return;
    var role = readRole(el);
    var enabled = true;
    try { enabled = Boolean(el.enabled()); } catch (e) {}
    var checked = false;
    try { var v = el.value(); if (v === 1 || v === true || v === '1') checked = true; } catch (e) {}
    if (!checked) { try { if (Boolean(el.selected())) checked = true; } catch (e) {} }
    var value = '';
    try { var held = el.value(); if (typeof held === 'string') value = held; } catch (e) {}
    out.push({name: readName(el, role), role: role, bounds: readBounds(el), enabled: enabled, checked: checked, value: value});
    try {
      var children = el.uiElements();
      for (var i = 0; i < children.length; i++) walk(children[i], depth + 1);
    } catch (e) {}
  }
  if (procs.length > 0) {
    var wins = procs[0].windows();
    for (var i = 0; i < wins.length; i++) walk(wins[i], 0);
  }
  return JSON.stringify(out);
}
"#;

/// Query live accessible widgets for `pid` across Linux (AT-SPI), Windows (UI Automation),
/// and macOS (Accessibility). Fails closed with an explicit diagnostic when unavailable.
///
/// # Example
/// ```no_run
/// use oblikovati_bdd::query_accessible_widgets;
/// let _nodes = query_accessible_widgets(std::process::id());
/// ```
pub fn query_accessible_widgets(pid: u32) -> Result<Vec<A11yNode>, String> {
    #[cfg(target_os = "linux")]
    return query_linux_widgets(pid);
    #[cfg(target_os = "windows")]
    return query_windows_widgets(pid);
    #[cfg(target_os = "macos")]
    return query_macos_widgets(pid);
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        let _ = pid;
        Err(format!(
            "accessible widget discovery is not supported on OS {:?}: expected linux, windows, or macos",
            std::env::consts::OS
        ))
    }
}

#[cfg(target_os = "linux")]
fn query_linux_widgets(pid: u32) -> Result<Vec<A11yNode>, String> {
    let mut nodes = query_atspi_tree(pid)?;
    if crate::nested_weston::is_active()
        && let Some(window) = crate::nested_weston::find_window(pid)?
    {
        crate::nested_weston::move_to_display(&mut nodes, &window);
    }
    Ok(nodes)
}

#[cfg(target_os = "linux")]
fn query_atspi_tree(pid: u32) -> Result<Vec<A11yNode>, String> {
    run_a11y_probe(
        "python3",
        &["-c", ATSPI_PROBE_SCRIPT, &pid.to_string()],
        "AT-SPI",
        pid,
    )
}

#[cfg(target_os = "windows")]
fn query_windows_widgets(pid: u32) -> Result<Vec<A11yNode>, String> {
    let script = format!("& {{ {WINDOWS_UIA_PROBE_SCRIPT} }} -TargetPid {pid}");
    run_a11y_probe(
        "powershell",
        &["-NoProfile", "-NonInteractive", "-Command", &script],
        "UI Automation",
        pid,
    )
}

#[cfg(target_os = "macos")]
fn query_macos_widgets(pid: u32) -> Result<Vec<A11yNode>, String> {
    let pid_arg = pid.to_string();
    if let Some(prog) = crate::a11y_macos::cached_macos_ax_probe_binary().and_then(|p| p.to_str()) {
        return run_a11y_probe(prog, &[&pid_arg], "macOS Accessibility", pid);
    }
    let args = ["-l", "JavaScript", "-e", MACOS_A11Y_PROBE_SCRIPT, &pid_arg];
    run_a11y_probe("osascript", &args, "macOS Accessibility", pid)
}

/// Backwards-compatible alias for [`query_accessible_widgets`].
///
/// # Example
/// ```no_run
/// use oblikovati_bdd::query_atspi_widgets;
/// let _nodes = query_atspi_widgets(std::process::id());
/// ```
pub fn query_atspi_widgets(pid: u32) -> Result<Vec<A11yNode>, String> {
    query_accessible_widgets(pid)
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
fn run_a11y_probe(
    program: &str,
    args: &[&str],
    backend: &str,
    pid: u32,
) -> Result<Vec<A11yNode>, String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|e| format!("spawn {program} {backend} probe: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "{backend} probe failed for pid {pid}: {}",
            stderr.trim()
        ));
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    parse_a11y_tree_json(&stdout)
}

/// Probe whether the desktop accessibility subsystem is reachable on the host OS.
pub(crate) fn probe_accessibility_bus() -> bool {
    #[cfg(target_os = "linux")]
    return Command::new("busctl")
        .args(["--user", "status", "org.a11y.Bus"])
        .output()
        .is_ok_and(|o| o.status.success());
    #[cfg(target_os = "windows")]
    return true;
    #[cfg(target_os = "macos")]
    return probe_macos_accessibility();
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    false
}

#[cfg(target_os = "macos")]
fn probe_macos_accessibility() -> bool {
    Command::new("osascript")
        .args([
            "-l",
            "JavaScript",
            "-e",
            "ObjC.import('ApplicationServices'); $.AXIsProcessTrusted() ? '1' : '0'",
        ])
        .output()
        .is_ok_and(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).trim() == "1")
}

#[cfg(test)]
pub(crate) fn probe_scripts_present() -> (bool, bool, bool) {
    (
        !ATSPI_PROBE_SCRIPT.is_empty(),
        !WINDOWS_UIA_PROBE_SCRIPT.is_empty(),
        !MACOS_A11Y_PROBE_SCRIPT.is_empty()
            && !crate::a11y_macos::MACOS_NATIVE_AX_OBJC_SOURCE.is_empty(),
    )
}
