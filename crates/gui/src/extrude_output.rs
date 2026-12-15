// SPDX-License-Identifier: GPL-2.0-only
use super::{ExtrudeDialog, GuiCommandState, GuiShellAction};
use crate::GuiExtrudeDirection;
use crate::declarative::view_models::feature::PrismBoolean;
use crate::icons::{GuiRibbonIcons, IconGlyph};
use imgui::Ui;

const OPERATIONS: [(Option<PrismBoolean>, &str, IconGlyph); 4] = [
    (Some(PrismBoolean::Join), "Join", IconGlyph::ExtrudeJoin),
    (Some(PrismBoolean::Cut), "Cut", IconGlyph::ExtrudeCut),
    (
        Some(PrismBoolean::Intersect),
        "Intersect",
        IconGlyph::ExtrudeIntersect,
    ),
    (None, "New Solid", IconGlyph::ExtrudeNewSolid),
];

pub(crate) fn has_solid_body(state: &GuiCommandState) -> bool {
    state
        .browser
        .as_ref()
        .is_some_and(|browser| !browser.bodies.is_empty())
}

pub(super) fn default_operation(state: &GuiCommandState) -> Option<PrismBoolean> {
    has_solid_body(state).then_some(PrismBoolean::Join)
}

pub(super) fn default_target_body(
    state: &GuiCommandState,
    operation: Option<PrismBoolean>,
) -> Option<String> {
    operation?;
    let bodies = &state.browser.as_ref()?.bodies;
    (bodies.len() > 1).then(|| bodies[0].key.clone())
}

pub(crate) fn boolean_target_available(state: &GuiCommandState, target_body: Option<&str>) -> bool {
    let Some(browser) = &state.browser else {
        return false;
    };
    match browser.bodies.as_slice() {
        [] => false,
        [only] => target_body.is_none_or(|key| only.key == key),
        many => target_body.is_some_and(|key| many.iter().any(|body| body.key == key)),
    }
}

impl ExtrudeDialog {
    pub(super) fn reference_operation(&self) -> Option<PrismBoolean> {
        self.reference.through_all().then_some(PrismBoolean::Cut)
    }

    pub(super) fn update_distance_handle(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        area: crate::application::document_creation::workspaces::WorkspaceArea,
    ) -> bool {
        if !self.reference.numeric() || self.edit_feature.is_some() || self.preview_hidden {
            self.handle = Default::default();
            return false;
        }
        let Some(distance) = self.handle.draw(ui, state, area) else {
            return false;
        };
        self.distance = distance;
        self.commit_error = None;
        true
    }

    pub(super) fn draw_compact_header(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        icons: &GuiRibbonIcons,
        actions: &mut Vec<GuiShellAction>,
    ) -> bool {
        const POPUP: &str = "##extrude-advanced-settings";
        let _semi = crate::ui_scale::ui_semibold_font(ui);
        let switched_sketch = self.breadcrumb(ui, state, actions);
        drop(_semi);
        if switched_sketch {
            return true;
        }
        let right = ui.window_content_region_max()[0];
        let btn = 24.;
        let preview_enabled = state.extrude_preview_active || self.preview_hidden;
        ui.same_line_with_pos((right - btn * 2. - 4.).max(0.));
        if crate::feature_properties::draw_preview_eye_button(
            ui,
            icons,
            self.preview_hidden,
            preview_enabled,
        ) {
            self.toggle_preview(actions);
        }
        ui.same_line_with_pos((right - btn).max(0.));
        let release = &mut self.release_sketch_on_apply;
        let enter_only = &mut self.enter_applies_value_only;
        let manual = &mut self.manual_boolean;
        let presets = &mut self.presets;
        crate::feature_properties::draw_advanced_settings_button(ui, icons, POPUP, None, |ui| {
            if ui
                .menu_item_config("Keep sketches visible on (+)")
                .selected(!*release)
                .build()
            {
                *release = !*release;
            }
            presets.draw_visibility_setting(ui);
            if ui
                .menu_item_config("Single ENTER to finish command")
                .selected(!*enter_only)
                .build()
            {
                *enter_only = !*enter_only;
            }
            if ui
                .menu_item_config("Predict Boolean Operation")
                .selected(!*manual)
                .build()
            {
                *manual = !*manual;
            }
        });
        let [lo_x, y] = [ui.window_pos()[0], ui.cursor_screen_pos()[1]];
        ui.get_window_draw_list()
            .add_line(
                [lo_x, y],
                [lo_x + ui.window_size()[0], y],
                crate::theme::border_subtle(ui),
            )
            .build();
        ui.dummy([0., 4.]);
        false
    }

