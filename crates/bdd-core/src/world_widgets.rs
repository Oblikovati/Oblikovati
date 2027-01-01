// SPDX-License-Identifier: GPL-2.0-only
//! Cross-platform native OS scroll/key-combo wrappers and accessible widget interaction helpers
//! on [`BddWorld`] (#4301).

use crate::{
    a11y::{A11yNode, find_widget_by_name, query_accessible_widgets},
    input_platform::{PointerAction, dispatch_key_combo, dispatch_pointer_action, dispatch_scroll},
    wait::Patience,
    world::BddWorld,
};

/// Time that the application has to show a widget after the previous step.
const FIND_TIME: std::time::Duration = std::time::Duration::from_millis(1500);

impl BddWorld {
    /// Scroll the mouse wheel at screen coordinate `(x, y)` by `delta_y` notches via native OS input.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::BddWorld;
    /// let mut world = BddWorld::new();
    /// let _ = world.scroll_at(200, 200, 2);
    /// ```
    pub fn scroll_at(&mut self, x: i16, y: i16, delta_y: i16) -> Result<(), String> {
        dispatch_scroll(&mut self.provenance, [x, y], i32::from(delta_y))?;
        self.settle_input();
        Ok(())
    }

    /// Press modifier keysyms, tap `keysym`, then release modifiers via native OS input.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::{BddWorld, KEYSYM_CONTROL_L};
    /// let mut world = BddWorld::new();
    /// let _ = world.key_combo(&[KEYSYM_CONTROL_L], b'z' as u32);
    /// ```
    pub fn key_combo(&mut self, modifiers: &[u32], keysym: u32) -> Result<(), String> {
        dispatch_key_combo(&mut self.provenance, modifiers, keysym)?;
        self.settle_input();
        Ok(())
    }

    /// Query all accessible UI widgets exposed by the running `oblikovati` process.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::BddWorld;
    /// let world = BddWorld::new();
    /// let _widgets = world.query_widgets();
    /// ```
    pub fn query_widgets(&self) -> Result<Vec<A11yNode>, String> {
        let pid = self.app()?.pid();
        self.settle_input();
        query_accessible_widgets(pid)
    }

    /// Wait until the application drew the effect of all input and requests before this call.
    ///
    /// The window answers a request after the input that came before it, thus the time of a slow
    /// frame has no influence. A closed application gives an error, which the next step reports.
    ///
    /// # Panics
    /// When the window gives no answer in the time of a request. The step fails here, because the
    /// late answer would be read as the answer to the next request (#4405).
    ///
    /// Example: `world.click_at(place)?; world.settle_input();`
    pub fn settle_input(&self) {
        let Ok(app) = self.app() else { return };
        let answer = app.call_wire("documents.list", b"{}");
        if let Err(error) = answer
            && is_no_answer(&error.to_string())
        {
            panic!("expected the window to draw the last input, got no answer: {error}");
        }
    }

