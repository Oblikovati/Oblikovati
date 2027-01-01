// SPDX-License-Identifier: GPL-2.0-only
//! Dialogs of multi-step operations whose stage the host owns: Section View, sketch Move, the
//! Create Constraint notice, Create In-Place Component, and the menu of the viewport (#4308).
pub mod appearance;
pub mod bom_window;
mod close_loop_notice;
pub mod component_creation;
pub mod component_properties;
pub mod conflict_analysis;
pub mod constraint_dialog;
pub(super) mod constraint_visibility;
pub mod copy_window;
pub(super) mod curvature_settings;
pub mod curve_format;
pub mod dimension_properties;
pub mod drawing_prompt;
mod export_options;
mod file_chooser;
pub mod format_text;
pub mod image_viewer;
pub(crate) mod inference_scope;
pub mod layout_component;
mod marking_flick;
mod menu_place;
pub(crate) mod modal_frame;
pub mod motion_windows;
pub mod pattern_window;
pub mod place_component;
pub(crate) mod precise_input;
pub(crate) mod precise_point;
pub(crate) mod projects;
pub mod relationship_window;
mod rows;
pub mod section_view;
pub mod sheet_notice;
pub mod simplify_window;
pub mod sketch_doctor;
pub mod sketch_image;
pub mod sketch_import;
pub mod sketch_move;
pub(super) mod spline_tension;
pub mod style_editor;
mod suppression_notice;
pub mod table_editor;
#[cfg(test)]
mod tests;
mod text_fit;
mod toolbar_options;
pub mod viewport_menu;

use crate::dockable_lifecycle::DockRegistry;
use crate::{GuiCommandState, GuiFrameRequest, GuiShellAction};

/// A window that a ribbon button opens; the host does not know of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OperationWindow {
    InferenceScope,
    PreciseInput,
}

/// Frame-local widget state of the operation dialogs.
#[derive(Default)]
pub(crate) struct OperationDialogs {
    section_view: section_view::SectionViewUi,
    constraint: constraint_dialog::ConstraintDialogUi,
    visibility: constraint_visibility::ConstraintVisibilityUi,
    curvature: curvature_settings::CurvatureSettingsUi,
    curve_format: curve_format::CurveFormatUi,
    tension: spline_tension::SplineTensionUi,
    close_loop: close_loop_notice::CloseLoopNoticeUi,
    doctor: sketch_doctor::SketchDoctorUi,
    drawing_prompt: drawing_prompt::DrawingPromptUi,
    format_text: format_text::FormatTextUi,
    path_text: format_text::path_text::PathTextUi,
    sketch_image: sketch_image::SketchImageUi,
    sketch_import: sketch_import::SketchImportUi,
    sketch_move: sketch_move::SketchMoveUi,
    viewport_menu: viewport_menu::ViewportMenuUi,
    inference_scope: inference_scope::InferenceScopeUi,
    precise_input: precise_input::PreciseInputUi,
    component_creation: component_creation::ComponentCreationUi,
    component_properties: component_properties::ComponentPropertiesUi,
    dimension_properties: dimension_properties::DimensionPropertiesUi,
    suppression: suppression_notice::SuppressionNoticeUi,
    sheet_notice: sheet_notice::SheetNoticeUi,
    pub(crate) image_viewer: image_viewer::ImageViewerUi,
    style_editor: style_editor::StyleEditorUi,
    table_editor: table_editor::TableEditorUi,
    place_component: place_component::PlaceComponentUi,
    layout_component: layout_component::LayoutComponentUi,
    relationship: relationship_window::RelationshipWindowUi,
    appearance: appearance::AppearanceUi,
    drive: motion_windows::DriveWindowUi,
    modify: motion_windows::ModifyWindowUi,
    pattern: pattern_window::PatternWindowUi,
    copies: copy_window::CopyWindowUi,
    analysis: conflict_analysis::ConflictAnalysisUi,
    bill: bom_window::BomWindowUi,
    simplify: simplify_window::SimplifyWindowUi,
}

