// SPDX-License-Identifier: GPL-2.0-only
//! Assembly Simplify Properties panel state, lifecycle, and unsaved-assembly guard.
mod controls;
pub mod types;

use crate::declarative::view_models::feature::{
    SimplifyEnvelopeMode, SimplifyEnvelopeType, SimplifyFeatureRemoval, SimplifyRemovalMode,
};
use crate::feature_properties::draw_properties_header;
use crate::icons::GuiRibbonIcons;
use crate::simplify_dialog::types::GuiSimplifyAction;
use crate::simplify_dialog::{format_mm, parse_length_cm};
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_api::types::DOCUMENT_ASSEMBLY;
use std::path::Path;
pub use types::{AssemblySimplifyPreset, GuiAssemblySimplifyRequest, GuiAssemblySimplifySummary};

pub(crate) struct AssemblySimplifyDialogState {
    document: Option<u64>,
    pub(super) save_required_open: bool,
    /// Persistent expanded state for `[Input, Replace with Envelopes, Exclude Components, Remove Features, Output, Advanced Properties]`.
    pub(super) section_open: [bool; 6],
    pub(super) preset: AssemblySimplifyPreset,
    pub(super) model_state: String,
    pub(super) design_view: String,
    pub(super) position_view: String,
    pub(super) envelope_mode: SimplifyEnvelopeMode,
    pub(super) envelope_type: SimplifyEnvelopeType,
    pub(super) exclude_by_size: bool,
    pub(super) max_diagonal_text: String,
    pub(super) excluded_occurrences: Vec<usize>,
    pub(super) manual_pick_active: bool,
    pub(super) had_size_or_manual_exclusion: bool,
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
    pub(super) output_type: String,
    pub(super) output_template: String,
    pub(super) output_name: String,
    pub(super) output_location: String,
    pub(super) bom_structure: String,
    pub(super) output_style: String,
    pub(super) break_link: bool,
    pub(super) suppress_link: bool,
    pub(super) rename: bool,
    pub(super) fill_internal_voids: bool,
    pub(super) remove_internal_parts: bool,
    pub(super) use_color_override: bool,
    preview_hidden: bool,
    presets_shown: bool,
    attempted: Option<GuiAssemblySimplifyRequest>,
    pub(super) submitted: Option<GuiAssemblySimplifyRequest>,
    consumed_pick_seq: u64,
    last_total_occurrences: usize,
}

impl Default for AssemblySimplifyDialogState {
    fn default() -> Self {
        let mut state = Self {
            document: None,
            save_required_open: false,
            section_open: [false, false, false, false, true, false],
            preset: AssemblySimplifyPreset::ModerateDetail,
            model_state: "Primary".into(),
            design_view: "Primary".into(),
            position_view: "Primary".into(),
            envelope_mode: SimplifyEnvelopeMode::None,
            envelope_type: SimplifyEnvelopeType::OrthogonalBoundingBox,
            exclude_by_size: false,
            max_diagonal_text: "200 mm".into(),
            excluded_occurrences: Vec::new(),
            manual_pick_active: false,
            had_size_or_manual_exclusion: false,
            remove_holes_mode: SimplifyRemovalMode::All,
            hole_max_text: "50 mm".into(),
            remove_fillets_mode: SimplifyRemovalMode::All,
            fillet_max_text: "25 mm".into(),
            remove_chamfers_mode: SimplifyRemovalMode::All,
            chamfer_max_text: "25 mm".into(),
            remove_pockets_mode: SimplifyRemovalMode::All,
            pocket_max_text: "50 mm".into(),
            remove_embosses_mode: SimplifyRemovalMode::All,
            emboss_max_text: "12 mm".into(),
            remove_tunnels_mode: SimplifyRemovalMode::All,
            output_type: "New Part File".into(),
            output_template: "Standard (mm).opd".into(),
            output_name: "Assembly_Simplified.opd".into(),
            output_location: String::new(),
            bom_structure: "Normal".into(),
            output_style: "Maintain each solid as a solid body".into(),
            break_link: false,
            suppress_link: false,
            rename: false,
            fill_internal_voids: true,
            remove_internal_parts: true,
            use_color_override: true,
            preview_hidden: false,
            presets_shown: false,
            attempted: None,
            submitted: None,
            consumed_pick_seq: 0,
            last_total_occurrences: 0,
        };
        state.apply_preset(AssemblySimplifyPreset::ModerateDetail);
        state
    }
}

impl AssemblySimplifyDialogState {
    pub(crate) fn is_open(&self) -> bool {
        self.document.is_some()
    }

