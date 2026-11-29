// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties panel for Part Simplify (#3918) and Assembly Simplify (#4207).
pub mod assembly;
mod controls;
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::icons::GuiRibbonIcons;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
pub use assembly::{
    AssemblySimplifyPreset, GuiAssemblySimplifyRequest, GuiAssemblySimplifySummary,
};
use imgui::Ui;
use oblikovati_api::types::DOCUMENT_ASSEMBLY;
use oblikovati_model::feature::{
    FeatureId,
    simplify::{
        SimplifyBodyMode, SimplifyEnvelopeMode, SimplifyEnvelopeType, SimplifyFeatureRemoval,
        SimplifyPreset, SimplifyRecipe, SimplifyRemovalMode,
    },
};
pub use types::{
    GuiSimplifyAction, GuiSimplifyBodySummary, GuiSimplifyEditSeed, GuiSimplifyPick,
    GuiSimplifyPickMode, GuiSimplifyPreview, GuiSimplifyPreviewState, GuiSimplifyRequest,
};

pub(crate) struct SimplifyDialog {
    dock: crate::dockable_lifecycle::DockableState,
    assembly: assembly::AssemblySimplifyDialogState,
    document: Option<u64>,
    pub(super) editing: Option<FeatureId>,
    pub(super) preset: SimplifyPreset,
    pub(super) body_mode: SimplifyBodyMode,
    pub(super) selected_bodies: Vec<Vec<u8>>,
    pub(super) exclude_by_size: bool,
    pub(super) max_diagonal_text: String,
    pub(super) envelope_mode: SimplifyEnvelopeMode,
    pub(super) envelope_type: SimplifyEnvelopeType,
    pub(super) envelope_bodies: Vec<Vec<u8>>,
    pub(super) remove_holes_mode: SimplifyRemovalMode,
    pub(super) hole_max_text: String,
    pub(super) remove_fillets_mode: SimplifyRemovalMode,
    pub(super) fillet_max_text: String,
    pub(super) remove_chamfers_mode: SimplifyRemovalMode,
    pub(super) chamfer_max_text: String,
    pub(super) remove_pockets_mode: SimplifyRemovalMode,
    pub(super) pocket_max_text: String,
    pub(super) remove_embosses_mode: SimplifyRemovalMode,
    pub(super) emboss_max_text: String,
    pub(super) remove_tunnels_mode: SimplifyRemovalMode,
    pub(super) fill_internal_voids: bool,
    pub(super) remove_internal_bodies: bool,
    pub(super) pick_mode: GuiSimplifyPickMode,
    preview_hidden: bool,
    presets_shown: bool,
    attempted: Option<GuiSimplifyRequest>,
    pub(super) submitted: Option<GuiSimplifyRequest>,
    consumed_pick_seq: u64,
}

impl Default for SimplifyDialog {
    fn default() -> Self {
        let mut dialog = Self {
            dock: Default::default(),
            assembly: Default::default(),
            document: None,
            editing: None,
            preset: SimplifyPreset::ModerateDetail,
            body_mode: SimplifyBodyMode::Exclude,
            selected_bodies: Vec::new(),
            exclude_by_size: true,
            max_diagonal_text: "100 mm".to_string(),
            envelope_mode: SimplifyEnvelopeMode::None,
            envelope_type: SimplifyEnvelopeType::OrthogonalBoundingBox,
            envelope_bodies: Vec::new(),
            remove_holes_mode: SimplifyRemovalMode::All,
            hole_max_text: "10 mm".to_string(),
            remove_fillets_mode: SimplifyRemovalMode::All,
            fillet_max_text: "5 mm".to_string(),
            remove_chamfers_mode: SimplifyRemovalMode::All,
            chamfer_max_text: "5 mm".to_string(),
            remove_pockets_mode: SimplifyRemovalMode::All,
            pocket_max_text: "10 mm".to_string(),
            remove_embosses_mode: SimplifyRemovalMode::All,
            emboss_max_text: "10 mm".to_string(),
            remove_tunnels_mode: SimplifyRemovalMode::All,
            fill_internal_voids: false,
            remove_internal_bodies: false,
            pick_mode: GuiSimplifyPickMode::Bodies,
            preview_hidden: false,
            presets_shown: false,
            attempted: None,
            submitted: None,
            consumed_pick_seq: 0,
        };
        dialog.apply_preset(SimplifyPreset::ModerateDetail);
        dialog
    }
}

