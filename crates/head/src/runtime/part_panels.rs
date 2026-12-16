// SPDX-License-Identifier: GPL-2.0-only
//! Declarative Part feature/datum panel lifecycle, viewport pick routing, commit handling,
//! and AccessKit semantics on [`DesktopRuntime`] (#4305).

use super::DesktopRuntime;
use oblikovati_command_core::{
    PanelControlSpec, PanelValue, PropertyPanelSpec, SelectorKind, ToolLaunchMode,
};
use oblikovati_gui::{GuiAccessibleWidget, PartPanelKind};
use oblikovati_workspace::{DocumentFiles, OpenDocument};

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
const PART_PANEL_NODE: accesskit::NodeId = accesskit::NodeId(510);
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
const PART_PROMPT_NODE: accesskit::NodeId = accesskit::NodeId(511);

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open a declarative Part feature or datum panel in `GuiFrameEngine` and arm its viewport prompt.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_command_core::ToolLaunchMode;
    /// # use oblikovati_gui::PartPanelKind;
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// rt.open_part_panel(PartPanelKind::Extrude, ToolLaunchMode::Create);
    /// ```
    pub fn open_part_panel(&mut self, kind: PartPanelKind, mode: ToolLaunchMode) {
        let spec = self.resolve_part_panel_spec(kind, mode);
        self.shell.open_part_property_panel(kind, spec);
        self.part_panel.activate(kind);
        self.status_message = kind.viewport_prompt().to_owned();
    }

    fn resolve_part_panel_spec(
        &mut self,
        kind: PartPanelKind,
        mode: ToolLaunchMode,
    ) -> PropertyPanelSpec {
        if let Some(slice_id) = kind.slice_command_id()
            && let Ok(spec) = self.workspace.start_command_in_repl(slice_id, mode)
        {
            return spec;
        }
        let title = match mode {
            ToolLaunchMode::Create => kind.title().to_owned(),
            ToolLaunchMode::Edit { .. } => format!("Edit {}", kind.title()),
        };
        kind.declarative_panel_spec(title)
    }

    /// Commit the active declarative Part panel (`OK` when `!keep_open`, `Apply` when `keep_open`).
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_command_core::ToolLaunchMode;
    /// # use oblikovati_gui::PartPanelKind;
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// rt.open_part_panel(PartPanelKind::Thread, ToolLaunchMode::Create);
    /// assert!(rt.commit_part_panel(false).is_ok());
    /// ```
    pub fn commit_part_panel(&mut self, keep_open: bool) -> Result<String, String> {
        if self.workspace.repl().active_tool().is_some() {
            return self
                .workspace
                .commit_active_tool(keep_open)
                .map_err(|e| e.to_string());
        }
        let Some((kind, _picks)) = self.part_panel.commit(keep_open) else {
            return Err("commit part panel None: expected an active PartPanelKind".into());
        };
        self.finish_sliceless_part_commit(kind, keep_open)
    }

    fn finish_sliceless_part_commit(
        &mut self,
        kind: PartPanelKind,
        keep_open: bool,
    ) -> Result<String, String> {
        if keep_open {
            let fresh = kind.declarative_panel_spec(kind.title().to_owned());
            self.shell.update_property_panel(fresh);
            return Ok(format!("Applied {}", kind.title()));
        }
        self.shell.close_property_panel();
        Ok(format!("Committed {}", kind.title()))
    }

    /// Route a primary viewport click into [`Self::pick_part_viewport_entity`] when a Part panel is active.
    pub(super) fn try_route_part_viewport_click(&mut self, position: [i32; 2]) -> bool {
        if !self.part_panel.is_active() || self.popup_open {
            return false;
        }
        if point_hits_any_widget(&self.accessible_widgets, position) {
            return false;
        }
        let entity_ref = self.resolve_part_viewport_pick_ref();
        self.pick_part_viewport_entity(&entity_ref)
    }

    /// Record a viewport entity pick for the active Part panel, populate active `Selector` controls,
    /// and refresh preview state.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_command_core::ToolLaunchMode;
    /// # use oblikovati_gui::PartPanelKind;
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// rt.open_part_panel(PartPanelKind::Thread, ToolLaunchMode::Create);
    /// assert!(rt.pick_part_viewport_entity("body/0/face/0"));
    /// ```
    pub fn pick_part_viewport_entity(&mut self, entity_ref: &str) -> bool {
        if !self.part_panel.record_pick(entity_ref) {
            return false;
        }
        self.populate_active_part_selector(entity_ref);
        if let Some(kind) = self.part_panel.active_panel() {
            self.status_message = format!("{}: picked {entity_ref}", kind.title());
        }
        let _ = self.sync_display_from_workspace();
        self.part_panel.clear_preview_dirty();
        true
    }

    fn populate_active_part_selector(&mut self, entity_ref: &str) {
        let Some((selector_id, next_items)) = self.next_selector_items(entity_ref) else {
            return;
        };
        let value = PanelValue::Selection(next_items);
        if self.workspace.repl().active_tool().is_some() {
            let _ = self.workspace.edit_active_tool_field(&selector_id, value);
            if let Some(spec) = self.workspace.repl().active_tool().map(|t| t.panel_spec()) {
                self.shell.update_property_panel(spec);
            }
        } else {
            let _ = self
                .shell
                .property_panel_mut()
                .edit_field(&selector_id, value);
        }
        self.advance_unsatisfied_selector();
    }

    fn next_selector_items(&self, entity_ref: &str) -> Option<(String, Vec<String>)> {
        let panel = self.shell.property_panel();
        let spec = panel.active_spec()?;
        let id = panel
            .active_selector()
            .map(str::to_owned)
            .or_else(|| first_unsatisfied_selector(spec))?;
        let count = selector_selected_count(spec, &id).unwrap_or(0) + 1;
        Some((
            id,
            recent_picked_items(self.part_panel.picked_refs(), count, entity_ref),
        ))
    }

    fn advance_unsatisfied_selector(&mut self) {
        let next = self.shell.property_panel().active_spec().and_then(|spec| {
            let cur = self.shell.property_panel().active_selector()?;
            selector_meets_min(spec, cur).then(|| first_unsatisfied_selector(spec))?
        });
        if let Some(next_id) = next {
            self.shell
                .property_panel_mut()
                .set_active_selector(Some(next_id));
        }
    }

    fn resolve_part_viewport_pick_ref(&self) -> String {
        let ordinal = self.part_panel.picked_refs().len();
        let kind = active_selector_kind(self.shell.property_panel());
        let first_sketch_id = self
            .workspace
            .active_document()
            .and_then(OpenDocument::as_part)
            .and_then(|s| {
                s.document()
                    .sketches()
                    .sketches()
                    .first()
                    .map(|sk| sk.id().0)
            });
        default_entity_ref_for_selector(kind, first_sketch_id, ordinal)
    }

    /// Dismiss the active declarative Part feature panel and clear its viewport prompt.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert!(rt.cancel_part_panel().is_none());
    /// ```
    pub fn cancel_part_panel(&mut self) -> Option<PartPanelKind> {
        let _ = self.workspace.escape_command_line();
        self.shell.close_property_panel();
        let dismissed = self.part_panel.cancel();
        self.status_message = "Ready".into();
        dismissed
    }

    /// Return the currently armed declarative Part feature panel kind, if any.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert!(rt.active_part_panel().is_none());
    /// ```
    pub fn active_part_panel(&self) -> Option<PartPanelKind> {
        self.part_panel.active_panel()
    }

    /// Return the live viewport prompt text when a declarative Part feature panel is active.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert!(rt.active_part_prompt().is_none());
    /// ```
    pub fn active_part_prompt(&self) -> Option<&'static str> {
        self.part_panel.active_prompt()
    }

    #[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
    pub(super) fn append_part_accessibility_nodes(
        &self,
        tree: &mut accesskit::TreeUpdate,
        extent: [u32; 2],
    ) {
        let Some(kind) = self.part_panel.active_panel() else {
            return;
        };
        let (dialog, prompt) = build_part_accessibility_pair(kind, extent);
        if let Some((_, root)) = tree.nodes.first_mut() {
            root.push_child(PART_PANEL_NODE);
        }
        tree.nodes.push((PART_PANEL_NODE, dialog));
        tree.nodes.push((PART_PROMPT_NODE, prompt));
    }
}

