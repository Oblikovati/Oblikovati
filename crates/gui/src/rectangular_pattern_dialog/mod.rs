// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties panel for Part Rectangular Pattern (#3918).
mod controls;
mod modals;
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::{draw_properties_footer, draw_properties_header};
use crate::icons::GuiRibbonIcons;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
use imgui::Ui;
use modals::{PatternErrorModal, PatternModalOutcome};
use oblikovati_model::feature::{
    FeatureId,
    rectangular_pattern::{
        PatternBoundaryInclusion, PatternCreationMethod, PatternDirectionRef, PatternOrientation,
        PatternPointRef, PatternTargetMode, RectangularDistribution,
    },
};
pub use types::{
    GuiPatternBoundaryDraft, GuiPatternDirectionIndicator, GuiPatternIrregularRow,
    GuiPatternSelectionTarget, GuiRectangularPatternAction, GuiRectangularPatternEditSeed,
    GuiRectangularPatternPick, GuiRectangularPatternPickPayload, GuiRectangularPatternPreview,
    GuiRectangularPatternPreviewState, GuiRectangularPatternRequest,
};

pub(crate) const PART_RECTANGULAR_PATTERN_WINDOW: &str = "Rectangular Pattern##part";

#[derive(Clone, Debug, PartialEq)]
pub(super) struct DraftBoundary {
    pub(super) face: Vec<u8>,
    pub(super) offset: String,
    pub(super) inclusion: PatternBoundaryInclusion,
    pub(super) occurrence_base: Option<PatternPointRef>,
}

pub(crate) struct PartRectangularPatternDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    pub(super) editing: Option<FeatureId>,
    pub(super) mode: PatternTargetMode,
    pub(super) sources: Vec<FeatureId>,
    pub(super) direction_axes: [Option<PatternDirectionRef>; 2],
    pub(super) direction_reversed: [bool; 2],
    pub(super) counts: [String; 2],
    pub(super) distances: [String; 2],
    pub(super) distribution: [RectangularDistribution; 2],
    pub(super) mid_plane: [bool; 2],
    pub(super) irregular: [Vec<GuiPatternIrregularRow>; 2],
    pub(super) creation_method: PatternCreationMethod,
    pub(super) orientation: PatternOrientation,
    pub(super) boundary: Option<DraftBoundary>,
    pub(super) target: GuiPatternSelectionTarget,
    pub(super) pending_target: Option<GuiPatternSelectionTarget>,
    preview_hidden: bool,
    presets_shown: bool,
    attempted: Option<GuiRectangularPatternRequest>,
    submitted: Option<GuiRectangularPatternRequest>,
    consumed_pick_seq: u64,
    error_modal: PatternErrorModal,
}

impl Default for PartRectangularPatternDialog {
    fn default() -> Self {
        Self {
            dock: Default::default(),
            document: None,
            editing: None,
            mode: PatternTargetMode::Features,
            sources: Vec::new(),
            direction_axes: [None, None],
            direction_reversed: [false, false],
            counts: ["2".into(), "1".into()],
            distances: ["10 mm".into(), "10 mm".into()],
            distribution: [
                RectangularDistribution::Spacing,
                RectangularDistribution::Spacing,
            ],
            mid_plane: [false, false],
            irregular: [Vec::new(), Vec::new()],
            creation_method: PatternCreationMethod::Optimized,
            orientation: PatternOrientation::Identical,
            boundary: None,
            target: GuiPatternSelectionTarget::Features,
            pending_target: None,
            preview_hidden: false,
            presets_shown: false,
            attempted: None,
            submitted: None,
            consumed_pick_seq: 0,
            error_modal: PatternErrorModal::default(),
        }
    }
}

impl DockableWindow for PartRectangularPatternDialog {}

pub(super) fn parse_positive_count(text: &str) -> Option<u32> {
    let value: u32 = text.trim().parse().ok()?;
    (value >= 1).then_some(value)
}

