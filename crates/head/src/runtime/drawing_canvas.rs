// SPDX-License-Identifier: GPL-2.0-only
//! Drawing panel lifecycle, sheet-canvas pick routing, and AccessKit panel semantics on
//! [`DesktopRuntime`] (#4301).

use super::DesktopRuntime;
use oblikovati_api::types::{
    DRAWING_VIEW_AUXILIARY, DRAWING_VIEW_BASE, DRAWING_VIEW_BREAK, DRAWING_VIEW_BREAKOUT,
    DRAWING_VIEW_DETAIL, DRAWING_VIEW_OVERLAY, DRAWING_VIEW_PROJECTED, DRAWING_VIEW_SECTION,
    DRAWING_VIEW_SLICE, DrawingViewType,
};
use oblikovati_command_core::{PropertyPanelSpec, ToolLaunchMode};
use oblikovati_drawing::DrawingDocument;
use oblikovati_foundation::FeatureId;
use oblikovati_gui::{
    DrawingCanvasAction, DrawingPanelKind, DrawingViewHitBox, GuiDrawingDimensionAction,
    GuiDrawingSheetAction, GuiShellAction,
};
use oblikovati_workspace::{DocumentFiles, OpenDocument};
use std::time::{Duration, Instant};

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
const DRAWING_PANEL_NODE: accesskit::NodeId = accesskit::NodeId(500);
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
const DRAWING_PROMPT_NODE: accesskit::NodeId = accesskit::NodeId(501);
const DOUBLE_CLICK_WINDOW: Duration = Duration::from_millis(400);
const DOUBLE_CLICK_RADIUS_PX: i32 = 5;

