// SPDX-License-Identifier: GPL-2.0-only
//! What a drawing or a presentation shows around the viewport once it is created.
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_api::types::{DOCUMENT_DRAWING, DOCUMENT_PRESENTATION};
#[path = "assembly_place_dialog.rs"]
mod assembly_place_dialog;
#[path = "auxiliary_view_dialog.rs"]
mod auxiliary_view_dialog;
#[path = "base_view_dialog.rs"]
mod base_view_dialog;
#[path = "base_view_modals.rs"]
mod base_view_modals;
#[path = "base_view_tabs.rs"]
mod base_view_tabs;
#[path = "break_out_dialog.rs"]
mod break_out_dialog;
#[path = "break_view_dialog.rs"]
mod break_view_dialog;
#[path = "crop_view_tool.rs"]
mod crop_view_tool;
#[path = "detail_view_dialog.rs"]
mod detail_view_dialog;
#[path = "drawing_border_zones.rs"]
mod drawing_border_zones;
#[path = "drawing_break_out_overlay.rs"]
mod drawing_break_out_overlay;
#[path = "drawing_break_overlay.rs"]
mod drawing_break_overlay;
#[path = "drawing_crop_overlay.rs"]
mod drawing_crop_overlay;
#[path = "drawing_detail_overlay.rs"]
mod drawing_detail_overlay;
#[path = "drawing-dimension/mod.rs"]
pub(crate) mod drawing_dimension;
#[path = "drawing_lines.rs"]
mod drawing_lines;
#[path = "drawing_markup.rs"]
mod drawing_markup;
#[path = "drawing_projected_overlay.rs"]
mod drawing_projected_overlay;
#[path = "drawing_section_overlay.rs"]
mod drawing_section_overlay;
#[path = "drawing_sheet_hit_test.rs"]
mod drawing_sheet_hit_test;
#[path = "drawing_sheet_interaction.rs"]
mod drawing_sheet_interaction;
#[path = "drawing-sheets/mod.rs"]
pub(crate) mod drawing_sheets;
#[path = "drawing_sketch_tool.rs"]
mod drawing_sketch_tool;
#[path = "drawing_slice_overlay.rs"]
mod drawing_slice_overlay;
use drawing_break_overlay::SheetOverlays;
#[path = "drawing_view_labels.rs"]
mod drawing_view_labels;
#[path = "insert_dialog.rs"]
mod insert_dialog;
#[path = "overlay_view_dialog.rs"]
mod overlay_view_dialog;
#[path = "presentation_panels.rs"]
mod presentation_panels;
#[path = "projected_view_tool.rs"]
mod projected_view_tool;
#[path = "section_view_dialog.rs"]
mod section_view_dialog;
#[path = "slice_view_dialog.rs"]
mod slice_view_dialog;
use insert_dialog::InsertDialog;

/// An A3 landscape sheet: the built-in drawing template's only format.
#[cfg(test)]
const SHEET_RATIO: f32 = 420. / 297.;
const SHEET_MARGIN: f32 = 12.;
pub(super) const SHEET_COLOR: [f32; 4] = [248. / 255., 249. / 255., 251. / 255., 1.];
pub(super) const LINE_COLOR: [f32; 4] = [0.1, 0.1, 0.12, 1.];