fn point_hits_any_widget(widgets: &[GuiAccessibleWidget], pos: [i32; 2]) -> bool {
    let (px, py) = (pos[0] as f32, pos[1] as f32);
    widgets.iter().any(|w| {
        let [x0, y0, x1, y1] = w.bounds;
        px >= x0 && px <= x1 && py >= y0 && py <= y1
    })
}

fn active_selector_kind(panel: &oblikovati_gui::GenericPropertyPanel) -> SelectorKind {
    let Some(spec) = panel.active_spec() else {
        return SelectorKind::AnyEntity;
    };
    let target = panel.active_selector();
    spec.sections
        .iter()
        .flat_map(|s| &s.controls)
        .find_map(|c| match c {
            PanelControlSpec::Selector { id, kind, .. } if target.is_none_or(|t| t == id) => {
                Some(*kind)
            }
            _ => None,
        })
        .unwrap_or(SelectorKind::AnyEntity)
}

const AXIS_REFS: [&str; 3] = ["origin/axis/z", "origin/axis/y", "origin/axis/x"];
const PLANE_REFS: [&str; 3] = ["origin/plane/xy", "origin/plane/xz", "origin/plane/yz"];

fn default_entity_ref_for_selector(
    kind: SelectorKind,
    first_sketch_id: Option<u64>,
    ordinal: usize,
) -> String {
    match kind {
        SelectorKind::Profile | SelectorKind::SketchEntity => {
            sketch_pick_ref(first_sketch_id, ordinal)
        }
        SelectorKind::Face => format!("body/0/face/{ordinal}"),
        SelectorKind::Edge => format!("body/0/edge/{ordinal}"),
        SelectorKind::Vertex => format!("body/0/vertex/{ordinal}"),
        SelectorKind::Axis => AXIS_REFS[ordinal % 3].into(),
        SelectorKind::WorkPlane => PLANE_REFS[ordinal % 3].into(),
        SelectorKind::Body | SelectorKind::AnyEntity => format!("body/{ordinal}"),
    }
}

