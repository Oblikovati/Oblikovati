// SPDX-License-Identifier: GPL-2.0-only
use crate::application::ribbon_display::{RibbonDisplay, RibbonPlacement};
use crate::{GuiAuthoringContext, GuiCommandState};
use oblikovati_api::types::{
    ASSEMBLY_RIBBON, DOCUMENT_ASSEMBLY, DOCUMENT_DRAWING, DOCUMENT_PART, DOCUMENT_PRESENTATION,
    DRAWING_RIBBON, PART_RIBBON, PRESENTATION_RIBBON, RibbonKey, SUB_TYPE_SHEET_METAL_PART,
    UNKNOWN_DOCUMENT_RIBBON, ZERO_DOC_RIBBON,
};
#[path = "ribbon_reset.rs"]
mod reset;
#[path = "ribbon_team_web.rs"]
pub(crate) mod team_web;

impl DocumentRibbon {
    pub(crate) fn customization_panel(
        &mut self,
        ui: &imgui::Ui,
        commands: &GuiCommandState,
        actions: &mut Vec<crate::GuiShellAction>,
        (quick_access, workspace): (
            &crate::application::quick_access_toolbar::QuickAccessToolbar,
            &crate::application::workspace_layout::WorkspaceLayout,
        ),
        retain_empty_panels: bool,
    ) {
        let export = crate::application::ribbon_customization::interface_export::InterfaceExport {
            ribbon: &self.display,
            quick_access,
            marking_menu_enabled: workspace.marking_menu_enabled,
            mini_toolbar_visible: workspace.selection_toolbar_visible,
        };
        self.customization
            .panel(ui, commands, actions, retain_empty_panels, export);
    }

    pub(crate) fn draw_aux_docks(
        &mut self,
        ui: &imgui::Ui,
        request: &crate::GuiFrameRequest,
        (top_y, viewport_area): (
            f32,
            Option<crate::application::document_creation::workspaces::WorkspaceArea>,
        ),
        actions: &mut Vec<crate::GuiShellAction>,
    ) {
        let _ = (request, top_y, viewport_area);
        self.team_web.draw(ui, actions);
    }

