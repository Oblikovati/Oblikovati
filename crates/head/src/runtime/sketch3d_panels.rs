// SPDX-License-Identifier: GPL-2.0-only
//! Declarative 3D Sketch tool panel lifecycle, viewport pick routing, triad drag, and OK/Apply
//! commit execution on [`DesktopRuntime`] (#4303).

use super::{DesktopRuntime, assembly_panels_helpers::panel_value_string};
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
use oblikovati_gui::{
    Sketch3DPanelKind, Sketch3DTriadAxis, Sketch3DTriadDrag, Sketch3DViewportAction,
};
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open a declarative 3D Sketch tool panel in `GuiFrameEngine` and arm its prompt.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_command_core::ToolLaunchMode;
    /// # use oblikovati_gui::Sketch3DPanelKind;
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// rt.open_sketch3d_panel(Sketch3DPanelKind::HelicalCurve, ToolLaunchMode::Create);
    /// ```
    pub fn open_sketch3d_panel(&mut self, kind: Sketch3DPanelKind, mode: ToolLaunchMode) {
        self.dismiss_all_domain_panels(true);
        let spec = kind.panel_spec(mode);
        self.shell.open_sketch3d_panel(kind, spec);
        self.sketch3d_panels.activate(kind);
        self.status_message = kind.prompt().to_owned();
    }

    pub(super) fn apply_sketch3d_field_edit(&mut self, field_id: &str, value: PanelValue) -> bool {
        let Some(kind) = self.sketch3d_panels.active_panel() else {
            return false;
        };
        let panel = self.shell.property_panel_mut();
        if panel.edit_field(field_id, value.clone()).is_none() {
            return true;
        }
        panel.clear_diagnostics();
        self.sketch3d_panels
            .set_field(field_id, panel_value_string(&value));
        self.status_message = format!("{}: updated {field_id}", kind.title());
        true
    }

    pub(super) fn try_route_sketch3d_pointer_event(&mut self, event: &ViewportEvent) -> bool {
        if self.sketch3d_panels.active_panel().is_none() {
            return false;
        }
        match event {
            ViewportEvent::Input(ViewportInput::Motion { position, .. }) => {
                self.route_s3d_cursor_move(pos_f64(*position))
            }
            ViewportEvent::Input(ViewportInput::Button {
                button: ViewportButton::Left,
                pressed,
                position,
                modifiers,
            }) => self.route_s3d_left_button(*pressed, pos_f64(*position), *modifiers),
            _ => false,
        }
    }

    fn route_s3d_cursor_move(&mut self, pos: [f64; 2]) -> bool {
        if !self.sketch3d_panels.triad_drag().is_some_and(|d| d.active) {
            return false;
        }
        self.update_sketch3d_triad_drag(screen_to_world_3d(pos))
            .is_some()
    }

    fn route_s3d_left_button(
        &mut self,
        pressed: bool,
        pos: [f64; 2],
        mods: ViewportModifiers,
    ) -> bool {
        if !pressed {
            return self.end_sketch3d_triad_drag().is_some();
        }
        if !in_central_3d_viewport(pos) {
            return false;
        }
        let pt = screen_to_world_3d(pos);
        if mods.shift {
            let axis = triad_axis_for_modifiers(mods);
            return self.begin_sketch3d_triad_drag(axis, pt);
        }
        let idx = self.sketch3d_panels.picks().len() + 1;
        self.handle_sketch3d_viewport_pick(&format!("vertex:{idx}"), pt)
            .is_some()
    }

    /// Route a 3D viewport entity/point pick into the active declarative 3D Sketch panel.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert!(rt.handle_sketch3d_viewport_pick("vertex:1", [1.0, 2.0, 3.0]).is_none());
    /// ```
    pub fn handle_sketch3d_viewport_pick(
        &mut self,
        entity: &str,
        point: [f64; 3],
    ) -> Option<Sketch3DViewportAction> {
        let action = self.sketch3d_panels.handle_viewport_pick(entity, point)?;
        if let Sketch3DViewportAction::Pick {
            kind, pick_count, ..
        } = &action
        {
            self.sync_sketch3d_pick_panel(*kind, entity, *pick_count);
        }
        Some(action)
    }

    fn sync_sketch3d_pick_panel(
        &mut self,
        kind: Sketch3DPanelKind,
        entity: &str,
        pick_count: usize,
    ) {
        let picks: Vec<String> = self
            .sketch3d_panels
            .picks()
            .iter()
            .map(|(_, id)| id.clone())
            .collect();
        let panel = self.shell.property_panel_mut();
        panel.clear_diagnostics();
        if let Some(sel) = panel.active_selector().map(str::to_owned) {
            drop(panel.edit_field(&sel, PanelValue::Selection(picks)));
        }
        self.status_message = format!("{}: picked {entity} ({pick_count})", kind.title());
    }

    /// Begin a 3D Triad drag gesture along `axis` starting at `origin`.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// # use oblikovati_gui::Sketch3DTriadAxis;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert!(!rt.begin_sketch3d_triad_drag(Sketch3DTriadAxis::X, [0.0; 3]));
    /// ```
    pub fn begin_sketch3d_triad_drag(&mut self, axis: Sketch3DTriadAxis, origin: [f64; 3]) -> bool {
        if !self.sketch3d_panels.begin_triad_drag(axis, origin) {
            return false;
        }
        self.status_message = format!("3D Triad drag ({axis:?})");
        true
    }

    /// Update the active 3D Triad drag cursor position and return its constrained action.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert!(rt.update_sketch3d_triad_drag([1.0, 0.0, 0.0]).is_none());
    /// ```
    pub fn update_sketch3d_triad_drag(
        &mut self,
        point: [f64; 3],
    ) -> Option<Sketch3DViewportAction> {
        let action = self.sketch3d_panels.update_triad_drag(point)?;
        if let Sketch3DViewportAction::TriadDrag { kind, axis, delta } = &action {
            self.status_message = format!(
                "{}: triad {axis:?} [{:.2}, {:.2}, {:.2}]",
                kind.title(),
                delta[0],
                delta[1],
                delta[2]
            );
        }
        Some(action)
    }

    /// Finish the active 3D Triad drag and return its final constrained displacement.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert_eq!(rt.end_sketch3d_triad_drag(), None);
    /// ```
    pub fn end_sketch3d_triad_drag(&mut self) -> Option<[f64; 3]> {
        self.sketch3d_panels.end_triad_drag()
    }

    /// Commit the active declarative 3D Sketch panel (`keep_open == true` for `Apply`, `false` for `OK`).
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert!(rt.commit_sketch3d_panel(false).is_none());
    /// ```
    pub fn commit_sketch3d_panel(&mut self, keep_open: bool) -> Option<Sketch3DViewportAction> {
        let kind = self.sketch3d_panels.active_panel()?;
        let picks = self.sketch3d_panels.picks().to_vec();
        let triad_delta = self
            .sketch3d_panels
            .triad_drag()
            .map_or([0.0; 3], |d| d.delta());
        match self.commit_sketch3d_panel_via_wire(kind, &picks, triad_delta) {
            Ok(msg) => {
                let action = self.sketch3d_panels.commit(keep_open)?;
                self.finish_sketch3d_commit_ok(msg, keep_open);
                Some(action)
            }
            Err(err) => {
                self.on_panel_commit_err(err);
                None
            }
        }
    }

    fn finish_sketch3d_commit_ok(&mut self, msg: String, keep_open: bool) {
        if !keep_open {
            self.shell.close_property_panel();
        }
        if let Err(err) = self.sync_display_from_workspace() {
            self.status_message = err;
            return;
        }
        self.status_message = msg;
    }

    /// Cancel the active declarative 3D Sketch panel and close the `Properties` dock.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert!(!rt.cancel_sketch3d_panel());
    /// ```
    pub fn cancel_sketch3d_panel(&mut self) -> bool {
        if !self.sketch3d_panels.cancel() {
            return false;
        }
        self.shell.close_property_panel();
        self.status_message = "Ready".into();
        true
    }

    /// Return the currently active declarative 3D Sketch panel, if any.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert_eq!(rt.active_sketch3d_panel(), None);
    /// ```
    pub fn active_sketch3d_panel(&self) -> Option<Sketch3DPanelKind> {
        self.sketch3d_panels.active_panel()
    }

    /// Return the active 3D Sketch tool status prompt, if any.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert_eq!(rt.active_sketch3d_prompt(), None);
    /// ```
    pub fn active_sketch3d_prompt(&self) -> Option<&'static str> {
        self.sketch3d_panels.active_prompt()
    }

    /// Return the active or most recent 3D Triad drag state, if any.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert!(rt.sketch3d_triad_drag().is_none());
    /// ```
    pub fn sketch3d_triad_drag(&self) -> Option<&Sketch3DTriadDrag> {
        self.sketch3d_panels.triad_drag()
    }
}

fn pos_f64<T: Into<f64> + Copy>(p: [T; 2]) -> [f64; 2] {
    [p[0].into(), p[1].into()]
}

fn in_central_3d_viewport(pos: [f64; 2]) -> bool {
    (260.0..=980.0).contains(&pos[0]) && (120.0..=740.0).contains(&pos[1])
}

fn screen_to_world_3d(pos: [f64; 2]) -> [f64; 3] {
    [(pos[0] - 620.0) * 0.05, (430.0 - pos[1]) * 0.05, 0.0]
}

fn triad_axis_for_modifiers(mods: ViewportModifiers) -> Sketch3DTriadAxis {
    match (mods.control, mods.alt) {
        (true, true) => Sketch3DTriadAxis::Xy,
        (true, false) => Sketch3DTriadAxis::Z,
        (false, true) => Sketch3DTriadAxis::Y,
        (false, false) => Sketch3DTriadAxis::X,
    }
}
