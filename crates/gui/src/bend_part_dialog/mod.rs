// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties panel for Part Modify Bend Part (#3918).
mod controls;
pub mod types;

use crate::application::document_creation::workspaces::WorkspaceArea;
use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::icons::GuiRibbonIcons;
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::{
        FeatureId,
        bend_part::{BendDirection, BendMethod, BendSide},
    },
    sketch::SketchEntityId,
};
use std::f64::consts::FRAC_PI_2;
pub use types::{
    GuiBendPartAction, GuiBendPartEditSeed, GuiBendPartPick, GuiBendPartPickKind,
    GuiBendPartPickMode, GuiBendPartPreview, GuiBendPartPreviewState, GuiBendPartRequest,
};

const DEFAULT_RADIUS_CM: f64 = 1.0; // 10 mm
const DEFAULT_ANGLE_RAD: f64 = FRAC_PI_2; // 90 deg

pub(crate) struct BendPartDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    pub(super) editing: Option<FeatureId>,
    pub(super) sketch: Option<DocumentSketchId>,
    pub(super) line_entity: Option<SketchEntityId>,
    pub(super) body: Option<Vec<u8>>,
    pub(super) method: BendMethod,
    pub(super) radius_cm: f64,
    pub(super) angle_rad: f64,
    pub(super) arc_length_cm: f64,
    pub(super) radius_text: String,
    pub(super) angle_text: String,
    pub(super) arc_length_text: String,
    pub(super) side: BendSide,
    pub(super) direction: BendDirection,
    pub(super) bend_minimum: bool,
    pub(super) advanced_open: bool,
    pub(super) pick_mode: GuiBendPartPickMode,
    preview_hidden: bool,
    attempted: Option<GuiBendPartRequest>,
    submitted: Option<GuiBendPartRequest>,
    consumed_pick_seq: u64,
}

impl Default for BendPartDialog {
    fn default() -> Self {
        Self {
            dock: Default::default(),
            document: None,
            editing: None,
            sketch: None,
            line_entity: None,
            body: None,
            method: BendMethod::RadiusAndAngle,
            radius_cm: DEFAULT_RADIUS_CM,
            angle_rad: DEFAULT_ANGLE_RAD,
            arc_length_cm: DEFAULT_RADIUS_CM * DEFAULT_ANGLE_RAD,
            radius_text: controls::format_mm(DEFAULT_RADIUS_CM),
            angle_text: controls::format_deg(DEFAULT_ANGLE_RAD),
            arc_length_text: controls::format_mm(DEFAULT_RADIUS_CM * DEFAULT_ANGLE_RAD),
            side: BendSide::First,
            direction: BendDirection::Up,
            bend_minimum: true,
            advanced_open: false,
            pick_mode: GuiBendPartPickMode::BendLine,
            preview_hidden: false,
            attempted: None,
            submitted: None,
            consumed_pick_seq: 0,
        }
    }
}

impl DockableWindow for BendPartDialog {}