/// Typed location and declarative panel target for an existing drawing view on a sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawingViewEditTarget {
    /// Zero-based sheet index containing the view.
    pub sheet_index: usize,
    /// Zero-based view index within that sheet.
    pub view_index: usize,
    /// Declarative drawing panel corresponding to the view type.
    pub panel_kind: DrawingPanelKind,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open a declarative Drawing panel in the canonical `GuiFrameEngine` and arm canvas picks.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_command_core::ToolLaunchMode;
    /// # use oblikovati_gui::DrawingPanelKind;
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// rt.open_drawing_panel(DrawingPanelKind::BaseView, ToolLaunchMode::Create);
    /// ```
    pub fn open_drawing_panel(&mut self, kind: DrawingPanelKind, mode: ToolLaunchMode) {
        self.dismiss_all_domain_panels(true);
        let spec = self.resolve_drawing_panel_spec(kind, mode);
        self.shell.open_property_panel(spec);
        self.drawing_canvas.activate(kind);
        self.status_message = kind.canvas_prompt().to_owned();
    }

    fn resolve_drawing_panel_spec(
        &mut self,
        kind: DrawingPanelKind,
        mode: ToolLaunchMode,
    ) -> PropertyPanelSpec {
        // Obtain the panel spec from the registered `oblikovati-drawing` vertical slice via `Workspace`.
        if let Ok(spec) = self
            .workspace
            .start_command_in_repl(kind.command_id(), mode)
            && !spec.sections.is_empty()
        {
            return spec;
        }
        kind.default_panel_spec(mode)
    }

    /// Replace the active sheet's view hitboxes for drawing canvas selection and double-click edit.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// rt.set_drawing_view_hitboxes(Vec::new());
    /// ```
    pub fn set_drawing_view_hitboxes(&mut self, hitboxes: Vec<DrawingViewHitBox>) {
        self.drawing_canvas.set_view_hitboxes(hitboxes);
    }

    /// Open the property panel matching the actual drawing view kind for `view_name`.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// let _res = rt.edit_drawing_view("Front");
    /// ```
    pub fn edit_drawing_view(&mut self, view_name: &str) -> Result<DrawingViewEditTarget, String> {
        let (target, target_id) = {
            let doc = active_drawing_document(&self.workspace)?;
            let target = resolve_view_edit_target(doc, view_name)?;
            let target_id = sequential_view_feature_id(doc, target, view_name)?;
            (target, target_id)
        };
        self.open_drawing_panel(target.panel_kind, ToolLaunchMode::Edit { target_id });
        self.status_message = format!("Editing drawing view {view_name}");
        Ok(target)
    }

    pub(super) fn edit_drawing_view_by_feature_id(
        &mut self,
        feature_id: FeatureId,
    ) -> Result<bool, String> {
        let Some(doc) = self
            .workspace
            .active_document()
            .and_then(OpenDocument::as_drawing)
            .map(|s| s.document())
        else {
            return Ok(false);
        };
        let Some(view_name) = find_view_name_by_ordinal(doc, feature_id.raw()) else {
            return Ok(false);
        };
        let _ = self.edit_drawing_view(&view_name)?;
        Ok(true)
    }

    pub(super) fn try_route_drawing_viewport_click(&mut self, position: [i32; 2]) -> bool {
        if self.frame.popup_open || active_drawing_document(&self.workspace).is_err() {
            return false;
        }
        let double_click = self.record_drawing_click(position);
        let sheet = [f64::from(position[0]), f64::from(position[1])];
        self.handle_drawing_canvas_click(sheet, double_click)
            .is_some()
    }

    fn record_drawing_click(&mut self, position: [i32; 2]) -> bool {
        let now = Instant::now();
        let double = self.frame.last_drawing_click.is_some_and(|(prev, ts)| {
            now.saturating_duration_since(ts) <= DOUBLE_CLICK_WINDOW
                && (prev[0] - position[0]).abs() <= DOUBLE_CLICK_RADIUS_PX
                && (prev[1] - position[1]).abs() <= DOUBLE_CLICK_RADIUS_PX
        });
        self.frame.last_drawing_click = (!double).then_some((position, now));
        double
    }

    /// Route one sheet-space click or double-click through [`oblikovati_gui::DrawingCanvasInteraction`].
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// let _action = rt.handle_drawing_canvas_click([100.0, 100.0], false);
    /// ```
    pub fn handle_drawing_canvas_click(
        &mut self,
        sheet_mm: [f64; 2],
        double_click: bool,
    ) -> Option<DrawingCanvasAction> {
        let action = self.drawing_canvas.handle_click(sheet_mm, double_click)?;
        if let DrawingCanvasAction::EditView { ref view_name } = action
            && let Err(err) = self.edit_drawing_view(view_name)
        {
            self.status_message = err;
            return None;
        }
        Some(action)
    }

    /// Dismiss the active declarative Drawing panel and clear transient canvas picks.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// let _action = rt.cancel_drawing_panel();
    /// ```
    pub fn cancel_drawing_panel(&mut self) -> DrawingCanvasAction {
        let _ = self.workspace.escape_command_line();
        self.shell.close_property_panel();
        let action = self.drawing_canvas.cancel();
        self.status_message = "Ready".into();
        action
    }

    /// Return the currently armed declarative Drawing panel kind, if any.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert!(rt.active_drawing_panel().is_none());
    /// ```
    pub fn active_drawing_panel(&self) -> Option<DrawingPanelKind> {
        self.drawing_canvas.active_panel()
    }

    /// Return the live drawing canvas prompt text, if a drawing panel is active.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert!(rt.active_drawing_prompt().is_none());
    /// ```
    pub fn active_drawing_prompt(&self) -> Option<&'static str> {
        self.drawing_canvas.active_prompt()
    }

    #[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
    pub(super) fn append_drawing_accessibility_nodes(
        &self,
        tree: &mut accesskit::TreeUpdate,
        extent: [u32; 2],
    ) {
        let Some(kind) = self.drawing_canvas.active_panel() else {
            return;
        };
        let (dialog, prompt) = build_drawing_accessibility_pair(kind, extent);
        if let Some((_, root)) = tree.nodes.first_mut() {
            root.push_child(DRAWING_PANEL_NODE);
        }
        tree.nodes.push((DRAWING_PANEL_NODE, dialog));
        tree.nodes.push((DRAWING_PROMPT_NODE, prompt));
    }
}

fn active_drawing_document<F: DocumentFiles>(
    workspace: &oblikovati_workspace::Workspace<F>,
) -> Result<&DrawingDocument, String> {
    workspace
        .active_document()
        .and_then(OpenDocument::as_drawing)
        .map(|session| session.document())
        .ok_or_else(|| "edit drawing view: expected an active Drawing document".to_owned())
}

fn find_view_name_by_ordinal(doc: &DrawingDocument, ordinal: u64) -> Option<String> {
    let target_idx = usize::try_from(ordinal.checked_sub(1)?).ok()?;
    doc.sheets()
        .iter()
        .flat_map(|sheet| sheet.views.iter())
        .nth(target_idx)
        .map(|view| view.name.clone())
}

fn resolve_view_edit_target(
    doc: &DrawingDocument,
    view_name: &str,
) -> Result<DrawingViewEditTarget, String> {
    let found = find_named_view(doc, view_name).ok_or_else(|| {
        format!("edit drawing view {view_name:?}: expected an existing view on the active drawing")
    })?;
    Ok(DrawingViewEditTarget {
        sheet_index: found.0,
        view_index: found.1,
        panel_kind: panel_kind_for_view_type(found.2)?,
    })
}

fn find_named_view(
    doc: &DrawingDocument,
    view_name: &str,
) -> Option<(usize, usize, DrawingViewType)> {
    doc.sheets()
        .iter()
        .enumerate()
        .find_map(|(sheet_idx, sheet)| {
            let (view_idx, view) = sheet
                .views
                .iter()
                .enumerate()
                .find(|(_, v)| v.name == view_name)?;
            Some((sheet_idx, view_idx, view.kind))
        })
}

