// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Create/Edit iMate dialog for Part Author iMate (#3918).
mod controls;
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::icons::GuiRibbonIcons;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_model::feature::FeatureId;
pub use types::{
    GuiIMateAction, GuiIMateAssemblyType, GuiIMateCategory, GuiIMateEditSeed, GuiIMateMotionType,
    GuiIMatePick, GuiIMatePreview, GuiIMatePreviewState, GuiIMateRequest, GuiIMateSolution,
};

pub(crate) struct IMateDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    pub(super) editing: Option<FeatureId>,
    pub(super) body: Option<Vec<u8>>,
    pub(super) entity: Option<Vec<u8>>,
    pub(super) selection_requested: bool,
    pub(super) category: GuiIMateCategory,
    pub(super) assembly_type: GuiIMateAssemblyType,
    pub(super) motion_type: GuiIMateMotionType,
    pub(super) solution: GuiIMateSolution,
    pub(super) offset: String,
    pub(super) angle: String,
    pub(super) ratio: String,
    pub(super) suppressed: bool,
    pub(super) expanded: bool,
    pub(super) name: String,
    pub(super) max_limit_enabled: bool,
    pub(super) max_limit: String,
    pub(super) min_limit_enabled: bool,
    pub(super) min_limit: String,
    pub(super) matching_list_open: bool,
    pub(super) matching_list: Vec<String>,
    pub(super) selected_match: Option<usize>,
    pub(super) adding_match: bool,
    pub(super) focus_match_input: bool,
    pub(super) pending_match_name: String,
    presets_shown: bool,
    attempted: Option<GuiIMateRequest>,
    pub(super) submitted: Option<GuiIMateRequest>,
    pub(super) keep_open_after_apply: bool,
    consumed_pick_seq: u64,
}

impl Default for IMateDialog {
    fn default() -> Self {
        Self {
            dock: Default::default(),
            document: None,
            editing: None,
            body: None,
            entity: None,
            selection_requested: true,
            category: GuiIMateCategory::Assembly,
            assembly_type: GuiIMateAssemblyType::Mate,
            motion_type: GuiIMateMotionType::Rotation,
            solution: GuiIMateSolution::Mate,
            offset: "0.000 mm".to_owned(),
            angle: "0.00 deg".to_owned(),
            ratio: "1.000".to_owned(),
            suppressed: false,
            expanded: false,
            name: String::new(),
            max_limit_enabled: false,
            max_limit: String::new(),
            min_limit_enabled: false,
            min_limit: String::new(),
            matching_list_open: false,
            matching_list: Vec::new(),
            selected_match: None,
            adding_match: false,
            focus_match_input: false,
            pending_match_name: String::new(),
            presets_shown: false,
            attempted: None,
            submitted: None,
            keep_open_after_apply: false,
            consumed_pick_seq: 0,
        }
    }
}

impl DockableWindow for IMateDialog {}

