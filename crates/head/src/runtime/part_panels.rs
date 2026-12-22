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
        self.dismiss_all_domain_panels(true);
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
    /// A panel without an active `FeatureSlice` tool (the 12 slice-less kinds such as Thread)
    /// is refused and stays open, because nothing could build its feature.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_command_core::ToolLaunchMode;
    /// # use oblikovati_gui::PartPanelKind;
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// rt.open_part_panel(PartPanelKind::Thread, ToolLaunchMode::Create);
    /// assert!(rt.commit_part_panel(false).unwrap_err().contains("no FeatureSlice"));
    /// assert_eq!(rt.active_part_panel(), Some(PartPanelKind::Thread));
    /// ```
    pub fn commit_part_panel(&mut self, keep_open: bool) -> Result<String, String> {
        if self.workspace.repl().active_tool().is_some() {
            let msg = self
                .workspace
                .commit_active_tool(keep_open)
                .map_err(|e| e.to_string())?;
            self.clear_active_sketch_for_part_feature();
            return Ok(msg);
        }
        let Some(kind) = self.part_panel.active_panel() else {
            return Err(
                "commit part panel: no active PartPanelKind; expected an open Part panel".into(),
            );
        };
        Err(sliceless_commit_refusal(kind))
    }

    /// Route a primary viewport click into [`Self::pick_part_viewport_entity`] when a Part panel is active.
    pub(super) fn try_route_part_viewport_click(&mut self, position: [i32; 2]) -> bool {
        if !self.part_panel.is_active() || self.frame.popup_open {
            return false;
        }
        if point_hits_any_widget(&self.frame.accessible_widgets, position) {
            return false;
        }
        let Some(entity_ref) = self.resolve_part_viewport_pick_ref() else {
            self.status_message = no_pick_target_message(self.part_panel.active_panel());
            return false;
        };
        self.pick_part_viewport_entity(&entity_ref)
    }

    /// Record a viewport entity pick for the active Part panel and populate active `Selector` controls.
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
        if let Some(kind) = self.part_panel.active_panel() {
            self.status_message = format!("{}: picked {entity_ref}", kind.title());
        }
        self.populate_active_part_selector(entity_ref);
        true
    }

    fn populate_active_part_selector(&mut self, entity_ref: &str) {
        let Some((selector_id, next_items)) = self.next_selector_items(entity_ref) else {
            return;
        };
        let value = PanelValue::Selection(next_items);
        if self.workspace.repl().active_tool().is_some() {
            self.edit_tool_selector(&selector_id, value);
        } else if self
            .shell
            .property_panel_mut()
            .edit_field(&selector_id, value)
            .is_none()
        {
            self.status_message =
                format!("selector {selector_id:?} rejected the pick; expected a Selector control");
        }
        self.advance_unsatisfied_selector();
    }

    fn edit_tool_selector(&mut self, selector_id: &str, value: PanelValue) {
        let res = self.workspace.edit_active_tool_field(selector_id, value);
        if let Some(spec) = self.workspace.repl().active_tool().map(|t| t.panel_spec()) {
            self.shell.update_property_panel(spec);
        }
        if !res.error.is_empty() {
            self.record_field_edit_feedback(res.error, String::new());
        }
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

    /// `None` when no Part document is active, or the active selector has no existing entity
    /// to pick from: a reference to an entity that does not exist must never reach the panel.
    fn resolve_part_viewport_pick_ref(&mut self) -> Option<String> {
        let (first_sketch_id, work_plane_ids) = self.part_pick_ids()?;
        let has_bodies = self
            .workspace
            .active_display_snapshot()
            .ok()
            .flatten()
            .is_some_and(|snap| !snap.faces.is_empty());
        let ordinal = self.part_panel.picked_refs().len();
        let kind = active_selector_kind(self.shell.property_panel());
        let ctx = PickContext {
            first_sketch_id,
            work_plane_ids: &work_plane_ids,
            has_bodies,
        };
        default_entity_ref_for_selector(kind, &ctx, ordinal)
    }

    fn part_pick_ids(&self) -> Option<(Option<u64>, Vec<u64>)> {
        let doc = self
            .workspace
            .active_document()
            .and_then(OpenDocument::as_part)?
            .document();
        let first_sketch_id = doc.sketches().sketches().first().map(|sk| sk.id().0);
        let work_plane_ids = doc
            .features()
            .features()
            .iter()
            .filter(|f| !f.suppressed() && f.definition().kind() == "work-plane")
            .map(|f| f.id().0)
            .collect();
        Some((first_sketch_id, work_plane_ids))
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

pub(super) fn point_hits_any_widget(widgets: &[GuiAccessibleWidget], pos: [i32; 2]) -> bool {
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
const ORIGIN_PLANE_REFS: [&str; 3] = ["origin/plane/xy", "origin/plane/xz", "origin/plane/yz"];

pub(super) struct PickContext<'a> {
    pub(super) first_sketch_id: Option<u64>,
    pub(super) work_plane_ids: &'a [u64],
    pub(super) has_bodies: bool,
}

pub(super) fn default_entity_ref_for_selector(
    kind: SelectorKind,
    ctx: &PickContext<'_>,
    ordinal: usize,
) -> Option<String> {
    match kind {
        SelectorKind::Profile | SelectorKind::SketchEntity => {
            Some(sketch_pick_ref(ctx.first_sketch_id?, ordinal))
        }
        SelectorKind::Face => ctx.has_bodies.then(|| format!("body/0/face/{ordinal}")),
        SelectorKind::Edge => ctx.has_bodies.then(|| format!("body/0/edge/{ordinal}")),
        SelectorKind::Vertex => ctx.has_bodies.then(|| format!("body/0/vertex/{ordinal}")),
        SelectorKind::Axis => Some(AXIS_REFS[ordinal % AXIS_REFS.len()].into()),
        SelectorKind::WorkPlane => Some(work_plane_pick_ref(ctx.work_plane_ids, ordinal)),
        SelectorKind::Body | SelectorKind::AnyEntity => {
            ctx.has_bodies.then(|| format!("body/{ordinal}"))
        }
    }
}

fn work_plane_pick_ref(work_plane_ids: &[u64], ordinal: usize) -> String {
    let total = ORIGIN_PLANE_REFS.len() + work_plane_ids.len();
    let idx = ordinal % total;
    if idx < ORIGIN_PLANE_REFS.len() {
        return ORIGIN_PLANE_REFS[idx].into();
    }
    format!("plane/{}", work_plane_ids[idx - ORIGIN_PLANE_REFS.len()])
}

fn sketch_pick_ref(sketch_id: u64, ordinal: usize) -> String {
    if ordinal == 0 {
        format!("sketch:{sketch_id}")
    } else {
        format!("sketch:{sketch_id}/entity/{ordinal}")
    }
}

/// The 12 slice-less Part panels have no `FeatureSlice` yet (#4305 review); a commit would
/// change nothing, so it is refused instead of reported as a success.
fn sliceless_commit_refusal(kind: PartPanelKind) -> String {
    format!(
        "{} cannot be committed: PartPanelKind::{kind:?} has no FeatureSlice yet, so the Part was not changed",
        kind.title()
    )
}

fn no_pick_target_message(kind: Option<PartPanelKind>) -> String {
    let title = kind.map_or("Part panel", PartPanelKind::title);
    format!(
        "{title}: pick ignored; expected an open Part document with a sketch for sketch selectors"
    )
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