    /// Find the first accessible widget whose label matches `query` (see [`find_widget_by_name`]).
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::BddWorld;
    /// let world = BddWorld::new();
    /// let _node = world.find_widget("OK");
    /// ```
    pub fn find_widget(&self, query: &str) -> Result<A11yNode, String> {
        let mut patience = Patience::new(FIND_TIME);
        loop {
            let nodes = self.query_widgets()?;
            if let Some(found) = find_widget_by_name(&nodes, query) {
                return Ok(found.clone());
            }
            if patience.is_over() {
                return Err(format!(
                    "accessible widget {query:?}: not found in {} node(s)",
                    nodes.len()
                ));
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
    }

    /// Locate accessible widget `query` and move the OS pointer over its center without clicking.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::BddWorld;
    /// let mut world = BddWorld::new();
    /// let _node = world.hover_widget("Coincident");
    /// ```
    pub fn hover_widget(&mut self, query: &str) -> Result<A11yNode, String> {
        self.perform_widget_action(query, PointerAction::Hover)
    }

    /// Locate accessible widget `query` and left-click its center via native OS input.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::BddWorld;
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
    /// use oblikovati_bdd_core::BddWorld;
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
    /// use oblikovati_bdd_core::BddWorld;
    /// let mut world = BddWorld::new();
    /// let _node = world.right_click_widget("Sheet:1");
    /// ```
    pub fn right_click_widget(&mut self, query: &str) -> Result<A11yNode, String> {
        self.perform_widget_action(query, PointerAction::RightClick)
    }

    /// Locate accessible widget matching `query` and `role`, and left-click its center.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::BddWorld;
    /// let mut world = BddWorld::new();
    /// let _node = world.click_widget_with_role("Cartesian", "check box");
    /// ```
    pub fn click_widget_with_role(&mut self, query: &str, role: &str) -> Result<A11yNode, String> {
        let mut patience = Patience::new(FIND_TIME);
        let node = loop {
            let nodes = self.query_widgets()?;
            if let Some(found) = nodes
                .iter()
                .rfind(|n| n.role == role && n.name.eq_ignore_ascii_case(query))
            {
                break found.clone();
            }
            if patience.is_over() {
                return Err(format!(
                    "accessible widget {query:?} (role {role:?}): not found"
                ));
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
        };
        let center = widget_center(&node, query)?;
        dispatch_pointer_action(&mut self.provenance, PointerAction::Click, center)?;
        self.settle_input();
        Ok(node)
    }

    /// The widget when two readings give the same place. A menu that opens gets its size and its
    /// place in its first frames, thus a click on the first reading can hit another row (#4430).
    fn widget_at_rest(&self, query: &str, first: A11yNode) -> A11yNode {
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(450);
        let mut last = first;
        while std::time::Instant::now() < deadline {
            // Each reading asks the window first, thus there is a new frame between two of them.
            let Ok(next) = self.find_widget(query) else {
                return last;
            };
            if next.bounds == last.bounds {
                return next;
            }
            last = next;
        }
        last
    }

    fn perform_widget_action(
        &mut self,
        query: &str,
        action: PointerAction,
    ) -> Result<A11yNode, String> {
        let node = match self.find_widget(query) {
            Ok(n) => n,
            Err(err) => self.maybe_expand_sketch3d_ribbon(query, err)?,
        };
        let node = self.widget_at_rest(query, node);
        let node = self.scroll_into_view(node)?;
        let center = widget_center(&node, query)?;
        dispatch_pointer_action(&mut self.provenance, action, center)?;
        self.settle_input();
        Ok(node)
    }

    /// Close the active `oblikovati` process (persisting its profile) and relaunch a fresh process.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::BddWorld;
    /// let mut world = BddWorld::new();
    /// world.launch_app(&[]).unwrap();
    /// let _new_pid = world.restart_app().unwrap();
    /// ```
    pub fn restart_app(&mut self) -> Result<u32, String> {
        let cfg_dir = self.prepare_restart_config_dir()?;
        let old_pid = self.shutdown_saving_profile(&cfg_dir)?;
        let mode = crate::driver::LaunchMode::from_env();
        let cfg_str = cfg_dir.to_string_lossy().into_owned();
        let env = [("OBK_CONFIG_DIR", cfg_str.as_str())];
        let next = crate::driver::AppProcess::spawn_with_env(mode, &[], &env)?;
        if Some(next.pid()) == old_pid {
            return Err(format!("restart_app: pid {} did not change", next.pid()));
        }
        let new_pid = next.pid();
        self.attach_os_window(mode, &next)?;
        self.process = Some(next);
        Ok(new_pid)
    }

    /// Start the application with `profile` as its configuration folder. The profile is a
    /// writable copy, thus the session can change it.
    ///
    /// # Example
    /// ```no_run
    /// let mut world = oblikovati_bdd_core::BddWorld::new();
    /// let profile = world.copy_pinned_fixture("fixtures/preferences/ribbon-normal").unwrap();
    /// world.launch_app_with_profile(&profile).unwrap();
    /// ```
    pub fn launch_app_with_profile(&mut self, profile: &std::path::Path) -> Result<(), String> {
        self.require_fresh_profile();
        let mode = crate::driver::LaunchMode::from_env();
        let folder = profile.to_string_lossy();
        let env = [("OBK_CONFIG_DIR", folder.as_ref())];
        let process = crate::driver::AppProcess::spawn_with_env(mode, &[], &env)?;
        self.attach_os_window(mode, &process)?;
        self.process = Some(process);
        Ok(())
    }

    fn prepare_restart_config_dir(&mut self) -> Result<std::path::PathBuf, String> {
        let cfg_dir = self.ensure_scratch_dir()?.join("obk-config");
        std::fs::create_dir_all(&cfg_dir)
            .map_err(|e| format!("create restart config dir {}: {e}", cfg_dir.display()))?;
        Ok(cfg_dir)
    }

    fn shutdown_saving_profile(
        &mut self,
        cfg_dir: &std::path::Path,
    ) -> Result<Option<u32>, String> {
        let Some(mut proc) = self.process.take() else {
            return Ok(None);
        };
        let old_pid = proc.pid();
        let close_args = oblikovati_api::wire::CloseAllDocumentsArgs { force: true };
        let _ = proc.client().documents().close_all(&close_args);
        proc.shutdown();
        if let Some(src) = proc.config_dir()
            && src.exists()
        {
            crate::world::copy_dir_recursive(src, cfg_dir)?;
        }
        Ok(Some(old_pid))
    }

    fn maybe_expand_sketch3d_ribbon(
        &mut self,
        query: &str,
        original_err: String,
    ) -> Result<A11yNode, String> {
        if self.sketch.active_sketch3d_id.is_none() {
            return Err(original_err);
        }
        let Some(group) = collapsed_sketch3d_ribbon_group(query) else {
            return Err(original_err);
        };
        let nodes = self.query_widgets()?;
        if let Some(btn) = find_widget_by_name(&nodes, group)
            && let Ok(center) = widget_center(btn, group)
        {
            dispatch_pointer_action(&mut self.provenance, PointerAction::Click, center)?;
        }
        // A new popup shows its buttons without a place in its first frames.
        let placed = crate::wait::wait_for(FIND_TIME, || {
            self.find_widget(query)
                .ok()
                .filter(|node| node.bounds.is_some())
        });
        placed.ok_or(original_err)
    }
}

/// Ends of the error text of a read that reached its time limit: Linux, macOS, and Windows.
const NO_ANSWER: [&str; 3] = ["(os error 11)", "(os error 35)", "(os error 10060)"];

/// Whether the error of a request tells that the application gave no answer in time.
fn is_no_answer(error: &str) -> bool {
    NO_ANSWER.iter().any(|end| error.ends_with(end))
}

/// Ribbon overflow groups that hide 3D sketch tools when the ribbon is narrow, with the tool
/// names each group hides.
const SKETCH3D_RIBBON_OVERFLOW: &[(&str, &[&str])] = &[
    (
        "Constrain",
        &[
            "Dimension",
            "Coincident",
            "Colinear",
            "Equal",
            "Fix",
            "Tangent",
            "Parallel",
            "Perpendicular",
            "Smooth (G2)",
            "On Face",
            "Show Constraints",
            "Show All Constraints",
            "Snap Object",
            "Infer Constraints",
            "X Parallel",
            "Y Parallel",
            "Z Parallel",
            "XY Parallel",
            "YZ Parallel",
            "XZ Parallel",
        ],
    ),
    (
        "Format",
        &["Construction", "Center Point", "Driven Dimension"],
    ),
    ("Insert", &["Points", "ACAD"]),
    ("Modify", &["Trim", "Extend", "Split", "3D Transform"]),
    ("Pattern", &["Mirror"]),
    ("Arc Options", &["Arc Three Point", "Arc Center Point"]),
];

/// The collapsed ribbon group that hides 3D sketch tool `query`, if any.
fn collapsed_sketch3d_ribbon_group(query: &str) -> Option<&'static str> {
    SKETCH3D_RIBBON_OVERFLOW
        .iter()
        .find(|(_, tools)| tools.contains(&query))
        .map(|(group, _)| *group)
}

pub fn widget_center(node: &A11yNode, query: &str) -> Result<[i16; 2], String> {
    node.center().ok_or_else(|| {
        format!(
            "accessible widget {query:?} ({:?}): expected positive bounds, got {:?}",
            node.name, node.bounds
        )
    })
}

#[cfg(not(target_os = "linux"))]
pub fn probe_non_linux_window(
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
pub fn window_info_from_a11y_nodes(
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

#[cfg(test)]
mod request_time_tests {
    use super::is_no_answer;

    #[test]
    fn only_a_request_at_its_time_limit_has_no_answer() {
        let late =
            "wire read for \"documents.list\": Resource temporarily unavailable (os error 11)";
        assert!(is_no_answer(late));
        for closed in [
            "wire EOF for \"documents.list\": oblikovati process closed connection",
            "wire write for \"documents.list\": Broken pipe (os error 32)",
            "wire read for \"documents.list\": Connection reset by peer (os error 104)",
        ] {
            assert!(!is_no_answer(closed), "{closed}");
        }
    }
}

#[cfg(test)]
mod ribbon_overflow_tests {
    use super::collapsed_sketch3d_ribbon_group;

    #[test]
    fn collapsed_sketch3d_ribbon_group_maps_each_hidden_tool_to_its_group() {
        let cases = [
            ("XZ Parallel", Some("Constrain")),
            ("Driven Dimension", Some("Format")),
            ("Driven", None),
            ("Constraint Visibility", None),
            ("ACAD", Some("Insert")),
            ("3D Transform", Some("Modify")),
            ("Mirror", Some("Pattern")),
            ("Arc Center Point", Some("Arc Options")),
            ("Line", None),
        ];
        for (tool, expected) in cases {
            assert_eq!(collapsed_sketch3d_ribbon_group(tool), expected, "{tool}");
        }
    }
}
