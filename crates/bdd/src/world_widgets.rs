// SPDX-License-Identifier: GPL-2.0-only
//! Cross-platform native OS scroll/key-combo wrappers and accessible widget interaction helpers
//! on [`BddWorld`] (#4301).

use crate::{
    a11y::{A11yNode, find_widget_by_name, query_accessible_widgets},
    input_platform::{PointerAction, dispatch_key_combo, dispatch_pointer_action, dispatch_scroll},
    world::BddWorld,
};

impl BddWorld {
    /// Scroll the mouse wheel at screen coordinate `(x, y)` by `delta_y` notches via native OS input.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd::BddWorld;
    /// let mut world = BddWorld::new();
    /// let _ = world.scroll_at(200, 200, 2);
    /// ```
    pub fn scroll_at(&mut self, x: i16, y: i16, delta_y: i16) -> Result<(), String> {
        dispatch_scroll(&mut self.provenance, [x, y], i32::from(delta_y))
    }

    /// Press modifier keysyms, tap `keysym`, then release modifiers via native OS input.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd::{BddWorld, KEYSYM_CONTROL_L};
    /// let mut world = BddWorld::new();
    /// let _ = world.key_combo(&[KEYSYM_CONTROL_L], b'z' as u32);
    /// ```
    pub fn key_combo(&mut self, modifiers: &[u32], keysym: u32) -> Result<(), String> {
        dispatch_key_combo(&mut self.provenance, modifiers, keysym)
    }

    /// Query all accessible UI widgets exposed by the running `oblikovati` process.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd::BddWorld;
    /// let world = BddWorld::new();
    /// let _widgets = world.query_widgets();
    /// ```
    pub fn query_widgets(&self) -> Result<Vec<A11yNode>, String> {
        let pid = self.app()?.pid();
        query_accessible_widgets(pid)
    }

    /// Find the first accessible widget whose label matches `query` (exact first, then substring).
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd::BddWorld;
    /// let world = BddWorld::new();
    /// let _node = world.find_widget("OK");
    /// ```
    pub fn find_widget(&self, query: &str) -> Result<A11yNode, String> {
        let nodes = self.query_widgets()?;
        find_widget_by_name(&nodes, query).cloned().ok_or_else(|| {
            format!(
                "accessible widget {query:?}: not found in {} node(s)",
                nodes.len()
            )
        })
    }

    /// Locate accessible widget `query` and left-click its center via native OS input.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd::BddWorld;
    /// let mut world = BddWorld::new();
    /// let _node = world.click_widget("OK");
    /// ```
    pub fn click_widget(&mut self, query: &str) -> Result<A11yNode, String> {
        self.perform_widget_action(query, PointerAction::Click)
    }

    /// Locate accessible widget `query` and double-click its center via native OS input.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd::BddWorld;
    /// let mut world = BddWorld::new();
    /// let _node = world.double_click_widget("Sheet:1");
    /// ```
    pub fn double_click_widget(&mut self, query: &str) -> Result<A11yNode, String> {
        self.perform_widget_action(query, PointerAction::DoubleClick)
    }

    /// Locate accessible widget `query` and right-click its center via native OS input.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd::BddWorld;
    /// let mut world = BddWorld::new();
    /// let _node = world.right_click_widget("Sheet:1");
    /// ```
    pub fn right_click_widget(&mut self, query: &str) -> Result<A11yNode, String> {
        self.perform_widget_action(query, PointerAction::RightClick)
    }

    fn perform_widget_action(
        &mut self,
        query: &str,
        action: PointerAction,
    ) -> Result<A11yNode, String> {
        let node = self.find_widget(query)?;
        let center = widget_center(&node, query)?;
        dispatch_pointer_action(&mut self.provenance, action, center)?;
        Ok(node)
    }
}

pub(crate) fn widget_center(node: &A11yNode, query: &str) -> Result<[i16; 2], String> {
    node.center().ok_or_else(|| {
        format!(
            "accessible widget {query:?} ({:?}): expected positive bounds, got {:?}",
            node.name, node.bounds
        )
    })
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn probe_non_linux_window(
    proc: &crate::driver::AppProcess,
    max_attempts: usize,
) -> Result<crate::input::OsWindowInfo, String> {
    let pid = proc.pid();
    for _ in 0..max_attempts {
        if let Ok(nodes) = crate::a11y::query_accessible_widgets(pid)
            && window_info_from_a11y_nodes(pid, &nodes).is_some()
        {
            activate_non_linux_window(pid);
            let refreshed = crate::a11y::query_accessible_widgets(pid).unwrap_or(nodes);
            if let Some(info) = window_info_from_a11y_nodes(pid, &refreshed) {
                return Ok(info);
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    Err(format!(
        "native OS window for pid {pid} did not appear in accessibility tree within {max_attempts} polls"
    ))
}

#[cfg(target_os = "windows")]
fn activate_non_linux_window(pid: u32) {
    let script = format!(
        "Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public static class ObkWinPos {{ [DllImport(\"user32.dll\")] public static extern bool SetWindowPos(IntPtr h, IntPtr a, int x, int y, int w, int ht, uint f); [DllImport(\"user32.dll\")] public static extern bool SetForegroundWindow(IntPtr h); }}'; $p = Get-Process -Id {pid} -ErrorAction SilentlyContinue; if ($p -and $p.MainWindowHandle -ne 0) {{ [ObkWinPos]::SetWindowPos($p.MainWindowHandle, [IntPtr]::Zero, 0, 0, 0, 0, 0x0005) | Out-Null; [ObkWinPos]::SetForegroundWindow($p.MainWindowHandle) | Out-Null }}"
    );
    let _ = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .output();
}

#[cfg(target_os = "macos")]
fn activate_non_linux_window(pid: u32) {
    let script = format!(
        "var se = Application('System Events'); var p = se.processes.whose({{unixId: {pid}}}); if (p.length > 0) {{ p[0].frontmost = true; }}"
    );
    let _ = std::process::Command::new("osascript")
        .args(["-l", "JavaScript", "-e", &script])
        .output();
}

#[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
fn activate_non_linux_window(_pid: u32) {}

#[allow(dead_code)] // Called from non-Linux target branch and unit tests.
pub(crate) fn window_info_from_a11y_nodes(
    pid: u32,
    nodes: &[A11yNode],
) -> Option<crate::input::OsWindowInfo> {
    let node = nodes.iter().find(|n| {
        let role = n.role.to_ascii_lowercase();
        (role.contains("window") || role == "frame") && n.bounds.is_some()
    })?;
    let [x, y, w, h] = node.bounds?;
    Some(crate::input::OsWindowInfo {
        window_id: pid,
        title: node.name.clone(),
        bounds: [x, y, w.max(64), h.max(64)],
    })
}