    pub(crate) fn apply_context_actions(&mut self, tab: RibbonTab) {
        if let Some((owner, panel)) = self.display.take_context_relocated() {
            self.panels.close_additional(owner, panel);
        }
        if self.display.take_context_expansion_close() {
            self.panels.close_unpinned_additional();
        }
        if self.display.take_customization_request() {
            self.panels.close_unpinned_additional();
            self.customization.open(tab);
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum RibbonTab {
    #[default]
    GetStarted,
    Model,
    SheetMetal,
    Assemble,
    PlaceViews,
    Annotate,
    Presentation,
    Sketch,
    Sketch3D,
    Inspect,
    Freeform,
    AdvancedSurfaces,
    Repair,
    Analysis,
    Tools,
    Manage,
    View,
}
const TAB_LABELS: [&str; 17] = [
    "Get Started",
    "3D Model",
    "Sheet Metal",
    "Assemble",
    "Place Views",
    "Annotate",
    "Presentation",
    "Sketch",
    "3D Sketch",
    "Inspect",
    "Freeform",
    "Surface",
    "Repair",
    "Analysis",
    "Tools",
    "Manage",
    "View",
];

impl RibbonTab {
    pub(crate) fn label(self) -> &'static str {
        TAB_LABELS[self as usize]
    }

    pub(crate) fn from_label(label: &str) -> Option<Self> {
        let needle = label.trim();
        ALL_RIBBON_TABS
            .into_iter()
            .find(|tab| tab.label().eq_ignore_ascii_case(needle))
    }
}

const ALL_RIBBON_TABS: [RibbonTab; 17] = [
    RibbonTab::GetStarted,
    RibbonTab::Model,
    RibbonTab::SheetMetal,
    RibbonTab::Assemble,
    RibbonTab::PlaceViews,
    RibbonTab::Annotate,
    RibbonTab::Presentation,
    RibbonTab::Sketch,
    RibbonTab::Sketch3D,
    RibbonTab::Inspect,
    RibbonTab::Freeform,
    RibbonTab::AdvancedSurfaces,
    RibbonTab::Repair,
    RibbonTab::Analysis,
    RibbonTab::Tools,
    RibbonTab::Manage,
    RibbonTab::View,
];
#[derive(Clone, PartialEq, Eq)]
struct RibbonIdentity {
    key: RibbonKey,
    sketch: bool,
    sketch3d: bool,
    freeform: bool,
    analysis: bool,
    sheet_metal: bool,
    repair: bool,
}

impl RibbonIdentity {
    fn from_state(state: &GuiCommandState) -> Self {
        Self {
            key: document_ribbon_key(state),
            sketch: state.authoring == GuiAuthoringContext::Sketch,
            sketch3d: state.active_spatial_sketch.is_some(),
            freeform: state.authoring == GuiAuthoringContext::Freeform,
            analysis: state.authoring == GuiAuthoringContext::ShapeGenerator,
            sheet_metal: active_sheet_metal(state),
            repair: false,
        }
    }
}

#[derive(Default)]
pub(crate) struct DocumentRibbon {
    previous: Option<RibbonIdentity>,
    previous_document: Option<u64>,
    pre_sketch_tab: Option<(u64, RibbonTab)>,
    before_home: Option<(u64, RibbonTab, RibbonPlacement)>,
    pub active: RibbonTab,
    pub tips: crate::ribbon_key_tips::RibbonKeyTips,
    pub panels: crate::ribbon_panels::RibbonPanelLayout,
    pub display: crate::application::ribbon_display::RibbonDisplayState,
    pub customization: crate::application::ribbon_customization::RibbonCustomization,
    pub team_web: team_web::TeamWebWindow,
    settling_frames: u8,
    pending_tab: Option<RibbonTab>,
    pub double_click_tab: Option<RibbonTab>,
    pub visible_tabs: Vec<RibbonTab>,
    pub tab_popup_press: crate::popup_press::PopupPress<RibbonTab>,
    reset_error: Option<String>,
    reset_open: bool,
}
pub(crate) struct RibbonFrame {
    pub tabs: Vec<RibbonTab>,
    pub select: Option<RibbonTab>,
}
const TAB_SETTLING_FRAMES: u8 = 2;
impl DocumentRibbon {
    /// Settle a changed tab subset after ImGui lays out its new entries.
    pub(crate) fn tabs_changed(&mut self, visible: &[RibbonTab]) -> bool {
        if self.visible_tabs == visible {
            return false;
        }
        self.visible_tabs = visible.to_vec();
        self.settling_frames = TAB_SETTLING_FRAMES;
        true
    }
    /// The hidden row of tabs keeps its old choice, thus the next row must show the tab in front.
    pub(crate) fn forget_tab_row(&mut self) {
        self.visible_tabs.clear();
    }
    pub(crate) fn tabs_settling(&self) -> bool {
        self.settling_frames > 0
    }
    pub(crate) fn select_tab(&mut self, tab: RibbonTab) {
        if self.active != tab
            && self.display.placement != crate::application::ribbon_display::RibbonPlacement::Top
        {
            self.display.temporary = None;
            self.display.side_anchor = None;
        }
        self.active = tab;
        self.pending_tab = Some(tab);
    }
    pub(crate) fn needs_frame(&self) -> bool {
        self.settling_frames > 0 || self.pending_tab.is_some()
    }
    /// Use the zero-document ribbon while Home covers an open document.
    /// For example, the Part's Tools tab is restored after visiting Home.
    pub(crate) fn prepare_workspace(
        &mut self,
        commands: &GuiCommandState,
        home_over_document: Option<u64>,
    ) -> RibbonFrame {
        let selected = self.switch_home_ribbon(commands.document, home_over_document);
        let mut frame = self.prepare(commands);
        if let Some(tab) = selected.filter(|tab| frame.tabs.contains(tab)) {
            self.active = tab;
            frame.select = Some(tab);
        }
        frame
    }

    fn switch_home_ribbon(
        &mut self,
        document: Option<u64>,
        home_over_document: Option<u64>,
    ) -> Option<RibbonTab> {
        let selected = match (home_over_document, self.before_home) {
            (Some(doc), None) => {
                self.before_home = Some((doc, self.active, self.display.placement));
                self.display.placement = RibbonPlacement::Top;
                (self.active == RibbonTab::Tools).then_some(RibbonTab::Tools)
            }
            (None, Some((saved, tab, placement))) => {
                self.restore_from_home(document, saved, tab, placement)
            }
            _ => return None,
        };
        self.display.clear_workspace_temporary();
        selected
    }
    fn restore_from_home(
        &mut self,
        document: Option<u64>,
        saved: u64,
        tab: RibbonTab,
        placement: RibbonPlacement,
    ) -> Option<RibbonTab> {
        self.before_home = None;
        let opened_tools =
            self.display.mode == RibbonDisplay::Tabs && self.active == RibbonTab::Tools;
        self.display.placement = placement;
        (document == Some(saved)).then_some(if opened_tools { RibbonTab::Tools } else { tab })
    }
    pub(crate) fn prepare(&mut self, state: &GuiCommandState) -> RibbonFrame {
        let id = RibbonIdentity::from_state(state);
        let tabs = tabs_for_identity(&id);
        let changed = self.previous.as_ref() != Some(&id);
        self.settling_frames = self.settling_frames.saturating_sub(1);
        if changed {
            // Dear ImGui lays a new tab out in its second frame, and GUI frames wait for an event.
            self.settling_frames = TAB_SETTLING_FRAMES;
            self.update_contextual_tab(state.document, &id, &tabs);
            self.previous = Some(id);
            self.pending_tab = None;
        }
        self.previous_document = state.document;
        let select = if changed {
            Some(self.active)
        } else {
            self.pending_tab.take()
        };
        RibbonFrame { tabs, select }
    }
    fn update_contextual_tab(
        &mut self,
        document: Option<u64>,
        id: &RibbonIdentity,
        tabs: &[RibbonTab],
    ) {
        let was_sketch = self.previous.as_ref().is_some_and(|p| p.sketch);
        if id.sketch && !was_sketch && document == self.previous_document {
            self.pre_sketch_tab = document.map(|doc| (doc, self.active));
        }
        if self.keep_tab_after_sketch(id, tabs) {
            return;
        }
        self.active = self
            .restored_part_tab(document, id, tabs)
            .unwrap_or_else(|| contextual_tab_for(tabs, id));
    }
    fn restored_part_tab(
        &self,
        document: Option<u64>,
        id: &RibbonIdentity,
        tabs: &[RibbonTab],
    ) -> Option<RibbonTab> {
        if id.sketch || !self.previous.as_ref().is_some_and(|p| p.sketch) {
            return None;
        }
        let (saved_document, tab) = self.pre_sketch_tab?;
        (document == Some(saved_document) && tabs.contains(&tab)).then_some(tab)
    }
    fn keep_tab_after_sketch(&self, id: &RibbonIdentity, tabs: &[RibbonTab]) -> bool {
        let left_sketch = self.previous.as_ref().is_some_and(|old| {
            old.sketch
                && !id.sketch
                && old.key == id.key
                && old.sketch3d == id.sketch3d
                && old.freeform == id.freeform
                && old.analysis == id.analysis
                && old.sheet_metal == id.sheet_metal
                && old.repair == id.repair
        });
        left_sketch && self.active != RibbonTab::Sketch && tabs.contains(&self.active)
    }
    pub(crate) fn scroll_tabs(&mut self, tabs: &[RibbonTab], wheel: f32) {
        let Some(index) = tabs.iter().position(|tab| *tab == self.active) else {
            return;
        };
        let next = if wheel > 0. {
            index.saturating_sub(1)
        } else if wheel < 0. {
            (index + 1).min(tabs.len() - 1)
        } else {
            return;
        };
        if next == index {
            return;
        }
        self.select_tab(tabs[next]);
    }
}
fn document_ribbon_key(state: &GuiCommandState) -> RibbonKey {
    if state.document.is_none() {
        return ZERO_DOC_RIBBON;
    }
    match state.document_type {
        Some(DOCUMENT_PART) => PART_RIBBON,
        Some(DOCUMENT_ASSEMBLY) => ASSEMBLY_RIBBON,
        Some(DOCUMENT_DRAWING) => DRAWING_RIBBON,
        Some(DOCUMENT_PRESENTATION) => PRESENTATION_RIBBON,
        _ => UNKNOWN_DOCUMENT_RIBBON,
    }
}
pub(crate) fn active_sheet_metal(state: &GuiCommandState) -> bool {
    state
        .documents
        .iter()
        .any(|row| Some(row.id) == state.document && row.sub_type == SUB_TYPE_SHEET_METAL_PART.0)
}
fn tabs_for_identity(id: &RibbonIdentity) -> Vec<RibbonTab> {
    let mut tabs = document_tabs_for(id);
    if id.key == PART_RIBBON {
        let pos = tabs
            .iter()
            .position(|t| *t == RibbonTab::Freeform)
            .map_or(tabs.len(), |i| i + 1);
        tabs.insert(pos, RibbonTab::AdvancedSurfaces);
    }
    tabs
}
fn document_tabs(
    key: &RibbonKey,
    sketch: bool,
    sketch3d: bool,
    freeform: bool,
    analysis: bool,
    sheet_metal: bool,
    repair: bool,
) -> Vec<RibbonTab> {
    let id = RibbonIdentity {
        key: key.clone(),
        sketch,
        sketch3d,
        freeform,
        analysis,
        sheet_metal,
        repair,
    };
    document_tabs_for(&id)
}
fn document_tabs_for(id: &RibbonIdentity) -> Vec<RibbonTab> {
    if id.key == ZERO_DOC_RIBBON {
        return vec![RibbonTab::GetStarted, RibbonTab::Tools];
    }
    let mut tabs = Vec::new();
    push_leading_tabs(&mut tabs, id);
    push_trailing_tabs(&mut tabs, id);
    tabs
}
fn push_leading_tabs(tabs: &mut Vec<RibbonTab>, id: &RibbonIdentity) {
    if id.key == PART_RIBBON {
        push_part_leading_tabs(tabs, id);
    } else if id.key == ASSEMBLY_RIBBON {
        tabs.push(RibbonTab::Assemble);
    } else if id.key == DRAWING_RIBBON {
        tabs.extend([RibbonTab::PlaceViews, RibbonTab::Annotate]);
    } else if id.key == PRESENTATION_RIBBON {
        tabs.push(RibbonTab::Presentation);
    }
}
fn push_part_leading_tabs(tabs: &mut Vec<RibbonTab>, id: &RibbonIdentity) {
    if id.repair {
        tabs.push(RibbonTab::Repair);
    }
    // A sheet-metal part also takes the features of a part, thus it has both tabs.
    if id.sheet_metal {
        tabs.push(RibbonTab::SheetMetal);
    }
    tabs.push(RibbonTab::Model);
    for (shown, tab) in [
        (id.sketch3d, RibbonTab::Sketch3D),
        (id.freeform, RibbonTab::Freeform),
        (id.analysis, RibbonTab::Analysis),
    ] {
        if shown {
            tabs.push(tab);
        }
    }
}
fn push_trailing_tabs(tabs: &mut Vec<RibbonTab>, id: &RibbonIdentity) {
    if id.key == PART_RIBBON || id.key == ASSEMBLY_RIBBON {
        if id.key == PART_RIBBON || id.sketch {
            tabs.push(RibbonTab::Sketch);
        }
        if id.key == PART_RIBBON {
            tabs.push(RibbonTab::Inspect);
        }
        tabs.extend([RibbonTab::Tools, RibbonTab::Manage]);
    } else {
        tabs.push(RibbonTab::Tools);
    }
    tabs.push(RibbonTab::View);
    if id.key == PART_RIBBON {
        tabs.push(RibbonTab::Annotate);
    }
}
fn contextual_tab(
    tabs: &[RibbonTab],
    sketch: bool,
    sketch3d: bool,
    freeform: bool,
    analysis: bool,
    repair: bool,
) -> RibbonTab {
    let id = RibbonIdentity {
        key: ZERO_DOC_RIBBON,
        sketch,
        sketch3d,
        freeform,
        analysis,
        sheet_metal: false,
        repair,
    };
    contextual_tab_for(tabs, &id)
}
fn contextual_tab_for(tabs: &[RibbonTab], id: &RibbonIdentity) -> RibbonTab {
    // Enter repair, analysis, freeform, 3D sketch, or 2D sketch on its contextual tab.
    let priority = [
        (id.repair, RibbonTab::Repair),
        (id.analysis, RibbonTab::Analysis),
        (id.freeform, RibbonTab::Freeform),
        (id.sketch3d, RibbonTab::Sketch3D),
        (id.sketch, RibbonTab::Sketch),
    ];
    priority
        .into_iter()
        .find_map(|(on, tab)| (on && tabs.contains(&tab)).then_some(tab))
        .unwrap_or(tabs[0])
}

#[cfg(test)]
#[path = "ribbon/tests.rs"]
mod tests;
