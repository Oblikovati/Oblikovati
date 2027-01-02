// SPDX-License-Identifier: GPL-2.0-only
//! Declarative 3D Sketch tool panel lifecycle, viewport pick routing, triad drag, and OK/Apply
//! commit execution on [`DesktopRuntime`] (#4303).

#[path = "sketch3d_panels_dynamic.rs"]
pub(super) mod dynamic;
#[path = "sketch3d_panels_routing.rs"]
pub(super) mod routing;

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
        self.activate_sketch3d_panel(kind, mode, true);
    }

    pub(super) fn open_sketch3d_panel_from_command(&mut self, kind: Sketch3DPanelKind) {
        let mode = ToolLaunchMode::Create;
        let started = self
            .workspace
            .start_command_in_repl(kind.command_id(), mode)
            .is_ok();
        self.activate_sketch3d_panel(kind, mode, !started);
    }

    pub(super) fn open_sketch3d_panel_preserving_repl(
        &mut self,
        kind: Sketch3DPanelKind,
        mode: ToolLaunchMode,
    ) {
        self.activate_sketch3d_panel(kind, mode, false);
    }

    fn activate_sketch3d_panel(
        &mut self,
        kind: Sketch3DPanelKind,
        mode: ToolLaunchMode,
        escape_repl: bool,
    ) {
        // The window opens a docked panel for each tool of the command line, thus 3D Transform
        // does not keep its tool there.
        let escape_repl = escape_repl || kind == Sketch3DPanelKind::Transform;
        self.dismiss_all_domain_panels(escape_repl);
        self.show_sketch3d_controls(kind, mode);
        self.sketch3d_panels.activate(kind);
        self.reset_guide_plane();
        self.frame.sketch3d_selector_explicit = false;
        self.frame.spatial_tools.includes_by_click = false;
        self.status_message = kind.prompt().to_owned();
        self.workspace.set_status_text(&self.status_message);
        self.seed_silhouette_body(kind);
        self.maybe_focus_point_dynamic_x(kind);
    }

    pub(super) fn apply_sketch3d_field_edit(&mut self, field_id: &str, value: PanelValue) -> bool {
        let Some(kind) = self.sketch3d_panels.active_panel() else {
            return false;
        };
        if self.edit_spatial_transform(field_id, &value)
            || self.try_handle_sketch3d_button_edit(kind, field_id)
        {
            return true;
        }
        if !self.set_shown_sketch3d_field(field_id, &value) {
            return true;
        }
        self.sync_sketch3d_selection_field(field_id, &value);
        let text = panel_value_string(&value);
        self.sketch3d_panels.set_field(field_id, text.clone());
        self.update_sketch3d_field_status(kind, field_id, &text);
        self.forward_sketch3d_field_to_repl(kind, field_id, value);
        true
    }

    fn update_sketch3d_field_status(&mut self, kind: Sketch3DPanelKind, field: &str, text: &str) {
        if kind == Sketch3DPanelKind::EquationCurve {
            self.follow_equation_system(field, text);
        }
        self.sync_project_to_surface_direction_enabled(kind, field, text);
        self.sync_helical_curve_fields(kind, field, text);
        if kind == Sketch3DPanelKind::Dimension && matches!(field, "entities" | "driven") {
            self.sync_spatial_dimension_panel(field == "entities");
        }
        self.maybe_lock_dynamic_field(kind, field, text);
        self.status_message = match kind {
            Sketch3DPanelKind::Mirror => self.spatial_mirror_prompt().into(),
            Sketch3DPanelKind::EquationCurve | Sketch3DPanelKind::Dimension => kind.prompt().into(),
            _ => format!("{}: updated {field}", kind.title()),
        };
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
        let target = self
            .pick_sketch3d_selector_target(explicit)
            .map(|s| (s.id, s.max_count));
        let action = self.dispatch_sketch3d_pick(target.as_ref(), entity, point)?;
        let target_id = target.map(|(id, _)| id);
        self.after_sketch3d_pick(&action, target_id.as_deref(), entity);
        Some((action, target_id))
    }

    fn dispatch_sketch3d_pick(
        &mut self,
        target: Option<&(String, Option<usize>)>,
        entity: &str,
        point: [f64; 3],
    ) -> Option<Sketch3DViewportAction> {
        match target {
            Some((id, max)) => self
                .sketch3d_panels
                .handle_selector_pick(id, entity, point, *max),
            None => self.sketch3d_panels.handle_viewport_pick(entity, point),
        }
    }

    fn pick_sketch3d_selector_target(&self, explicit: bool) -> Option<SelectorSlot> {
        // Mirror takes many curves, thus only the user leaves a field of its palette.
        let explicit = explicit || self.is_spatial_mirror();
        let panel = self.shell.property_panel();
        let slots = selector_slots(panel.active_spec()?);
        let idx = pick_target_selector(&slots, panel.active_selector(), explicit)?;
        slots.into_iter().nth(idx)
    }

    /// The selector that the next click fills.
    pub(super) fn active_sketch3d_selector(&self) -> Option<SelectorSlot> {
        self.pick_sketch3d_selector_target(self.frame.sketch3d_selector_explicit)
    }

    pub(in crate::runtime) fn sync_sketch3d_pick_panel(
        &mut self,
        kind: Sketch3DPanelKind,
        target: Option<&str>,
        n: usize,
    ) {
        let selected = self.selected_sketch3d_names(target);
        let panel = self.shell.property_panel_mut();
        panel.clear_diagnostics();
        if let Some(id) = target {
            advance_sketch3d_selector_pick(panel, (kind, id), selected);
        }
        if kind == Sketch3DPanelKind::Dimension {
            self.sync_spatial_dimension_panel(true);
        }
        self.maybe_attach_line_dynamic_fields(kind, n);
        self.status_message = self.sketch3d_panel_status_after_pick(kind, n);
        self.workspace.set_status_text(&self.status_message);
    }

    fn selected_sketch3d_names(&self, target_id: Option<&str>) -> Vec<String> {
        target_id
            .map(|id| {
                self.sketch3d_panels
                    .selector_picks(id)
                    .iter()
                    .map(|(_, e)| e.clone())
                    .collect()
            })
            .unwrap_or_default()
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
        if !keep_open && self.end_include_geometry(kind) {
            return None;
        }
        let by_selector = self.sketch3d_panels.all_selector_picks().clone();
        let triad_delta = self.current_sketch3d_triad_delta();
        let bundled = Sketch3DPicks::new(&by_selector);
        let stay_open = self.stays_open(kind, keep_open, &bundled);
        let msg = match self.commit_sketch3d_panel_via_wire(kind, &bundled, triad_delta) {
            Ok(msg) => msg,
            Err(err) => {
                self.on_sketch3d_commit_err(kind, &err);
                return None;
            }
        };
        let action = self.sketch3d_panels.commit(stay_open)?;
        self.finish_sketch3d_commit_ok(kind, msg, stay_open);
        Some(action)
    }

    fn stays_open(&self, kind: Sketch3DPanelKind, asked: bool, picks: &Sketch3DPicks<'_>) -> bool {
        (asked && kind != Sketch3DPanelKind::Transform) || self.is_typed_dynamic_commit(kind, picks)
    }

    fn finish_sketch3d_commit_ok(&mut self, kind: Sketch3DPanelKind, msg: String, keep_open: bool) {
        if keep_open {
            self.reset_sketch3d_panel_selectors();
            self.reset_dynamic_fields(kind);
            if dynamic::is_continuous_sketch3d_tool(kind) {
                let _ = self
                    .workspace
                    .start_command_in_repl(kind.command_id(), ToolLaunchMode::Create);
            }
        } else {
            self.frame.sketch3d_selector_explicit = false;
            self.shell.close_property_panel();
            self.escape_active_sketch3d_repl_tool();
        }
        if let Err(err) = self.sync_display_from_workspace() {
            self.status_message = err;
            return;
        }
        self.status_message = routing::sketch3d_commit_status(kind, msg, keep_open);
    }

    pub(in crate::runtime) fn reset_sketch3d_panel_selectors(&mut self) {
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
        self.sync_spatial_dimension_panel(false);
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
        if self.shell.property_panel_mut().take_active_table_cell() {
            return true;
        }
        let active = self.sketch3d_panels.active_panel();
        let had_geom = self.frame.spatial_tools.includes_by_click;
        if !self.sketch3d_panels.cancel() {
            return false;
        }
        self.frame.sketch3d_selector_explicit = false;
        self.shell.close_property_panel();
        self.escape_active_sketch3d_repl_tool();
        self.status_message = "Ready".into();
        self.finish_cancel_pick_cue(active, had_geom);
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
        let kind = Sketch3DPanelKind::from_command_id(trimmed).or_else(|| {
            let desc = catalog.resolve_id_or_alias(trimmed)?;
            Sketch3DPanelKind::from_command_id(&desc.id)
        })?;
        let desc = catalog.resolve_id_or_alias(kind.command_id())?;
        desc.is_enabled_for(&catalog.catalog_state())
            .then_some(kind)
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
    if let Some(id) = find_other_selector(slots, idx, |s| s.selected_count < s.min_count) {
        return id;
    }
    if slots[idx].max_count.is_none_or(|m| next_count < m) {
        return slots[idx].id.clone();
    }
    find_other_selector(slots, idx, |s| {
        s.max_count.is_none_or(|m| s.selected_count < m)
    })
    .unwrap_or_else(|| slots[idx].id.clone())
}

fn find_other_selector(
    slots: &[SelectorSlot],
    idx: usize,
    pred: fn(&SelectorSlot) -> bool,
) -> Option<String> {
    slots
        .iter()
        .enumerate()
        .find(|(i, s)| *i != idx && pred(s))
        .map(|(_, s)| s.id.clone())
}

fn advance_sketch3d_selector_pick(
    panel: &mut GenericPropertyPanel,
    (kind, target_id): (Sketch3DPanelKind, &str),
    selected: Vec<String>,
) {
    let slots = panel.active_spec().map(selector_slots).unwrap_or_default();
    let Some(idx) = slots.iter().position(|s| s.id == target_id) else {
        return;
    };
    let next_count = selected.len();
    drop(panel.edit_field(target_id, PanelValue::Selection(selected)));
    let next_active = match kind {
        Sketch3DPanelKind::Mirror => target_id.to_owned(),
        _ => next_active_selector_after_pick(&slots, idx, next_count),
    };
    panel.set_active_selector(Some(next_active));
}