impl DockableWindow for SimplifyDialog {}

impl SimplifyDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Simplify", &self.dock)
    }

    pub(crate) fn apply_preset(&mut self, preset: SimplifyPreset) {
        self.preset = preset;
        if preset == SimplifyPreset::Custom {
            return;
        }
        let defaults = SimplifyRecipe::for_preset(preset);
        self.exclude_by_size = defaults.exclude_by_size;
        self.max_diagonal_text = format_mm(defaults.max_diagonal_cm);
        self.envelope_mode = defaults.envelope_mode;
        self.envelope_type = defaults.envelope_type;
        self.remove_holes_mode = defaults.remove_holes.mode;
        self.hole_max_text = format_mm(defaults.remove_holes.max_value_cm);
        self.remove_fillets_mode = defaults.remove_fillets.mode;
        self.fillet_max_text = format_mm(defaults.remove_fillets.max_value_cm);
        self.remove_chamfers_mode = defaults.remove_chamfers.mode;
        self.chamfer_max_text = format_mm(defaults.remove_chamfers.max_value_cm);
        self.remove_pockets_mode = defaults.remove_pockets.mode;
        self.pocket_max_text = format_mm(defaults.remove_pockets.max_value_cm);
        self.remove_embosses_mode = defaults.remove_embosses.mode;
        self.emboss_max_text = format_mm(defaults.remove_embosses.max_value_cm);
        self.remove_tunnels_mode = defaults.remove_tunnels;
    }

    pub(crate) fn open(
        &mut self,
        state: &GuiCommandState,
        feature: Option<FeatureId>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if state.document_type == Some(DOCUMENT_ASSEMBLY) && feature.is_none() {
            self.document = None;
            self.assembly.open(state, actions);
            return;
        }
        let Some(document) = state.document else {
            return;
        };
        self.document = Some(document);
        self.editing = feature;
        self.attempted = None;
        self.submitted = None;
        self.preview_hidden = false;
        self.pick_mode = GuiSimplifyPickMode::Bodies;
        self.consumed_pick_seq = state.simplify_pick.as_ref().map_or(0, |pick| pick.sequence);
        if let Some(id) = feature
            && let Some(seed) = state
                .browser
                .as_ref()
                .and_then(|browser| browser.simplify_edits.get(&id))
        {
            self.load_seed(seed);
            actions.push(GuiShellAction::Simplify(GuiSimplifyAction::OpenEdit(id)));
        } else {
            self.selected_bodies.clear();
            self.envelope_bodies.clear();
            self.body_mode = SimplifyBodyMode::Exclude;
            self.fill_internal_voids = false;
            self.remove_internal_bodies = false;
            self.apply_preset(SimplifyPreset::ModerateDetail);
            actions.push(GuiShellAction::Simplify(GuiSimplifyAction::Open));
        }
        if let Some(request) = self.current_request(state) {
            self.attempted = Some(request.clone());
            actions.push(GuiShellAction::Simplify(GuiSimplifyAction::Preview(
                Box::new(request),
            )));
        }
    }

    fn load_seed(&mut self, seed: &GuiSimplifyEditSeed) {
        self.preset = seed.preset;
        self.body_mode = seed.body_mode;
        self.selected_bodies = seed.selected_bodies.clone();
        self.exclude_by_size = seed.exclude_by_size;
        self.max_diagonal_text = format_mm(seed.max_diagonal_cm);
        self.envelope_mode = seed.envelope_mode;
        self.envelope_type = seed.envelope_type;
        self.envelope_bodies = seed.envelope_bodies.clone();
        self.remove_holes_mode = seed.remove_holes.mode;
        self.hole_max_text = format_mm(seed.remove_holes.max_value_cm);
        self.remove_fillets_mode = seed.remove_fillets.mode;
        self.fillet_max_text = format_mm(seed.remove_fillets.max_value_cm);
        self.remove_chamfers_mode = seed.remove_chamfers.mode;
        self.chamfer_max_text = format_mm(seed.remove_chamfers.max_value_cm);
        self.remove_pockets_mode = seed.remove_pockets.mode;
        self.pocket_max_text = format_mm(seed.remove_pockets.max_value_cm);
        self.remove_embosses_mode = seed.remove_embosses.mode;
        self.emboss_max_text = format_mm(seed.remove_embosses.max_value_cm);
        self.remove_tunnels_mode = seed.remove_tunnels;
        self.fill_internal_voids = seed.fill_internal_voids;
        self.remove_internal_bodies = seed.remove_internal_bodies;
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        self.assembly.close(actions);
        if self.document.take().is_some() {
            actions.push(GuiShellAction::Simplify(GuiSimplifyAction::Clear));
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
        if self.assembly.is_open() {
            self.assembly.synchronize(state, actions);
            return;
        }
        let Some(document) = self.document else {
            return;
        };
        if state.document != Some(document)
            || state.authoring != GuiAuthoringContext::Part
            || state.transaction_open
        {
            self.close(actions);
            return;
        }
        if let Some(submitted) = &self.submitted
            && state.document_generation != Some(submitted.generation)
        {
            self.close(actions);
            return;
        }
        if let Some(pick) = state.simplify_pick.as_ref()
            && pick.document == document
            && state.document_generation == Some(pick.generation)
            && pick.sequence > self.consumed_pick_seq
        {
            self.consumed_pick_seq = pick.sequence;
            let target = match self.pick_mode {
                GuiSimplifyPickMode::Bodies => &mut self.selected_bodies,
                GuiSimplifyPickMode::Envelopes => &mut self.envelope_bodies,
            };
            if let Some(pos) = target.iter().position(|existing| existing == &pick.body) {
                target.remove(pos);
            } else {
                target.push(pick.body.clone());
            }
            self.preset = SimplifyPreset::Custom;
        }
        let Some(request) = self.current_request(state) else {
            return;
        };
        if self.attempted.as_ref() != Some(&request) {
            self.attempted = Some(request.clone());
            actions.push(GuiShellAction::Simplify(GuiSimplifyAction::Preview(
                Box::new(request),
            )));
        }
    }

    pub(crate) fn parsed_max_diagonal_cm(&self) -> Option<f64> {
        parse_length_cm(&self.max_diagonal_text)
    }

    pub(super) fn current_request(&self, state: &GuiCommandState) -> Option<GuiSimplifyRequest> {
        let document = self.document?;
        let generation = state.document_generation?;
        let max_diagonal_cm = self.parsed_max_diagonal_cm().unwrap_or(10.0);
        if self.exclude_by_size && max_diagonal_cm <= 0.0 {
            return None;
        }
        Some(GuiSimplifyRequest {
            document,
            generation,
            feature: self.editing,
            preset: self.preset,
            body_mode: self.body_mode,
            selected_bodies: self.selected_bodies.clone(),
            exclude_by_size: self.exclude_by_size,
            max_diagonal_cm,
            envelope_mode: self.envelope_mode,
            envelope_type: self.envelope_type,
            envelope_bodies: self.envelope_bodies.clone(),
            remove_holes: SimplifyFeatureRemoval::new(
                self.remove_holes_mode,
                parse_length_cm(&self.hole_max_text)
                    .unwrap_or(1.0)
                    .max(1e-4),
            ),
            remove_fillets: SimplifyFeatureRemoval::new(
                self.remove_fillets_mode,
                parse_length_cm(&self.fillet_max_text)
                    .unwrap_or(0.5)
                    .max(1e-4),
            ),
            remove_chamfers: SimplifyFeatureRemoval::new(
                self.remove_chamfers_mode,
                parse_length_cm(&self.chamfer_max_text)
                    .unwrap_or(0.5)
                    .max(1e-4),
            ),
            remove_pockets: SimplifyFeatureRemoval::new(
                self.remove_pockets_mode,
                parse_length_cm(&self.pocket_max_text)
                    .unwrap_or(1.0)
                    .max(1e-4),
            ),
            remove_embosses: SimplifyFeatureRemoval::new(
                self.remove_embosses_mode,
                parse_length_cm(&self.emboss_max_text)
                    .unwrap_or(1.0)
                    .max(1e-4),
            ),
            remove_tunnels: self.remove_tunnels_mode,
            fill_internal_voids: self.fill_internal_voids,
            remove_internal_bodies: self.remove_internal_bodies,
            preview_hidden: self.preview_hidden,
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
        if self.assembly.is_open() {
            let size = if self.assembly.save_required_open {
                [360.0, 128.0]
            } else {
                let height = 680.0_f32.min((area.bottom - area.top) - 24.0).max(320.0);
                [356.0, height]
            };
            widget_abi::fit_viewport_properties(ui, "Simplify", area, size);
            let _border = crate::theme::property_window_border(ui);
            let mut keep_open = true;
            Self::dockable_window(ui, "Simplify", &mut keep_open).build(|| {
                crate::theme::floating_property_shadow(ui);
                let _spacing = ui.push_style_var(imgui::StyleVar::ItemSpacing([6.0, 2.5]));
                let _padding = ui.push_style_var(imgui::StyleVar::FramePadding([5.0, 2.0]));
                self.assembly.draw_contents(ui, state, icons, actions);
            });
            if !keep_open {
                self.assembly.close(actions);
            }
            return;
        }
        if self.document.is_none() {
            return;
        }
        let summary = state
            .simplify_preview
            .as_ref()
            .map(|preview| preview.summary.clone())
            .unwrap_or_default();
        let height = 680.0_f32.min((area.bottom - area.top) - 24.0).max(320.0);
        widget_abi::fit_viewport_properties(ui, "Simplify", area, [336.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut keep_open = true;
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
            .unwrap_or("Simplify");
        Self::dockable_window(ui, "Simplify", &mut keep_open).build(|| {
            crate::theme::floating_property_shadow(ui);
            let _spacing = ui.push_style_var(imgui::StyleVar::ItemSpacing([6.0, 2.5]));
            let _padding = ui.push_style_var(imgui::StyleVar::FramePadding([5.0, 2.0]));
            let header = draw_properties_header(
                ui,
                icons,
                title,
                "##simplify-adv",
                &mut self.presets_shown,
                Some((self.preview_hidden, true)),
                |_| {},
            );
            if header.toggle_preview {
                self.preview_hidden = !self.preview_hidden;
            }
            ui.separator();
            self.draw_preset_section(ui);
            ui.separator();
            self.draw_bodies_section(ui, &summary, actions);
            ui.separator();
            self.draw_envelopes_section(ui, actions);
            ui.separator();
            self.draw_features_section(ui);
            ui.separator();
            self.draw_advanced_section(ui);
            ui.separator();
            self.draw_footer(ui, state, actions);
        });
        if !keep_open {
            self.close(actions);
        }
    }
}

pub(super) fn format_mm(cm: f64) -> String {
    let mm = cm * 10.0;
    if (mm - mm.round()).abs() < 1e-6 {
        format!("{} mm", mm.round() as i64)
    } else {
        format!("{mm:.2} mm")
    }
}

pub(super) fn parse_length_cm(raw: &str) -> Option<f64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    let (num_str, scale) = if let Some(v) = lower.strip_suffix("mm") {
        (v.trim(), 0.1)
    } else if let Some(v) = lower.strip_suffix("cm") {
        (v.trim(), 1.0)
    } else if let Some(v) = lower.strip_suffix("in") {
        (v.trim(), 2.54)
    } else if let Some(v) = lower.strip_suffix('m') {
        (v.trim(), 100.0)
    } else {
        (lower.as_str(), 0.1)
    };
    let val: f64 = num_str.parse().ok()?;
    (val.is_finite() && val >= 0.0).then_some(val * scale)
}