impl OperationDialogs {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        self.sketch_move.register_dockable(registry)?;
        self.inference_scope.register_dockable(registry)?;
        self.curve_format.register_dockable(registry)?;
        self.path_text.register_dockable(registry)?;
        self.component_creation.register_dockable(registry)?;
        self.component_properties.register_dockable(registry)?;
        self.dimension_properties.register_dockable(registry)?;
        self.relationship.register_dockable(registry)?;
        self.appearance.register_dockable(registry)?;
        self.drive.register_dockable(registry)?;
        self.pattern.register_dockable(registry)?;
        self.copies.register_dockable(registry)?;
        self.analysis.register_dockable(registry)?;
        self.simplify.register_dockable(registry)?;
        self.precise_input.register_dockable(registry)?;
        self.register_document_windows(registry)
    }

    fn register_document_windows(&self, registry: &mut DockRegistry) -> Result<(), String> {
        self.bill.register_dockable(registry)?;
        self.style_editor.register_dockable(registry)?;
        self.table_editor.register_dockable(registry)?;
        self.image_viewer.register_dockable(registry)
    }

    pub(crate) fn sync_before_docking(&self, state: &GuiCommandState) {
        self.sketch_move.sync_before_docking(state);
        self.inference_scope.sync_before_docking(state);
        self.curve_format.sync_before_docking(state);
        self.path_text.sync_before_docking(state);
        self.component_creation.sync_before_docking(state);
        self.component_properties.sync_before_docking(state);
        self.dimension_properties.sync_before_docking(state);
        self.relationship.sync_before_docking(state);
        self.appearance.sync_before_docking(state);
        self.drive.sync_before_docking(state);
        self.pattern.sync_before_docking(state);
        self.copies.sync_before_docking(state);
        self.analysis.sync_before_docking(state);
        self.simplify.sync_before_docking(state);
        self.precise_input.sync_before_docking(state);
        self.sync_document_windows(state);
    }

    fn sync_document_windows(&self, state: &GuiCommandState) {
        self.bill.sync_before_docking(state);
        self.style_editor.sync_before_docking(state);
        self.table_editor.sync_before_docking(state);
        self.image_viewer.sync_before_docking(state);
    }

    pub(crate) fn open(&self, window: OperationWindow) {
        match window {
            OperationWindow::InferenceScope => self.inference_scope.open(),
            OperationWindow::PreciseInput => {
                self.precise_input.open();
                self.sketch_move.set_precise_input(true);
            }
        }
    }

    /// Close Precise Input, and clear its check box in Move.
    pub(crate) fn close_precise_input(&self) {
        self.precise_input.close();
        self.sketch_move.set_precise_input(false);
    }

    /// Give the place of the tool panel, which must not cover the small windows of the tool.
    pub(crate) fn keep_beside(&mut self, ui: &imgui::Ui, panel: Option<[[f32; 2]; 2]>) {
        self.precise_input.keep_beside(ui, panel);
    }

    /// Open or close the Material Browser, as the host says.
    pub(crate) fn show_materials(&mut self, is_open: bool) {
        self.appearance.show_materials(is_open);
    }

    /// The menu of the view was on the screen in the last frame.
    pub(crate) fn viewport_menu_shown(&self) -> bool {
        self.viewport_menu.is_shown()
    }

    /// Consume a request from the viewport menu to reopen the navigation wheel.
    pub(crate) fn take_repeat_wheel_request(&mut self) -> bool {
        self.viewport_menu.take_repeat_wheel_request()
    }

    pub(crate) fn draw(
        &mut self,
        ui: &imgui::Ui,
        request: &GuiFrameRequest,
        look: &viewport_menu::ViewportMenuLook<'_>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.draw_sketch_and_view_dialogs(ui, request, look, actions);
        self.draw_assembly_and_drawing_dialogs(ui, &request.commands, look, actions);
    }

    fn draw_sketch_and_view_dialogs(
        &mut self,
        ui: &imgui::Ui,
        request: &GuiFrameRequest,
        look: &viewport_menu::ViewportMenuLook<'_>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let state = &request.commands;
        constraint_dialog::draw_tool_aids(ui, request);
        self.section_view.draw(ui, state, actions);
        self.constraint.draw(ui, state, actions);
        self.visibility.draw(ui, state, actions);
        self.draw_curve_and_image_dialogs(ui, state, actions);
        self.drawing_prompt.draw(ui, state, actions);
        self.format_text.draw(ui, state, actions);
        self.apply_precise_toggle(self.sketch_move.draw(ui, state, actions));
        self.viewport_menu.draw(ui, state, look, actions);
        self.inference_scope.draw(ui, state, actions);
        self.precise_input.draw(ui, request, look.icons, actions);
    }

    fn draw_curve_and_image_dialogs(
        &mut self,
        ui: &imgui::Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.curvature.draw(ui, state, actions);
        self.curve_format.draw(ui, state, actions);
        self.path_text.draw(ui, state, actions);
        self.tension.draw(ui, state, actions);
        self.close_loop.draw(ui, state, actions);
        self.doctor.draw(ui, state, actions);
        self.sketch_image.draw(ui, state, actions);
        self.sketch_import.draw(ui, state, actions);
    }

    fn apply_precise_toggle(&self, toggled: Option<bool>) {
        match toggled {
            Some(true) => self.precise_input.open(),
            Some(false) => self.precise_input.close(),
            None => {}
        }
    }

    fn draw_assembly_and_drawing_dialogs(
        &mut self,
        ui: &imgui::Ui,
        state: &GuiCommandState,
        look: &viewport_menu::ViewportMenuLook<'_>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.component_creation.draw(ui, state, actions);
        self.component_properties.draw(ui, state, actions);
        self.dimension_properties.draw(ui, state, actions);
        self.relationship.draw(ui, state, actions);
        self.appearance.draw(ui, state, actions);
        motion_windows::draw((&self.drive, &mut self.modify), ui, state, actions);
        pattern_window::PatternWindowUi::draw(ui, state, actions);
        self.copies.draw(ui, state, actions);
        conflict_analysis::ConflictAnalysisUi::draw(ui, state, actions);
        self.bill.draw(ui, state, look.icons, actions);
        simplify_window::SimplifyWindowUi::draw(ui, state, actions);
        self.draw_notice_and_table_dialogs(ui, state, actions);
    }

    fn draw_notice_and_table_dialogs(
        &mut self,
        ui: &imgui::Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.suppression.draw(ui, state, actions);
        self.sheet_notice.draw(ui, state, actions);
        self.image_viewer.draw(ui, state, actions);
        self.style_editor.draw(ui, state, actions);
        self.table_editor.draw(ui, state, actions);
        self.place_component.draw(ui, state, actions);
        self.layout_component.draw(ui, state, actions);
    }
}