    pub(super) fn draw_output(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        icons: &GuiRibbonIcons,
    ) -> bool {
        if let Some(feature) = self.edit_feature {
            self.draw_edit_output(ui, state, feature);
            return false;
        }
        let Some(browser) = &state.browser else {
            return false;
        };
        let previous = (
            self.operation,
            self.flip_side_to_cut,
            self.target_body.clone(),
        );
        let boolean_available = !browser.bodies.is_empty();
        let through_all = self.reference.through_all();
        if through_all {
            self.operation = Some(PrismBoolean::Cut);
        } else if !boolean_available {
            self.operation = None;
        }
        if self.operation != Some(PrismBoolean::Cut) {
            self.flip_side_to_cut = false;
        }
        if self.operation.is_some() && browser.bodies.len() > 1 {
            let valid = self
                .target_body
                .as_deref()
                .is_some_and(|key| browser.bodies.iter().any(|body| body.key == key));
            if !valid {
                self.target_body = browser.bodies.first().map(|body| body.key.clone());
            }
        } else {
            self.target_body = None;
        }
        if !ui.collapsing_header("Output", imgui::TreeNodeFlags::DEFAULT_OPEN) {
            return (
                self.operation,
                self.flip_side_to_cut,
                self.target_body.clone(),
            ) != previous;
        }
        let cut_into_positive = self
            .sketch
            .is_some_and(|id| browser.sketch_cut_positive.contains(&id));
        self.draw_operation(ui, icons, boolean_available, through_all, cut_into_positive);
        if self.operation.is_some() && browser.bodies.len() > 1 {
            crate::theme::property_label(ui, "Solids");
            let current = self
                .target_body
                .as_deref()
                .and_then(|key| browser.bodies.iter().find(|body| body.key == key))
                .map_or("Select Solid", |body| body.name.as_str());
            ui.set_next_item_width(-1.);
            if let Some(_combo) = ui.begin_combo("##extrude-solids", current) {
                for body in &browser.bodies {
                    if ui
                        .selectable_config(&body.name)
                        .selected(self.target_body.as_deref() == Some(body.key.as_str()))
                        .build()
                    {
                        self.target_body = Some(body.key.clone());
                    }
                }
            }
        }
        if self.operation == Some(PrismBoolean::Cut) {
            ui.checkbox("Flip side to cut", &mut self.flip_side_to_cut);
        }
        if self.operation.is_none() && self.additional_profiles.is_empty() {
            crate::theme::property_label(ui, "Body Name");
            ui.input_text("##extrude-body-name", &mut self.body_name)
                .hint(format!("Solid{}", browser.bodies.len() + 1))
                .build();
        }
        (
            self.operation,
            self.flip_side_to_cut,
            self.target_body.clone(),
        ) != previous
    }

    fn draw_operation(
        &mut self,
        ui: &Ui,
        icons: &GuiRibbonIcons,
        available: bool,
        through_all: bool,
        cut_into_positive: bool,
    ) {
        let style = if available && !through_all {
            self.operation_style
                .draw_style_menu(ui, "Operation", "extrude-operation-style");
            self.operation_style
        } else {
            crate::theme::property_label(ui, "Operation");
            super::selector::SelectorStyle::Dropdown
        };
        let enabled = |operation| match operation {
            Some(operation) => available && (!through_all || operation == PrismBoolean::Cut),
            None => !through_all,
        };
        match style.choose(
            ui,
            icons,
            "##extrude-operation",
            self.operation,
            &OPERATIONS,
            enabled,
        ) {
            Some(Some(operation)) => self.choose_boolean_operation(operation, cut_into_positive),
            Some(None) => self.operation = None,
            None => {}
        }
    }

    pub(super) fn draw_advanced_properties(&mut self, ui: &Ui) {
        if !ui.collapsing_header("Advanced Properties", imgui::TreeNodeFlags::DEFAULT_OPEN) {
            return;
        }
        if self.edit_feature.is_some() {
            let _disabled = ui.begin_disabled(true);
            ui.checkbox("Match Shape", &mut true);
        } else {
            ui.checkbox("Match Shape", &mut self.match_shape);
        }
    }

    fn draw_edit_output(
        &self,
        ui: &Ui,
        state: &GuiCommandState,
        feature: oblikovati_foundation::DatumFeatureId,
    ) {
        let Some(body) = state
            .browser
            .as_ref()
            .and_then(|browser| browser.bodies.iter().find(|body| body.feature == feature))
        else {
            return;
        };
        if ui.collapsing_header("Output", imgui::TreeNodeFlags::DEFAULT_OPEN) {
            crate::theme::property_label(ui, "Body Name");
            ui.text(&body.name);
        }
    }

    fn choose_boolean_operation(&mut self, operation: PrismBoolean, cut_into_positive: bool) {
        if !self.manual_boolean
            && matches!(operation, PrismBoolean::Cut | PrismBoolean::Intersect)
            && self.operation != Some(operation)
            && self.direction == GuiExtrudeDirection::Positive
            && !cut_into_positive
        {
            self.direction = GuiExtrudeDirection::Negative;
        }
        self.operation = Some(operation);
    }

    pub(super) fn creation_action(
        &self,
        request: &crate::GuiExtrudePreview,
        keep_sketch: bool,
    ) -> GuiShellAction {
        let body_name = self.body_name.trim();
        let named_new_solid = request.operation.is_none()
            && request.additional_profiles.is_empty()
            && request.reference_extent.is_none()
            && request.taper.is_none()
            && !body_name.is_empty();
        if keep_sketch
            || !request.additional_profiles.is_empty()
            || request.reference_extent.is_some()
            || request.operation.is_some()
            || request.taper.is_some()
            || named_new_solid
        {
            return GuiShellAction::CommitExtrudeDraft(
                Box::new(request.clone()),
                named_new_solid.then(|| body_name.to_owned()),
                keep_sketch,
            );
        }
        GuiShellAction::Extrude {
            document: request.document,
            sketch: request.sketch,
            profile: request.profile,
            distance: request.distance.clone(),
            second_distance: request.second_distance.clone(),
            direction: request.direction,
        }
    }
}