impl IMateDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Create iMate", &self.dock)
    }

    pub(crate) fn open(
        &mut self,
        state: &GuiCommandState,
        edit: Option<FeatureId>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.document = state.document;
        self.editing = edit;
        self.dock.set_open(self.document.is_some());
        self.attempted = None;
        self.submitted = None;
        self.keep_open_after_apply = false;
        self.expanded = false;
        self.matching_list_open = false;
        self.selected_match = None;
        self.adding_match = false;
        self.focus_match_input = false;
        self.pending_match_name.clear();
        self.consumed_pick_seq = state.imate_pick.as_ref().map_or(0, |p| p.sequence);
        if let Some(id) = edit
            && let Some(seed) = state
                .browser
                .as_ref()
                .and_then(|browser| browser.imate_edits.get(&id))
        {
            self.body = seed.body.clone();
            self.entity = seed.entity.clone();
            self.selection_requested = self.entity.is_none();
            self.category = seed.category;
            self.assembly_type = seed.assembly_type;
            self.motion_type = seed.motion_type;
            self.solution = seed.solution;
            self.offset = seed.offset.clone();
            self.angle = seed.angle.clone();
            self.ratio = seed.ratio.clone();
            self.suppressed = seed.suppressed;
            self.name = seed.name.clone();
            self.max_limit_enabled = seed.max_limit_enabled;
            self.max_limit = seed.max_limit.clone();
            self.min_limit_enabled = seed.min_limit_enabled;
            self.min_limit = seed.min_limit.clone();
            self.matching_list = seed.matching_list.clone();
            actions.push(GuiShellAction::IMate(GuiIMateAction::OpenEdit(id)));
            return;
        }
        self.reset_create_fields();
        if self.document.is_some() {
            actions.push(GuiShellAction::IMate(GuiIMateAction::Open));
        }
    }

    fn reset_create_fields(&mut self) {
        self.body = None;
        self.entity = None;
        self.selection_requested = true;
        self.category = GuiIMateCategory::Assembly;
        self.assembly_type = GuiIMateAssemblyType::Mate;
        self.motion_type = GuiIMateMotionType::Rotation;
        self.solution = GuiIMateSolution::Mate;
        self.offset = "0.000 mm".to_owned();
        self.angle = "0.00 deg".to_owned();
        self.ratio = "1.000".to_owned();
        self.suppressed = false;
        self.name.clear();
        self.max_limit_enabled = false;
        self.max_limit.clear();
        self.min_limit_enabled = false;
        self.min_limit.clear();
        self.matching_list.clear();
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.document.take().is_some() {
            self.dock.set_open(false);
            actions.push(GuiShellAction::IMate(GuiIMateAction::Clear));
        }
        self.editing = None;
        self.body = None;
        self.entity = None;
        self.attempted = None;
        self.submitted = None;
        self.keep_open_after_apply = false;
    }

    pub(crate) fn synchronize(
        &mut self,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.document.is_some()
            && (self.document != state.document || state.authoring != GuiAuthoringContext::Part)
        {
            self.close(actions);
            return;
        }
        if let Some(submitted) = &self.submitted
            && state.document_generation != Some(submitted.generation)
        {
            if self.keep_open_after_apply && self.editing.is_none() {
                self.submitted = None;
                self.attempted = None;
                self.reset_create_fields();
                actions.push(GuiShellAction::IMate(GuiIMateAction::Open));
            } else {
                self.close(actions);
            }
        }
    }

    pub(super) fn request(&self, state: &GuiCommandState) -> Option<GuiIMateRequest> {
        let document = self.document?;
        let generation = state.document_generation?;
        Some(GuiIMateRequest {
            document,
            generation,
            feature: self.editing,
            name: self.name.clone(),
            suppressed: self.suppressed,
            body: self.body.clone(),
            entity: self.entity.clone(),
            category: self.category,
            assembly_type: self.assembly_type,
            motion_type: self.motion_type,
            solution: self.solution,
            offset: self.offset.clone(),
            angle: self.angle.clone(),
            ratio: self.ratio.clone(),
            max_limit_enabled: self.max_limit_enabled,
            max_limit: self.max_limit.clone(),
            min_limit_enabled: self.min_limit_enabled,
            min_limit: self.min_limit.clone(),
            matching_list: self.matching_list.clone(),
        })
    }

    fn consume_picks(&mut self, state: &GuiCommandState) {
        let Some(pick) = &state.imate_pick else {
            return;
        };
        if pick.sequence <= self.consumed_pick_seq {
            return;
        }
        self.consumed_pick_seq = pick.sequence;
        self.body = Some(pick.body.clone());
        self.entity = Some(pick.entity.clone());
        self.selection_requested = false;
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        (area, icons): (
            crate::application::document_creation::workspaces::WorkspaceArea,
            &GuiRibbonIcons,
        ),
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.synchronize(state, actions);
        if self.document.is_none() {
            return;
        }
        self.consume_picks(state);
        let height = 660.0_f32.min((area.bottom - area.top) - 16.0).max(320.0);
        widget_abi::fit_viewport_properties(ui, "Create iMate", area, [360.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        Self::dockable_window(ui, "Create iMate", &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            let title = if self.editing.is_some() {
                "Edit iMate"
            } else {
                "Create iMate"
            };
            let _ = draw_properties_header(
                ui,
                icons,
                title,
                "##imate-adv",
                &mut self.presets_shown,
                None,
                |_| {},
            );
            ui.separator();
            self.draw_category_tabs(ui);
            ui.separator();
            self.draw_type_and_selection(ui);
            ui.separator();
            self.draw_value_and_solution(ui);
            ui.separator();
            self.draw_extended_options(ui);
            self.refresh_preview(state, actions);
            ui.separator();
            self.draw_footer(ui, state, actions);
        });
        if !open {
            self.close(actions);
        }
    }

    fn refresh_preview(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        let request = self.request(state).filter(|req| {
            GuiShellAction::IMate(GuiIMateAction::Preview(Box::new(req.clone())))
                .dispatchable(state)
        });
        if self.attempted != request {
            self.attempted = request.clone();
            match request {
                Some(req) => actions.push(GuiShellAction::IMate(GuiIMateAction::Preview(
                    Box::new(req),
                ))),
                None => actions.push(GuiShellAction::IMate(GuiIMateAction::Clear)),
            }
        }
    }
}