    pub(crate) fn apply_preset(&mut self, preset: AssemblySimplifyPreset) {
        self.preset = preset;
        match preset {
            AssemblySimplifyPreset::NoPreset => {}
            AssemblySimplifyPreset::LeastDetail => {
                self.envelope_mode = SimplifyEnvelopeMode::None;
                self.exclude_by_size = true;
                self.max_diagonal_text = format_mm(20.0);
                self.remove_holes_mode = SimplifyRemovalMode::Range;
                self.hole_max_text = format_mm(5.0);
                self.remove_fillets_mode = SimplifyRemovalMode::Range;
                self.fillet_max_text = format_mm(2.5);
                self.remove_chamfers_mode = SimplifyRemovalMode::Range;
                self.chamfer_max_text = format_mm(2.5);
                self.remove_pockets_mode = SimplifyRemovalMode::Range;
                self.pocket_max_text = format_mm(5.0);
                self.remove_embosses_mode = SimplifyRemovalMode::Range;
                self.emboss_max_text = format_mm(1.2);
                self.remove_tunnels_mode = SimplifyRemovalMode::All;
            }
            AssemblySimplifyPreset::ModerateDetail => {
                self.envelope_mode = SimplifyEnvelopeMode::None;
                self.envelope_type = SimplifyEnvelopeType::OrthogonalBoundingBox;
                self.exclude_by_size = false;
                self.max_diagonal_text = format_mm(20.0);
                self.set_all_feature_modes(SimplifyRemovalMode::All);
            }
            AssemblySimplifyPreset::MostDetail => {
                self.envelope_mode = SimplifyEnvelopeMode::AllInOne;
                self.envelope_type = SimplifyEnvelopeType::OrthogonalBoundingBox;
                self.exclude_by_size = true;
                self.max_diagonal_text = format_mm(40.0);
                self.set_all_feature_modes(SimplifyRemovalMode::None);
            }
            AssemblySimplifyPreset::NoSimplification => {
                self.envelope_mode = SimplifyEnvelopeMode::None;
                self.exclude_by_size = false;
                self.set_all_feature_modes(SimplifyRemovalMode::None);
            }
        }
    }

    pub(super) fn set_all_feature_modes(&mut self, mode: SimplifyRemovalMode) {
        self.remove_holes_mode = mode;
        self.remove_fillets_mode = mode;
        self.remove_chamfers_mode = mode;
        self.remove_pockets_mode = mode;
        self.remove_embosses_mode = mode;
        self.remove_tunnels_mode = mode;
    }

    pub(crate) fn open(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        let Some(document) = state.document else {
            return;
        };
        let saved_path = state
            .document_storage
            .get(&document)
            .and_then(|storage| storage.path.as_deref());
        self.document = Some(document);
        self.attempted = None;
        self.submitted = None;
        if saved_path.is_none() {
            self.save_required_open = true;
            return;
        }
        self.save_required_open = false;
        self.preview_hidden = false;
        self.excluded_occurrences.clear();
        self.manual_pick_active = false;
        self.had_size_or_manual_exclusion = false;
        self.break_link = false;
        self.suppress_link = false;
        self.rename = false;
        self.fill_internal_voids = true;
        self.remove_internal_parts = true;
        self.use_color_override = true;
        self.output_type = "New Part File".into();
        self.output_template = "Standard (mm).opd".into();
        self.bom_structure = "Normal".into();
        self.output_style = "Maintain each solid as a solid body".into();
        if let Some(path) = saved_path {
            let p = Path::new(path);
            let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("Assembly");
            self.output_name = format!("{stem}_Simplified.opd");
            self.output_location = p
                .parent()
                .map(|parent| parent.display().to_string())
                .unwrap_or_default();
        }
        self.consumed_pick_seq = state.simplify_pick.as_ref().map_or(0, |pick| pick.sequence);
        self.apply_preset(AssemblySimplifyPreset::ModerateDetail);
        actions.push(GuiShellAction::Simplify(GuiSimplifyAction::AssemblyOpen));
        if let Some(request) = self.current_request(state) {
            self.attempted = Some(request.clone());
            actions.push(GuiShellAction::Simplify(
                GuiSimplifyAction::AssemblyPreview(Box::new(request)),
            ));
        }
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        let was_open = self.document.take().is_some();
        let was_save_guard = std::mem::take(&mut self.save_required_open);
        let was_submitted = self.submitted.take().is_some();
        self.attempted = None;
        if was_open && !was_save_guard && !was_submitted {
            let status = if !self.excluded_occurrences.is_empty() {
                let excluded = self.excluded_occurrences.len();
                let included = self.last_total_occurrences.saturating_sub(excluded);
                Some(format!(
                    "Select parts to exclude. {excluded} parts excluded. {included} included."
                ))
            } else if self.had_size_or_manual_exclusion {
                Some("Select parts to exclude".to_string())
            } else {
                None
            };
            actions.push(GuiShellAction::Simplify(GuiSimplifyAction::AssemblyCancel(
                status,
            )));
        }
        self.excluded_occurrences.clear();
        self.manual_pick_active = false;
        self.had_size_or_manual_exclusion = false;
    }