/// The screen area around the viewport that a workspace may use.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct WorkspaceArea {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}
impl WorkspaceArea {
    /// Convert the available logical area to a contained physical framebuffer rectangle.
    /// Example: `area.framebuffer_region([2., 2.], [1440, 900])` for fit navigation.
    pub(crate) fn framebuffer_region(self, scale: [f32; 2], extent: [u32; 2]) -> Option<[u32; 4]> {
        let x = |value: f32| (value * scale[0]).clamp(0., extent[0] as f32);
        let y = |value: f32| (value * scale[1]).clamp(0., extent[1] as f32);
        let region = [
            x(self.left).ceil() as u32,
            y(self.top).ceil() as u32,
            x(self.right).floor() as u32,
            y(self.bottom).floor() as u32,
        ];
        (region[0] < region[2] && region[1] < region[3]).then_some(region)
    }
}
pub(crate) struct DocumentWorkspaces {
    insert: InsertDialog,
    base_view: base_view_dialog::BaseViewDialog,
    projected_view: projected_view_tool::ProjectedViewTool,
    auxiliary_view: auxiliary_view_dialog::AuxiliaryViewDialog,
    detail_view: detail_view_dialog::DetailViewDialog,
    section_view: section_view_dialog::SectionViewDialog,
    break_view: break_view_dialog::BreakViewDialog,
    pub(crate) crop_tools: crop_view_tool::DrawingCropTools,
    sheet_interaction: drawing_sheet_interaction::DrawingSheetInteraction,
    assembly_place: assembly_place_dialog::AssemblyPlaceDialog,
    selected_drawing_view: Option<String>,
    highlighted_drawing_break: Option<(String, String)>,
    expecting_presentation: bool,
    last_document: Option<u64>,
}
impl Default for DocumentWorkspaces {
    fn default() -> Self {
        Self {
            insert: InsertDialog::new(),
            base_view: Default::default(),
            projected_view: Default::default(),
            auxiliary_view: Default::default(),
            detail_view: Default::default(),
            section_view: Default::default(),
            break_view: Default::default(),
            crop_tools: Default::default(),
            sheet_interaction: Default::default(),
            assembly_place: Default::default(),
            selected_drawing_view: None,
            highlighted_drawing_break: None,
            expecting_presentation: false,
            last_document: None,
        }
    }
}
impl DocumentWorkspaces {
    pub(crate) fn register_dockables(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        self.base_view.register_dockable(registry)?;
        self.auxiliary_view.register_dockable(registry)?;
        self.detail_view.register_dockable(registry)?;
        self.section_view.register_dockable(registry)?;
        self.break_view.register_dockable(registry)?;
        self.crop_tools.register_dockable(registry)
    }
    pub(crate) fn sync_before_docking(
        &mut self,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.base_view.sync_before_docking(state, actions);
        self.projected_view.sync_before_docking(state, actions);
        self.auxiliary_view.sync_before_docking(state, actions);
        self.detail_view.sync_before_docking(state);
        self.section_view.sync_before_docking(state, actions);
        self.break_view.sync_before_docking(state);
        self.crop_tools.sync_before_docking(state);
        self.assembly_place.sync_before_docking(state);
    }
    pub(crate) fn set_selected_drawing_view(&mut self, view: Option<&str>) {
        self.selected_drawing_view = view.map(str::to_owned);
    }
    pub(crate) fn set_highlighted_drawing_break(&mut self, target: Option<(String, String)>) {
        self.highlighted_drawing_break = target;
    }
    pub(crate) fn selected_drawing_view(&self) -> Option<&str> {
        self.selected_drawing_view.as_deref()
    }
    pub(crate) fn request_assembly_place(&mut self) {
        self.assembly_place.request();
    }
    pub(crate) fn request_base_view(&mut self) {
        self.detail_view.cancel();
        self.base_view.request();
    }
    pub(crate) fn request_projected_view(
        &mut self,
        state: &GuiCommandState,
        selected_view: Option<&str>,
    ) {
        self.detail_view.cancel();
        self.projected_view.start_from_ribbon(state, selected_view);
    }
    pub(crate) fn request_view_alignment(
        &mut self,
        state: &GuiCommandState,
        view_name: &str,
        mode: crate::GuiDrawingViewAlignmentMode,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.detail_view.cancel();
        self.projected_view
            .start_alignment(state, view_name, mode, actions);
    }
    pub(crate) fn request_auxiliary_view(&mut self, state: &GuiCommandState) {
        self.detail_view.cancel();
        self.auxiliary_view.request(state);
    }
    pub(crate) fn request_detail_view(&mut self) {
        self.detail_view.start(&GuiCommandState {
            document: self.last_document,
            ..Default::default()
        });
    }
    pub(crate) fn request_section_view(&mut self, state: &GuiCommandState) {
        self.detail_view.cancel();
        self.break_view.cancel();
        self.section_view.start(state);
    }
    pub(crate) fn request_break_view(&mut self, state: &GuiCommandState) {
        self.detail_view.cancel();
        self.crop_tools.cancel_all();
        self.break_view.start(state);
    }
    pub(crate) fn request_crop_view(
        &mut self,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.detail_view.cancel();
        self.break_view.cancel();
        self.crop_tools.break_out.cancel();
        self.crop_tools.drawing_sketch.cancel();
        let sketch = self
            .crop_tools
            .selected_sketch
            .as_ref()
            .map(|(v, s)| (v.as_str(), s.as_str()));
        self.crop_tools.crop_view.start(state, sketch, actions);
    }
    pub(crate) fn request_break_out(&mut self, state: &GuiCommandState) {
        self.detail_view.cancel();
        self.break_view.cancel();
        self.crop_tools.crop_view.cancel();
        self.crop_tools.slice_view.cancel();
        self.crop_tools.drawing_sketch.cancel();
        let sketch = self
            .crop_tools
            .selected_sketch
            .as_ref()
            .map(|(v, s)| (v.as_str(), s.as_str()));
        self.crop_tools.break_out.start(state, sketch);
    }
    pub(crate) fn request_slice_view(&mut self, state: &GuiCommandState) {
        self.detail_view.cancel();
        self.break_view.cancel();
        self.crop_tools.cancel_all();
        let selected = self.selected_drawing_view.as_deref();
        self.crop_tools.slice_view.start(state, selected);
    }
    pub(crate) fn request_overlay_view(&mut self, state: &GuiCommandState) {
        self.detail_view.cancel();
        self.break_view.cancel();
        self.crop_tools.cancel_all();
        self.crop_tools.overlay_view.start(state);
    }
    pub(crate) fn request_drawing_sketch(&mut self, state: &GuiCommandState) {
        self.detail_view.cancel();
        self.break_view.cancel();
        self.crop_tools.crop_view.cancel();
        let selected = self.selected_drawing_view.as_deref();
        self.crop_tools.drawing_sketch.start(state, selected);
    }
    pub(crate) fn open_edit_drawing_break(
        &mut self,
        state: &GuiCommandState,
        view_name: &str,
        break_name: &str,
    ) {
        self.detail_view.cancel();
        self.break_view.open_edit(state, view_name, break_name);
    }
    pub(crate) fn open_edit_drawing_view(&mut self, state: &GuiCommandState, view_name: &str) {
        self.detail_view.cancel();
        self.base_view.open_edit(state, view_name);
    }
    pub(crate) fn status_prompt(&self) -> Option<&'static str> {
        self.projected_view
            .status_prompt()
            .or_else(|| self.auxiliary_view.status_prompt())
            .or_else(|| self.detail_view.status_prompt())
            .or_else(|| self.section_view.status_prompt())
            .or_else(|| self.break_view.status_prompt())
            .or_else(|| self.crop_tools.status_prompt())
    }
    pub(crate) fn take_selected_drawing_view(&mut self) -> Option<String> {
        self.sheet_interaction.take_selected_view()
    }
    /// Open the assembly chooser; example: the ribbon's Insert Model button.
    pub(crate) fn request_insert(&mut self) {
        self.insert.request();
    }
    /// A new presentation asks for its model at once, so the chooser's Create is remembered.
    pub(crate) fn note_created(&mut self, actions: &[GuiShellAction]) {
        self.expecting_presentation |= actions.iter().any(|action| {
            let kind = match action {
                GuiShellAction::CreateDocument(template) => template.kind,
                GuiShellAction::CreateProjectTemplate(template) => template.kind,
                _ => return false,
            };
            kind == super::templates::GuiTemplateKind::Presentation
        });
    }
    pub(crate) fn needs_frame(&self) -> bool {
        self.expecting_presentation
            || self.insert.opening
            || self.base_view.needs_frame()
            || self.projected_view.needs_frame()
            || self.auxiliary_view.needs_frame()
            || self.detail_view.needs_frame()
            || self.section_view.needs_frame()
            || self.break_view.needs_frame()
            || self.crop_tools.needs_frame()
            || self.assembly_place.needs_frame()
    }
    /// Draw the active document's surroundings; example: `workspaces.panel(ui, &state, area)`.
    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        area: WorkspaceArea,
        detached: bool,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let created = state.document != self.last_document;
        self.last_document = state.document;
        let presentation = state.document_type == Some(DOCUMENT_PRESENTATION);
        if created && presentation && std::mem::take(&mut self.expecting_presentation) {
            self.insert.request();
        }
        match state.document_type {
            Some(DOCUMENT_DRAWING) if !detached => {
                let highlighted = self
                    .highlighted_drawing_break
                    .as_ref()
                    .map(|(v, b)| (v.as_str(), b.as_str()));
                let sketch_overlay = state
                    .document
                    .and_then(|id| state.drawing_documents.get(&id))
                    .and_then(|doc| {
                        self.crop_tools
                            .drawing_sketch
                            .overlay(&doc.sheets()[doc.active_sheet()].views)
                    });
                let break_out_preview = state
                    .document
                    .and_then(|id| state.drawing_documents.get(&id))
                    .and_then(|doc| {
                        self.crop_tools
                            .break_out
                            .preview_overlay(&doc.sheets()[doc.active_sheet()].views)
                    });
                let overlays = SheetOverlays {
                    detail_fence: self.detail_view.preview_fence(),
                    section_line: self.section_view.preview_line(),
                    break_guide: self.break_view.preview_guide(),
                    highlighted_break: highlighted,
                    break_out_preview,
                    crop_rect: self.crop_tools.crop_view.preview_rect(),
                    highlighted_crop: self.crop_tools.highlighted_crop.as_deref(),
                    sketch_overlay,
                    selected_view: self.selected_drawing_view.as_deref(),
                    general_dimension: Some(&self.crop_tools.general_dimension),
                };
                draw_active_sheet_with_preview(ui, state, area, overlays);
                self.sheet_interaction.handle(
                    ui,
                    state,
                    area,
                    &mut self.base_view,
                    &mut self.projected_view,
                    &mut self.auxiliary_view,
                    &mut self.detail_view,
                    &mut self.section_view,
                    &mut self.break_view,
                    &mut self.crop_tools,
                    actions,
                );
            }
            Some(DOCUMENT_PRESENTATION) => presentation_panels::draw(ui, area),
            _ => {}
        }
        self.insert.panel(ui);
        self.base_view.panel(ui, state, actions);
        self.projected_view.panel(ui, state, actions);
        self.auxiliary_view.panel(ui, state, actions);
        self.detail_view.panel(ui, state, actions);
        self.section_view.panel(ui, state, actions);
        self.break_view.panel(ui, state, actions);
        self.crop_tools.panel(ui, state, actions);
        self.assembly_place.panel(ui, state, actions);
        let menu =
            crate::assembly_placement::context_menu::assembly_canvas_menu(ui, state, area, actions);
        if menu.request_place {
            self.assembly_place.request();
        }
    }
}
fn active_name(state: &GuiCommandState) -> &str {
    state
        .documents
        .iter()
        .find(|row| Some(row.id) == state.document)
        .map_or("", |row| row.name.as_str())
}