impl BendPartDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Bend Part", &self.dock)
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
        self.advanced_open = false;
        self.consumed_pick_seq = state.bend_part_pick.as_ref().map_or(0, |p| p.sequence);
        if let Some(id) = edit
            && let Some(seed) = state
                .browser
                .as_ref()
                .and_then(|browser| browser.bend_part_edits.get(&id))
        {
            self.sketch = Some(seed.sketch);
            self.line_entity = Some(seed.line_entity);
            self.body = Some(seed.body.clone());
            self.method = seed.method;
            self.radius_cm = seed.radius_cm;
            self.angle_rad = seed.angle_rad;
            self.arc_length_cm = seed.arc_length_cm;
            self.radius_text = controls::format_mm(seed.radius_cm);
            self.angle_text = controls::format_deg(seed.angle_rad);
            self.arc_length_text = controls::format_mm(seed.arc_length_cm);
            self.side = seed.side;
            self.direction = seed.direction;
            self.bend_minimum = seed.bend_minimum;
            self.pick_mode = GuiBendPartPickMode::BendLine;
            actions.push(GuiShellAction::BendPart(GuiBendPartAction::OpenEdit(id)));
            return;
        }
        self.sketch = None;
        self.line_entity = None;
        self.body = None;
        self.method = BendMethod::RadiusAndAngle;
        self.radius_cm = DEFAULT_RADIUS_CM;
        self.angle_rad = DEFAULT_ANGLE_RAD;
        self.arc_length_cm = DEFAULT_RADIUS_CM * DEFAULT_ANGLE_RAD;
        self.radius_text = controls::format_mm(DEFAULT_RADIUS_CM);
        self.angle_text = controls::format_deg(DEFAULT_ANGLE_RAD);
        self.arc_length_text = controls::format_mm(DEFAULT_RADIUS_CM * DEFAULT_ANGLE_RAD);
        self.side = BendSide::First;
        self.direction = BendDirection::Up;
        self.bend_minimum = true;
        self.pick_mode = GuiBendPartPickMode::BendLine;
        actions.push(GuiShellAction::BendPart(GuiBendPartAction::Open));
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.document.take().is_some() {
            self.dock.set_open(false);
            actions.push(GuiShellAction::BendPart(GuiBendPartAction::Clear));
        }
        self.editing = None;
        self.attempted = None;
        self.submitted = None;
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

    pub(super) fn switch_method(&mut self, next: BendMethod) {
        self.sync_from_texts();
        self.method = next;
        self.radius_text = controls::format_mm(self.radius_cm);
        self.angle_text = controls::format_deg(self.angle_rad);
        self.arc_length_text = controls::format_mm(self.arc_length_cm);
    }

    pub(super) fn sync_from_texts(&mut self) {
        match self.method {
            BendMethod::RadiusAndAngle => {
                if let Some(r) = controls::parse_length_cm(&self.radius_text) {
                    self.radius_cm = r;
                }
                if let Some(a) = controls::parse_angle_rad(&self.angle_text) {
                    self.angle_rad = a;
                }
                self.arc_length_cm = self.radius_cm * self.angle_rad;
            }
            BendMethod::RadiusAndArcLength => {
                if let Some(r) = controls::parse_length_cm(&self.radius_text) {
                    self.radius_cm = r;
                }
                if let Some(s) = controls::parse_length_cm(&self.arc_length_text) {
                    self.arc_length_cm = s;
                }
                if self.radius_cm > 1.0e-6 {
                    self.angle_rad = self.arc_length_cm / self.radius_cm;
                }
            }
            BendMethod::ArcLengthAndAngle => {
                if let Some(s) = controls::parse_length_cm(&self.arc_length_text) {
                    self.arc_length_cm = s;
                }
                if let Some(a) = controls::parse_angle_rad(&self.angle_text) {
                    self.angle_rad = a;
                }
                if self.angle_rad > 1.0e-6 {
                    self.radius_cm = self.arc_length_cm / self.angle_rad;
                }
            }
        }
    }

    fn parameters_valid(&self) -> bool {
        let (r_ok, a_ok, s_ok) = (
            controls::parse_length_cm(&self.radius_text).is_some(),
            controls::parse_angle_rad(&self.angle_text).is_some(),
            controls::parse_length_cm(&self.arc_length_text).is_some(),
        );
        match self.method {
            BendMethod::RadiusAndAngle => r_ok && a_ok,
            BendMethod::RadiusAndArcLength => {
                r_ok && s_ok
                    && self.angle_rad > 1.0e-6
                    && self.angle_rad < std::f64::consts::TAU - 1.0e-4
            }
            BendMethod::ArcLengthAndAngle => s_ok && a_ok && self.radius_cm > 1.0e-6,
        }
    }

    fn current_request(&self, state: &GuiCommandState) -> Option<GuiBendPartRequest> {
        let document = self.document?;
        let generation = state.document_generation?;
        Some(GuiBendPartRequest {
            document,
            generation,
            feature: self.editing,
            body: self.body.clone(),
            sketch: self.sketch,
            line_entity: self.line_entity,
            method: self.method,
            radius_cm: self.radius_cm,
            angle_rad: self.angle_rad,
            arc_length_cm: self.arc_length_cm,
            side: self.side,
            direction: self.direction,
            bend_minimum: self.bend_minimum,
            preview_hidden: self.preview_hidden,
        })
    }

    pub(super) fn submit(
        &mut self,
        state: &GuiCommandState,
        _reopen: bool,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if let Some(request) = self.current_request(state) {
            self.submitted = Some(request.clone());
            actions.push(GuiShellAction::BendPart(GuiBendPartAction::Commit(
                Box::new(request),
            )));
        }
    }

    fn consume_pick(&mut self, state: &GuiCommandState) {
        let Some(pick) = &state.bend_part_pick else {
            return;
        };
        if pick.document != self.document.unwrap_or(0) || pick.sequence <= self.consumed_pick_seq {
            return;
        }
        self.consumed_pick_seq = pick.sequence;
        match &pick.kind {
            GuiBendPartPickKind::BendLine {
                sketch,
                line_entity,
                default_body,
            } => {
                self.sketch = Some(*sketch);
                self.line_entity = Some(*line_entity);
                if self.body.is_none()
                    && let Some(body) = default_body
                {
                    self.body = Some(body.clone());
                }
            }
            GuiBendPartPickKind::Solid(body) => {
                self.body = Some(body.clone());
            }
        }
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        (area, icons): (WorkspaceArea, &GuiRibbonIcons),
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.synchronize(state, actions);
        if self.document.is_none() || !self.dock.is_open() {
            return;
        }
        self.consume_pick(state);
        let height = 470.0_f32.min((area.bottom - area.top) - 16.0).max(320.0);
        crate::widget_abi::fit_viewport_properties(ui, "Bend Part", area, [320.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut keep_open = true;
        let heading = self
            .editing
            .and_then(|id| {
                state
                    .browser
                    .as_ref()?
                    .features
                    .iter()
                    .find(|f| f.id == id)
                    .map(|f| f.name.as_str())
            })
            .unwrap_or("Bend Part");
        let mut presets_shown = false;
        let mut close_requested = false;
        Self::dockable_window(ui, "Bend Part", &mut keep_open).build(|| {
            crate::theme::floating_property_shadow(ui);
            draw_properties_header(
                ui,
                icons,
                heading,
                "##bend-part-menu",
                &mut presets_shown,
                None,
                |_| {},
            );
            controls::draw_selectors(self, ui, actions);
            controls::draw_settings(self, ui);

            let complete = self.sketch.is_some()
                && self.line_entity.is_some()
                && self.body.is_some()
                && self.parameters_valid();
            let request = self.current_request(state);
            if let Some(ref req) = request
                && self.attempted.as_ref() != Some(req)
            {
                self.attempted = Some(req.clone());
                actions.push(GuiShellAction::BendPart(GuiBendPartAction::Preview(
                    Box::new(req.clone()),
                )));
            }
            let preview_ready = complete
                && state.bend_part_preview.as_ref().is_some_and(|p| {
                    request.as_ref() == Some(&p.request) && p.result == GuiBendPartPreview::Ready
                });
            if let Some(preview) = &state.bend_part_preview
                && let GuiBendPartPreview::Failed(msg) = &preview.result
            {
                ui.text_wrapped(msg);
            }
            controls::draw_footer(self, ui, state, preview_ready, actions);
            if self.document.is_none() {
                close_requested = true;
            }
        });
        if !keep_open && !close_requested {
            self.close(actions);
        }
    }
}