    pub(crate) fn synchronize(
        &mut self,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(document) = self.document else {
            return;
        };
        if self.submitted.is_some() && state.document != Some(document) {
            self.close(actions);
            return;
        }
        if state.document != Some(document)
            || state.document_type != Some(DOCUMENT_ASSEMBLY)
            || state.active_express()
            || state.transaction_open
        {
            self.close(actions);
            return;
        }
        if self.save_required_open {
            return;
        }
        if let Some(summary) = state
            .simplify_preview
            .as_ref()
            .and_then(|p| p.summary.assembly.as_ref())
        {
            self.last_total_occurrences = summary.total();
        }
        if let Some(pick) = state.simplify_pick.as_ref()
            && pick.document == document
            && state.document_generation == Some(pick.generation)
            && pick.sequence > self.consumed_pick_seq
            && pick.body.len() == 8
        {
            self.consumed_pick_seq = pick.sequence;
            let mut raw = [0u8; 8];
            raw.copy_from_slice(&pick.body);
            let occ_idx = u64::from_le_bytes(raw) as usize;
            if !self.excluded_occurrences.contains(&occ_idx) {
                self.excluded_occurrences.push(occ_idx);
            }
        }
        let Some(request) = self.current_request(state) else {
            return;
        };
        if self.attempted.as_ref() != Some(&request) {
            self.attempted = Some(request.clone());
            actions.push(GuiShellAction::Simplify(
                GuiSimplifyAction::AssemblyPreview(Box::new(request)),
            ));
        }
    }

    pub(super) fn parsed_max_diagonal_cm(&self) -> Option<f64> {
        parse_length_cm(&self.max_diagonal_text)
    }

    pub(super) fn current_request(
        &self,
        state: &GuiCommandState,
    ) -> Option<GuiAssemblySimplifyRequest> {
        let document = self.document?;
        let generation = state.document_generation?;
        let max_diagonal_cm = self.parsed_max_diagonal_cm().unwrap_or(20.0);
        if self.exclude_by_size && max_diagonal_cm <= 0.0 {
            return None;
        }
        Some(GuiAssemblySimplifyRequest {
            document,
            generation,
            preset: self.preset,
            model_state: self.model_state.clone(),
            design_view: self.design_view.clone(),
            position_view: self.position_view.clone(),
            envelope_mode: self.envelope_mode,
            envelope_type: self.envelope_type,
            exclude_by_size: self.exclude_by_size,
            max_diagonal_cm,
            excluded_occurrences: self.excluded_occurrences.clone(),
            manual_pick_active: self.manual_pick_active,
            remove_holes: SimplifyFeatureRemoval::new(
                self.remove_holes_mode,
                parse_length_cm(&self.hole_max_text)
                    .unwrap_or(5.0)
                    .max(1e-4),
            ),
            remove_fillets: SimplifyFeatureRemoval::new(
                self.remove_fillets_mode,
                parse_length_cm(&self.fillet_max_text)
                    .unwrap_or(2.5)
                    .max(1e-4),
            ),
            remove_chamfers: SimplifyFeatureRemoval::new(
                self.remove_chamfers_mode,
                parse_length_cm(&self.chamfer_max_text)
                    .unwrap_or(2.5)
                    .max(1e-4),
            ),
            remove_pockets: SimplifyFeatureRemoval::new(
                self.remove_pockets_mode,
                parse_length_cm(&self.pocket_max_text)
                    .unwrap_or(5.0)
                    .max(1e-4),
            ),
            remove_embosses: SimplifyFeatureRemoval::new(
                self.remove_embosses_mode,
                parse_length_cm(&self.emboss_max_text)
                    .unwrap_or(1.2)
                    .max(1e-4),
            ),
            remove_tunnels: self.remove_tunnels_mode,
            output_type: self.output_type.clone(),
            output_template: self.output_template.clone(),
            output_name: self.output_name.clone(),
            output_location: self.output_location.clone(),
            bom_structure: self.bom_structure.clone(),
            output_style: self.output_style.clone(),
            break_link: self.break_link,
            suppress_link: self.suppress_link,
            rename: self.rename,
            fill_internal_voids: self.fill_internal_voids,
            remove_internal_parts: self.remove_internal_parts,
            use_color_override: self.use_color_override,
            preview_hidden: self.preview_hidden,
        })
    }

    pub(crate) fn draw_contents(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        icons: &GuiRibbonIcons,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.save_required_open {
            ui.text_wrapped("The assembly must be saved before the Simplify operation.");
            crate::accessibility::record_list_item(
                ui,
                "The assembly must be saved before the Simplify operation.",
                true,
            );
            ui.spacing();
            if crate::accessibility::button(ui, "OK##asm-simplify-save-ok", [84.0, 24.0], true) {
                self.save_required_open = false;
                self.document = None;
            }
            return;
        }
        let summary = state
            .simplify_preview
            .as_ref()
            .and_then(|preview| preview.summary.assembly.clone())
            .unwrap_or_default();
        let header = draw_properties_header(
            ui,
            icons,
            "Simplify",
            "##asm-simplify-adv",
            &mut self.presets_shown,
            Some((self.preview_hidden, true)),
            |_| {},
        );
        if header.toggle_preview {
            self.preview_hidden = !self.preview_hidden;
        }
        ui.separator();
        self.draw_preset_combo(ui);
        ui.separator();
        self.draw_all_sections(ui, &summary, actions);
        ui.separator();
        self.draw_footer(ui, state, actions);
    }
}