fn sketch_pick_ref(first_sketch_id: Option<u64>, ordinal: usize) -> String {
    match first_sketch_id {
        Some(sk) if ordinal == 0 => format!("sketch:{sk}"),
        Some(sk) => format!("sketch:{sk}/entity/{ordinal}"),
        None => format!("sketch:1/entity/{ordinal}"),
    }
}

fn selector_selected_count(spec: &PropertyPanelSpec, target_id: &str) -> Option<usize> {
    spec.sections
        .iter()
        .flat_map(|s| &s.controls)
        .find_map(|c| match c {
            PanelControlSpec::Selector {
                id, selected_count, ..
            } if id == target_id => Some(*selected_count),
            _ => None,
        })
}

fn recent_picked_items(picked: &[String], count: usize, fallback: &str) -> Vec<String> {
    let start = picked.len().saturating_sub(count);
    let items = picked[start..].to_vec();
    if items.is_empty() {
        vec![fallback.to_owned()]
    } else {
        items
    }
}

fn selector_meets_min(spec: &PropertyPanelSpec, target_id: &str) -> bool {
    spec.sections.iter().flat_map(|s| &s.controls).any(|c| {
        matches!(
            c,
            PanelControlSpec::Selector { id, min_count, selected_count, .. }
                if id == target_id && *selected_count >= (*min_count).max(1)
        )
    })
}

fn first_unsatisfied_selector(spec: &PropertyPanelSpec) -> Option<String> {
    spec.sections
        .iter()
        .flat_map(|s| &s.controls)
        .find_map(|c| match c {
            PanelControlSpec::Selector {
                id,
                min_count,
                selected_count,
                ..
            } if *selected_count < *min_count => Some(id.clone()),
            _ => None,
        })
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
fn build_part_accessibility_pair(
    kind: PartPanelKind,
    extent: [u32; 2],
) -> (accesskit::Node, accesskit::Node) {
    let mut dialog = accesskit::Node::new(accesskit::Role::Dialog);
    dialog.set_label(kind.title());
    dialog.set_bounds(accesskit::Rect::new(
        0.0,
        32.0,
        320.0_f64.min(f64::from(extent[0].max(1))),
        f64::from(extent[1].max(64)),
    ));
    dialog.push_child(PART_PROMPT_NODE);
    let mut prompt = accesskit::Node::new(accesskit::Role::Label);
    prompt.set_value(kind.viewport_prompt());
    prompt.set_bounds(accesskit::Rect::new(8.0, 40.0, 312.0, 64.0));
    (dialog, prompt)
}
