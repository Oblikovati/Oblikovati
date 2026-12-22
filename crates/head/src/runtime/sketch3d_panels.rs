// SPDX-License-Identifier: GPL-2.0-only
//! Declarative 3D Sketch tool panel lifecycle, viewport pick routing, triad drag, and OK/Apply
//! commit execution on [`DesktopRuntime`] (#4303).

use super::{
    DesktopRuntime,
    assembly_panels_helpers::panel_value_string,
    sketch3d_panels_commit::{SelectorSlot, selector_slots},
    sketch3d_panels_helpers::Sketch3DPicks,
};
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
use oblikovati_gui::{
    GenericPropertyPanel, Sketch3DPanelKind, Sketch3DTriadAxis, Sketch3DTriadDrag,
    Sketch3DViewportAction,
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
        self.frame.sketch3d_selector_explicit = false;
        self.status_message = kind.prompt().to_owned();
    }

    pub(super) fn open_sketch3d_panel_from_command(&mut self, kind: Sketch3DPanelKind) {
        let mode = ToolLaunchMode::Create;
        let started = self
            .workspace
            .start_command_in_repl(kind.command_id(), mode)
            .is_ok();
        if started {
            self.open_sketch3d_panel_preserving_repl(kind, mode);
        } else {
            self.open_sketch3d_panel(kind, mode);
        }
    }

    pub(super) fn open_sketch3d_panel_preserving_repl(
        &mut self,
        kind: Sketch3DPanelKind,
        mode: ToolLaunchMode,
    ) {
        self.dismiss_all_domain_panels(false);
        let spec = kind.panel_spec(mode);
        self.shell.open_sketch3d_panel(kind, spec);
        self.sketch3d_panels.activate(kind);
        self.frame.sketch3d_selector_explicit = false;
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
        if let PanelValue::Selection(refs) = &value {
            let max_count = panel
                .active_spec()
                .and_then(|s| selector_slots(s).into_iter().find(|c| c.id == field_id))
                .and_then(|c| c.max_count);
            self.sketch3d_panels
                .set_selector_picks(field_id, refs, max_count);
        }
        self.sketch3d_panels
            .set_field(field_id, panel_value_string(&value));
        self.forward_sketch3d_field_to_repl(kind, field_id, value);
        self.status_message = format!("{}: updated {field_id}", kind.title());
        true
    }

    pub(super) fn try_route_sketch3d_pointer_event(&mut self, event: &ViewportEvent) -> bool {
        if self.sketch3d_panels.active_panel().is_none() {
            return false;
        }
        match event {
            ViewportEvent::Input(ViewportInput::Motion { position, .. }) => {
                self.route_s3d_cursor_move([f64::from(position[0]), f64::from(position[1])])
            }
            ViewportEvent::Input(ViewportInput::Button {
                button: ViewportButton::Left,
                pressed,
                position,
                modifiers,
            }) => self.route_s3d_left_button(
                *pressed,
                [f64::from(position[0]), f64::from(position[1])],
                *modifiers,
            ),
            _ => false,
        }
    }

    fn route_s3d_cursor_move(&mut self, pos: [f64; 2]) -> bool {
        if !self.sketch3d_panels.triad_drag().is_some_and(|d| d.active) {
            return false;
        }
        let world = [(pos[0] - 620.0) * 0.05, (430.0 - pos[1]) * 0.05, 0.0];
        self.update_sketch3d_triad_drag(world).is_some()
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
        if !(260.0..=980.0).contains(&pos[0]) || !(120.0..=740.0).contains(&pos[1]) {
            return false;
        }
        let pt = [(pos[0] - 620.0) * 0.05, (430.0 - pos[1]) * 0.05, 0.0];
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
        let (action, target_id) = self.record_sketch3d_panel_pick_with_target(entity, point)?;
        if let Sketch3DViewportAction::Pick { kind, .. } = &action {
            self.forward_sketch3d_pick_to_repl(*kind, target_id.as_deref(), entity, point);
        }
        Some(action)
    }

    pub(super) fn record_sketch3d_panel_pick(
        &mut self,
        entity: &str,
        point: [f64; 3],
    ) -> Option<Sketch3DViewportAction> {
        self.record_sketch3d_panel_pick_with_target(entity, point)
            .map(|(action, _)| action)
    }

    fn record_sketch3d_panel_pick_with_target(
        &mut self,
        entity: &str,
        point: [f64; 3],
    ) -> Option<(Sketch3DViewportAction, Option<String>)> {
        let explicit = std::mem::take(&mut self.frame.sketch3d_selector_explicit);
        let target = self.pick_sketch3d_selector_target(explicit);
        let action = match &target {
            Some((id, max)) => self
                .sketch3d_panels
                .handle_selector_pick(id, entity, point, *max)?,
            None => self.sketch3d_panels.handle_viewport_pick(entity, point)?,
        };
        let target_id = target.map(|(id, _)| id);
        if let Sketch3DViewportAction::Pick {
            kind, pick_count, ..
        } = &action
        {
            self.sync_sketch3d_pick_panel(*kind, target_id.as_deref(), entity, *pick_count);
        }
        Some((action, target_id))
    }

    fn pick_sketch3d_selector_target(&self, explicit: bool) -> Option<(String, Option<usize>)> {
        let panel = self.shell.property_panel();
        let slots = selector_slots(panel.active_spec()?);
        let idx = pick_target_selector(&slots, panel.active_selector(), explicit)?;
        Some((slots[idx].id.clone(), slots[idx].max_count))
    }

    fn sync_sketch3d_pick_panel(
        &mut self,
        kind: Sketch3DPanelKind,
        target_id: Option<&str>,
        entity: &str,
        pick_count: usize,
    ) {
        let selected: Vec<String> = target_id
            .map(|id| {
                self.sketch3d_panels
                    .selector_picks(id)
                    .iter()
                    .map(|(_, e)| e.clone())
                    .collect()
            })
            .unwrap_or_default();
        let panel = self.shell.property_panel_mut();
        panel.clear_diagnostics();
        if let Some(id) = target_id {
            advance_sketch3d_selector_pick(panel, id, selected);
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
            self.forward_sketch3d_triad_to_repl(*kind, *delta);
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
        let delta = self.sketch3d_panels.end_triad_drag()?;
        if let Some(kind) = self.sketch3d_panels.active_panel() {
            self.forward_sketch3d_triad_to_repl(kind, delta);
        }
        Some(delta)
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
        let by_selector = self.sketch3d_panels.all_selector_picks().clone();
        let triad_delta = self
            .sketch3d_panels
            .triad_drag()
            .map_or([0.0; 3], Sketch3DTriadDrag::delta);
        let bundled = Sketch3DPicks::new(&picks, &by_selector);
        let msg = match self.commit_sketch3d_panel_via_wire(kind, &bundled, triad_delta) {
            Ok(msg) => msg,
            Err(err) => {
                self.on_panel_commit_err(err);
                return None;
            }
        };
        let action = self.sketch3d_panels.commit(keep_open)?;
        self.finish_sketch3d_commit_ok(msg, keep_open);
        Some(action)
    }

    fn finish_sketch3d_commit_ok(&mut self, msg: String, keep_open: bool) {
        if keep_open {
            self.reset_sketch3d_panel_selectors();
        } else {
            self.frame.sketch3d_selector_explicit = false;
            self.shell.close_property_panel();
            self.escape_active_sketch3d_repl_tool();
        }
        if let Err(err) = self.sync_display_from_workspace() {
            self.status_message = err;
            return;
        }
        self.status_message = msg;
    }

    fn reset_sketch3d_panel_selectors(&mut self) {
        let panel = self.shell.property_panel_mut();
        panel.clear_diagnostics();
        let Some(slots) = panel.active_spec().map(selector_slots) else {
            return;
        };
        for slot in &slots {
            drop(panel.edit_field(&slot.id, PanelValue::Selection(Vec::new())));
        }
        panel.set_active_selector(slots.first().map(|s| s.id.clone()));
        self.frame.sketch3d_selector_explicit = false;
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
        self.frame.sketch3d_selector_explicit = false;
        self.shell.close_property_panel();
        self.escape_active_sketch3d_repl_tool();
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

    pub(super) fn resolve_sketch3d_panel_kind(&self, token: &str) -> Option<Sketch3DPanelKind> {
        let trimmed = token.trim();
        if trimmed.is_empty() || trimmed.contains(char::is_whitespace) {
            return None;
        }
        let catalog = self.workspace.repl().catalog();
        let desc = catalog.resolve_id_or_alias(trimmed).or_else(|| {
            let kind = Sketch3DPanelKind::from_command_id(trimmed)?;
            catalog.resolve_id_or_alias(kind.command_id())
        })?;
        desc.is_enabled_for(&catalog.catalog_state())
            .then(|| Sketch3DPanelKind::from_command_id(&desc.id))
            .flatten()
    }
}

fn pick_target_selector(
    slots: &[SelectorSlot],
    active: Option<&str>,
    explicit: bool,
) -> Option<usize> {
    let active_idx = active.and_then(|id| slots.iter().position(|s| s.id == id));
    if explicit && active_idx.is_some() {
        return active_idx;
    }
    let has_room = |s: &SelectorSlot| s.max_count.is_none_or(|m| s.selected_count < m);
    if let Some(idx) = active_idx.filter(|&i| has_room(&slots[i])) {
        return Some(idx);
    }
    slots
        .iter()
        .position(|s| s.selected_count < s.min_count)
        .or_else(|| slots.iter().position(has_room))
        .or(active_idx)
}

fn next_active_selector_after_pick(
    slots: &[SelectorSlot],
    idx: usize,
    next_count: usize,
) -> String {
    if next_count < slots[idx].min_count {
        return slots[idx].id.clone();
    }
    if let Some((_, s)) = slots
        .iter()
        .enumerate()
        .find(|(i, s)| *i != idx && s.selected_count < s.min_count)
    {
        return s.id.clone();
    }
    if slots[idx].max_count.is_none_or(|m| next_count < m) {
        return slots[idx].id.clone();
    }
    slots
        .iter()
        .enumerate()
        .find(|(i, s)| *i != idx && s.max_count.is_none_or(|m| s.selected_count < m))
        .map_or_else(|| slots[idx].id.clone(), |(_, s)| s.id.clone())
}

fn advance_sketch3d_selector_pick(
    panel: &mut GenericPropertyPanel,
    target_id: &str,
    selected: Vec<String>,
) {
    let Some(slots) = panel.active_spec().map(selector_slots) else {
        return;
    };
    let Some(idx) = slots.iter().position(|s| s.id == target_id) else {
        return;
    };
    let next_count = selected.len();
    drop(panel.edit_field(target_id, PanelValue::Selection(selected)));
    let next_active = next_active_selector_after_pick(&slots, idx, next_count);
    panel.set_active_selector(Some(next_active));
}

fn triad_axis_for_modifiers(mods: ViewportModifiers) -> Sketch3DTriadAxis {
    match (mods.control, mods.alt) {
        (true, true) => Sketch3DTriadAxis::Xy,
        (true, false) => Sketch3DTriadAxis::Z,
        (false, true) => Sketch3DTriadAxis::Y,
        (false, false) => Sketch3DTriadAxis::X,
    }
}