pub(crate) fn draw_active_sheet(ui: &Ui, state: &GuiCommandState, area: WorkspaceArea) -> bool {
    draw_active_sheet_with_preview(ui, state, area, SheetOverlays::default())
}
fn draw_active_sheet_with_preview(
    ui: &Ui,
    state: &GuiCommandState,
    area: WorkspaceArea,
    overlays: SheetOverlays<'_>,
) -> bool {
    let Some(id) = state.document else {
        return false;
    };
    let Some(drawing) = state.drawing_documents.get(&id) else {
        return false;
    };
    drawing_break_overlay::sheet_on_list(
        ui,
        &ui.get_background_draw_list(),
        active_name(state),
        area,
        drawing,
        state.drawing_projections.get(&id),
        sheet_color(ui),
        overlays,
    );
    true
}
/// The largest sheet of the template's ratio inside the area, centred.
pub(super) fn sheet_rectangle(area: WorkspaceArea, dimensions: [f64; 2]) -> ([f32; 2], [f32; 2]) {
    let ratio = dimensions[0] / dimensions[1];
    let available = [
        (area.right - area.left - 2. * SHEET_MARGIN).max(1.),
        (area.bottom - area.top - 2. * SHEET_MARGIN).max(1.),
    ];
    let width = f64::from(available[0]).min(f64::from(available[1]) * ratio);
    let height = width / ratio;
    let width = (width as f32).max(f32::MIN_POSITIVE);
    let height = (height as f32).max(f32::MIN_POSITIVE);
    let minimum = [
        area.left + (area.right - area.left - width) * 0.5,
        area.top + (area.bottom - area.top - height) * 0.5,
    ];
    (minimum, [minimum[0] + width, minimum[1] + height])
}
/// Draw a sheet with room for its bottom tab. Example: when a drawing is detached.
pub(crate) fn draw_sheet_in_window(
    ui: &Ui,
    name: &str,
    drawing: &oblikovati_model::drawing::DrawingDocument,
    projection: Option<&crate::GuiDrawingProjection>,
) {
    let minimum = ui.cursor_screen_pos();
    let [width, available_height] = ui.content_region_avail();
    let tab_height = ui.frame_height_with_spacing();
    let height = (available_height - tab_height).max(0.);
    let area = WorkspaceArea {
        left: minimum[0],
        top: minimum[1],
        right: minimum[0] + width,
        bottom: minimum[1] + height,
    };
    if height > 0. {
        drawing_break_overlay::sheet_on_list(
            ui,
            &ui.get_window_draw_list(),
            name,
            area,
            drawing,
            projection,
            sheet_color(ui),
            SheetOverlays::default(),
        );
    }
    ui.dummy([0., height]);
}
fn sheet_color(ui: &Ui) -> [f32; 4] {
    if ui.style_color(imgui::StyleColor::WindowBg)[0] > 0.5 {
        [1.; 4]
    } else {
        SHEET_COLOR
    }
}
#[cfg(test)]
use drawing_view_labels::{sheet_inner_bounds, title_bounds};
#[cfg(test)]
#[path = "../../../tests/application/document-creation/workspaces.rs"]
mod tests;