fn sequential_view_feature_id(
    doc: &DrawingDocument,
    target: DrawingViewEditTarget,
    view_name: &str,
) -> Result<FeatureId, String> {
    let prior_views: usize = doc
        .sheets()
        .iter()
        .take(target.sheet_index)
        .map(|sheet| sheet.views.len())
        .sum();
    let ordinal = u64::try_from(prior_views + target.view_index + 1)
        .map_err(|err| format!("edit drawing view {view_name:?}: view ordinal overflow: {err}"))?;
    FeatureId::new(ordinal).map_err(|err| {
        format!("edit drawing view {view_name:?}: invalid feature id {ordinal}: {err}")
    })
}

fn panel_kind_for_view_type(kind: DrawingViewType) -> Result<DrawingPanelKind, String> {
    match kind {
        DRAWING_VIEW_BASE => Ok(DrawingPanelKind::BaseView),
        DRAWING_VIEW_PROJECTED => Ok(DrawingPanelKind::ProjectedView),
        DRAWING_VIEW_SECTION => Ok(DrawingPanelKind::SectionView),
        DRAWING_VIEW_DETAIL => Ok(DrawingPanelKind::DetailView),
        DRAWING_VIEW_AUXILIARY => Ok(DrawingPanelKind::AuxiliaryView),
        DRAWING_VIEW_BREAK => Ok(DrawingPanelKind::BreakView),
        DRAWING_VIEW_BREAKOUT => Ok(DrawingPanelKind::BreakOutView),
        DRAWING_VIEW_SLICE => Ok(DrawingPanelKind::SliceView),
        DRAWING_VIEW_OVERLAY => Ok(DrawingPanelKind::OverlayView),
        other => Err(format!(
            "edit drawing view: unsupported drawing view type {other:?}"
        )),
    }
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
fn build_drawing_accessibility_pair(
    kind: DrawingPanelKind,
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
    dialog.push_child(DRAWING_PROMPT_NODE);
    let mut prompt = accesskit::Node::new(accesskit::Role::Label);
    prompt.set_value(kind.canvas_prompt());
    prompt.set_bounds(accesskit::Rect::new(8.0, 40.0, 312.0, 64.0));
    (dialog, prompt)
}

/// Map a GUI shell action that *creates* a drawing entity to the declarative panel that
/// authors it. Navigation, edit, and delete actions return `None` so they keep their
/// direct-dispatch behaviour instead of opening a Create-mode panel (#4301).
pub(crate) fn drawing_panel_from_shell_action(action: &GuiShellAction) -> Option<DrawingPanelKind> {
    match action {
        GuiShellAction::DrawingSheet(sheet) => sheet_create_panel_kind(sheet),
        GuiShellAction::DrawingDimension(dim) => annotation_create_panel_kind(dim),
        _ => view_create_panel_kind(action),
    }
}

fn view_create_panel_kind(action: &GuiShellAction) -> Option<DrawingPanelKind> {
    match action {
        GuiShellAction::CreateDrawingBaseView(_) => Some(DrawingPanelKind::BaseView),
        GuiShellAction::CreateDrawingProjectedViews(_) => Some(DrawingPanelKind::ProjectedView),
        GuiShellAction::CreateDrawingAuxiliaryView(_) => Some(DrawingPanelKind::AuxiliaryView),
        GuiShellAction::CreateDrawingDetailView(_) => Some(DrawingPanelKind::DetailView),
        GuiShellAction::DrawingSection(_) => Some(DrawingPanelKind::SectionView),
        GuiShellAction::DrawingBreak(_) => Some(DrawingPanelKind::BreakView),
        GuiShellAction::DrawingBreakOut(_) => Some(DrawingPanelKind::BreakOutView),
        GuiShellAction::DrawingSlice(_) => Some(DrawingPanelKind::SliceView),
        GuiShellAction::DrawingOverlay(_) => Some(DrawingPanelKind::OverlayView),
        _ => None,
    }
}

fn sheet_create_panel_kind(action: &GuiDrawingSheetAction) -> Option<DrawingPanelKind> {
    matches!(action, GuiDrawingSheetAction::NewSheet { .. }).then_some(DrawingPanelKind::Sheet)
}

fn annotation_create_panel_kind(action: &GuiDrawingDimensionAction) -> Option<DrawingPanelKind> {
    match action {
        GuiDrawingDimensionAction::Create { .. } => Some(DrawingPanelKind::Dimension),
        GuiDrawingDimensionAction::CreateGeneralTable { .. } => Some(DrawingPanelKind::Table),
        _ => None,
    }
}