impl PartRectangularPatternDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>(PART_RECTANGULAR_PATTERN_WINDOW, &self.dock)
    }

    pub(super) fn set_target(
        &mut self,
        target: GuiPatternSelectionTarget,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.target = target;
        actions.push(GuiShellAction::RectangularPattern(
            GuiRectangularPatternAction::SetSelectionTarget(target),
        ));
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
        self.preview_hidden = false;
        self.pending_target = None;
        self.error_modal.reset();
        self.consumed_pick_seq = state
            .rectangular_pattern_pick
            .as_ref()
            .map_or(0, |p| p.sequence);
        if let Some(id) = edit
            && let Some(seed) = state
                .browser
                .as_ref()
                .and_then(|browser| browser.part_rectangular_pattern_edits.get(&id))
        {
            self.hydrate_from_seed(seed);
            self.target = GuiPatternSelectionTarget::Features;
            actions.push(GuiShellAction::RectangularPattern(
                GuiRectangularPatternAction::OpenEdit(id),
            ));
            actions.push(GuiShellAction::RectangularPattern(
                GuiRectangularPatternAction::SetSelectionTarget(self.target),
            ));
            return;
        }
        self.reset_create_defaults();
        if self.document.is_some() {
            actions.push(GuiShellAction::RectangularPattern(
                GuiRectangularPatternAction::Open,
            ));
            actions.push(GuiShellAction::RectangularPattern(
                GuiRectangularPatternAction::SetSelectionTarget(self.target),
            ));
        }
    }

    fn hydrate_from_seed(&mut self, seed: &GuiRectangularPatternEditSeed) {
        self.mode = seed.mode;
        self.sources = seed.sources.clone();
        self.direction_axes = seed.direction_axes;
        self.direction_reversed = seed.direction_reversed;
        self.counts = seed.counts.clone();
        self.distances = seed.distances.clone();
        self.distribution = seed.distribution;
        self.mid_plane = seed.mid_plane;
        self.irregular = seed.irregular.clone();
        self.creation_method = seed.creation_method;
        self.orientation = seed.orientation;
        self.boundary = seed.boundary.as_ref().map(|b| DraftBoundary {
            face: b.face.clone(),
            offset: b.offset.clone(),
            inclusion: b.inclusion,
            occurrence_base: b.occurrence_base,
        });
    }

    fn reset_create_defaults(&mut self) {
        self.mode = PatternTargetMode::Features;
        self.sources.clear();
        self.direction_axes = [None, None];
        self.direction_reversed = [false, false];
        self.counts = ["2".into(), "1".into()];
        self.distances = ["10 mm".into(), "10 mm".into()];
        self.distribution = [
            RectangularDistribution::Spacing,
            RectangularDistribution::Spacing,
        ];
        self.mid_plane = [false, false];
        self.irregular = [Vec::new(), Vec::new()];
        self.creation_method = PatternCreationMethod::Optimized;
        self.orientation = PatternOrientation::Identical;
        self.boundary = None;
        self.target = GuiPatternSelectionTarget::Features;
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.document.take().is_some() {
            self.dock.set_open(false);
            actions.push(GuiShellAction::RectangularPattern(
                GuiRectangularPatternAction::Clear,
            ));
        }
        self.editing = None;
        self.attempted = None;
        self.submitted = None;
        self.pending_target = None;
        self.error_modal.reset();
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
            self.close(actions);
        }
    }

    fn request(&self, state: &GuiCommandState) -> Option<GuiRectangularPatternRequest> {
        let document = self.document?;
        let generation = state.document_generation?;
        Some(GuiRectangularPatternRequest {
            document,
            generation,
            feature: self.editing,
            mode: self.mode,
            sources: self.sources.clone(),
            direction_axes: self.direction_axes,
            direction_reversed: self.direction_reversed,
            counts: self.counts.clone(),
            distances: self.distances.clone(),
            distribution: self.distribution,
            mid_plane: self.mid_plane,
            irregular: self.irregular.clone(),
            creation_method: self.creation_method,
            orientation: self.orientation,
            boundary: self.boundary.as_ref().map(|b| GuiPatternBoundaryDraft {
                face: b.face.clone(),
                offset: b.offset.clone(),
                inclusion: b.inclusion,
                occurrence_base: b.occurrence_base,
            }),
            preview_hidden: self.preview_hidden,
        })
    }

    fn consume_picks(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        let Some(pick) = &state.rectangular_pattern_pick else {
            return;
        };
        if pick.sequence <= self.consumed_pick_seq {
            return;
        }
        self.consumed_pick_seq = pick.sequence;
        match &pick.payload {
            GuiRectangularPatternPickPayload::Feature(id) => {
                if !self.sources.contains(id) {
                    self.sources.push(*id);
                }
            }
            GuiRectangularPatternPickPayload::Direction(dir) => match pick.target {
                GuiPatternSelectionTarget::DirectionB => self.direction_axes[1] = Some(*dir),
                _ => self.direction_axes[0] = Some(*dir),
            },
            GuiRectangularPatternPickPayload::IrregularMember(cell) => {
                if let GuiPatternSelectionTarget::IrregularMember { axis, row } = pick.target
                    && let Some(entry) = self.irregular[axis].get_mut(row)
                    && !entry.members.contains(cell)
                {
                    entry.members.push(*cell);
                }
            }
            GuiRectangularPatternPickPayload::BoundaryFace(face) => {
                self.boundary = Some(DraftBoundary {
                    face: face.clone(),
                    offset: "0 mm".into(),
                    inclusion: PatternBoundaryInclusion::AllInside,
                    occurrence_base: None,
                });
            }
            GuiRectangularPatternPickPayload::OccurrenceBase(point) => {
                if let Some(boundary) = self.boundary.as_mut() {
                    boundary.occurrence_base = Some(*point);
                }
            }
        }
        if let Some(next_target) = self.pending_target.take() {
            self.set_target(next_target, actions);
        }
    }

    fn counts_valid(&self) -> bool {
        parse_positive_count(&self.counts[0]).is_some()
            && parse_positive_count(&self.counts[1]).is_some()
    }

    fn boundary_base_missing(&self) -> bool {
        self.boundary.as_ref().is_some_and(|b| {
            b.inclusion == PatternBoundaryInclusion::OccurrenceBase && b.occurrence_base.is_none()
        })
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
        self.consume_picks(state, actions);
        let current = self.request(state);
        let current_result = current.as_ref().and_then(|req| {
            state
                .rectangular_pattern_preview
                .as_ref()
                .filter(|entry| entry.request == *req)
                .map(|entry| &entry.result)
        });
        let has_required_inputs = !self.sources.is_empty()
            && self.direction_axes[0].is_some()
            && self.counts_valid()
            && !self.boundary_base_missing();
        let ok_enabled = has_required_inputs
            && matches!(
                current_result,
                Some(
                    GuiRectangularPatternPreview::Ready { .. }
                        | GuiRectangularPatternPreview::Failed(_)
                )
            );
        if !self.error_modal.is_active() && ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
            self.close(actions);
            return;
        }
        let mut keep_open = true;
        let mut close_now = false;
        let mut commit_now = false;
        let height = 660.0_f32.min((area.bottom - area.top) - 20.0).max(320.0);
        widget_abi::fit_viewport_properties(
            ui,
            PART_RECTANGULAR_PATTERN_WINDOW,
            area,
            [296.0, height],
        );
        let _border = crate::theme::property_window_border(ui);
        Self::dockable_window(ui, PART_RECTANGULAR_PATTERN_WINDOW, &mut keep_open).build(|| {
            crate::theme::floating_property_shadow(ui);
            let title = self
                .editing
                .and_then(|id| {
                    state.browser.as_ref().and_then(|b| {
                        b.features
                            .iter()
                            .find(|f| f.id == id)
                            .map(|f| f.name.as_str())
                    })
                })
                .unwrap_or("Rectangular Pattern");
            let header = draw_properties_header(
                ui,
                icons,
                title,
                "##rect-pattern-adv",
                &mut self.presets_shown,
                Some((self.preview_hidden, ok_enabled || self.preview_hidden)),
                |_| {},
            );
            if header.toggle_preview {
                self.preview_hidden = !self.preview_hidden;
            }
            let body_height = (ui.content_region_avail()[1] - 44.0).max(120.0);
            {
                let body = widget_abi::scroll_region(ui, "##rect-pattern-body", [0.0, body_height]);
                if body.visible {
                    self.draw_input_section(ui, actions);
                    ui.separator();
                    self.draw_direction_section(ui, 0, actions);
                    ui.separator();
                    self.draw_direction_section(ui, 1, actions);
                    ui.separator();
                    self.draw_extents_section(ui, actions);
                    ui.separator();
                    self.draw_advanced_section(ui, state);
                }
            }
            let footer = draw_properties_footer(ui, ok_enabled);
            commit_now = footer.ok;
            close_now = footer.cancel;
            if !self.error_modal.is_active()
                && ok_enabled
                && (ui.is_key_pressed_no_repeat(imgui::Key::Enter)
                    || ui.is_key_pressed_no_repeat(imgui::Key::KeypadEnter))
            {
                commit_now = true;
            }
        });
        if let Some(next_target) = self.pending_target.take() {
            self.set_target(next_target, actions);
        }
        if !keep_open || close_now {
            self.close(actions);
            return;
        }
        let next = self.request(state);
        let mut committed = false;
        if commit_now
            && ok_enabled
            && next == current
            && let Some(req) = next.clone()
        {
            match current_result {
                Some(GuiRectangularPatternPreview::Ready { .. }) => {
                    self.submitted = Some(req.clone());
                    actions.push(GuiShellAction::RectangularPattern(
                        GuiRectangularPatternAction::Commit(Box::new(req)),
                    ));
                    committed = true;
                }
                Some(GuiRectangularPatternPreview::Failed(msg)) => {
                    self.error_modal.show(msg.clone());
                }
                _ => {}
            }
        }
        match self.error_modal.draw(ui) {
            PatternModalOutcome::CancelAndClose => {
                self.close(actions);
                return;
            }
            PatternModalOutcome::ReturnToEdit | PatternModalOutcome::None => {}
        }
        if committed {
            return;
        }
        if self.attempted != next {
            self.attempted = next.clone();
            match next {
                Some(req) => actions.push(GuiShellAction::RectangularPattern(
                    GuiRectangularPatternAction::Preview(Box::new(req)),
                )),
                None => actions.push(GuiShellAction::RectangularPattern(
                    GuiRectangularPatternAction::Clear,
                )),
            }
        }
    }
}
