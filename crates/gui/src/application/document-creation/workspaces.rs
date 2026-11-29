// SPDX-License-Identifier: GPL-2.0-only
//! What a drawing or a presentation shows around the viewport once it is created.
use crate::{GuiCommandState, GuiShellAction};
use imgui::{Condition, Ui};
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
#[path = "break_view_dialog.rs"]
mod break_view_dialog;
#[path = "detail_view_dialog.rs"]
mod detail_view_dialog;
#[path = "drawing_border_zones.rs"]
mod drawing_border_zones;
#[path = "drawing_break_overlay.rs"]
mod drawing_break_overlay;
#[path = "drawing_detail_overlay.rs"]
mod drawing_detail_overlay;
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
#[path = "drawing_view_labels.rs"]
mod drawing_view_labels;
#[path = "insert_dialog.rs"]
mod insert_dialog;
#[path = "section_view_dialog.rs"]
mod section_view_dialog;
#[path = "projected_view_tool.rs"]
mod projected_view_tool;
use insert_dialog::InsertDialog;

/// An A3 landscape sheet: the built-in drawing template's only format.
#[cfg(test)]
const SHEET_RATIO: f32 = 420. / 297.;
const SHEET_MARGIN: f32 = 12.;
pub(super) const SHEET_COLOR: [f32; 4] = [248. / 255., 249. / 255., 251. / 255., 1.];
pub(super) const LINE_COLOR: [f32; 4] = [0.1, 0.1, 0.12, 1.];
const SNAPSHOT_WIDTH: f32 = 220.;
const STORYBOARD_HEIGHT: f32 = 128.;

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
        self.assembly_place.register_dockable(registry)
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
        self.assembly_place.sync_before_docking(state, actions);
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
        self.break_view.start(state);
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
                let overlays = SheetOverlays {
                    detail_fence: self.detail_view.preview_fence(),
                    section_line: self.section_view.preview_line(),
                    break_guide: self.break_view.preview_guide(),
                    highlighted_break: highlighted,
                    selected_view: self.selected_drawing_view.as_deref(),
                };
                draw_active_sheet_with_preview(ui, state, area, overlays);
                self.sheet_interaction.handle(
                    ui, state, area, &mut self.base_view, &mut self.projected_view,
                    &mut self.auxiliary_view, &mut self.detail_view, &mut self.section_view,
                    &mut self.break_view, actions,
                );
            }
            Some(DOCUMENT_PRESENTATION) => presentation_panels(ui, area),
            _ => {}
        }
        self.insert.panel(ui);
        self.base_view.panel(ui, state, actions);
        self.projected_view.panel(ui, state, actions);
        self.auxiliary_view.panel(ui, state, actions);
        self.detail_view.panel(ui, state, actions);
        self.section_view.panel(ui, state, actions);
        self.break_view.panel(ui, state, actions);
        self.assembly_place.panel(ui, state, actions);
    }
}
fn active_name(state: &GuiCommandState) -> &str {
    state
        .documents
        .iter()
        .find(|row| Some(row.id) == state.document)
        .map_or("", |row| row.name.as_str())
}

#[derive(Default)]
struct SheetOverlays<'a> {
    detail_fence: Option<([f64; 2], [f64; 2], oblikovati_model::drawing::DetailFenceShape, &'a str)>,
    section_line: Option<drawing_section_overlay::SectionLinePreview<'a>>,
    break_guide: Option<drawing_break_overlay::BreakGuidePreview<'a>>,
    highlighted_break: Option<(&'a str, &'a str)>,
    selected_view: Option<&'a str>,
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
    let Some(id) = state.document else { return false };
    let Some(drawing) = state.drawing_documents.get(&id) else { return false };
    sheet_on_list(
        ui, &ui.get_background_draw_list(), active_name(state), area,
        drawing, state.drawing_projections.get(&id), sheet_color(ui), overlays,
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
        sheet_on_list(
            ui, &ui.get_window_draw_list(), name, area, drawing, projection,
            sheet_color(ui), SheetOverlays::default(),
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
#[allow(clippy::too_many_arguments)]
fn sheet_on_list(
    ui: &Ui,
    list: &imgui::DrawListMut<'_>,
    name: &str,
    area: WorkspaceArea,
    drawing: &oblikovati_model::drawing::DrawingDocument,
    projection: Option<&crate::GuiDrawingProjection>,
    paper: [f32; 4],
    overlays: SheetOverlays<'_>,
) {
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    let Ok(dimensions) = sheet.dimensions_mm() else {
        return;
    };
    let (minimum, maximum) = sheet_rectangle(area, dimensions);
    let area_clip = [[area.left, area.top], [area.right, area.bottom]];
    list.add_rect(minimum, maximum, paper).filled(true).build();
    let (border_minimum, border_maximum) = drawing_view_labels::sheet_inner_bounds(
        minimum,
        maximum,
        dimensions,
        sheet.border_margins_mm(),
    );
    let zoned = sheet.border_h_zones > 0;
    if zoned {
        drawing_border_zones::draw(ui, list, sheet, [minimum, maximum], [border_minimum, border_maximum]);
    }
    if let Some(projection) = projection {
        drawing_lines::draw(
            ui, list, projection, area_clip, minimum, maximum, dimensions,
            drawing.standard_style().visible_line_mm,
        );
        drawing_sheet_interaction::DrawingSheetInteraction::draw_preview_decorations(
            list, projection, minimum, maximum, dimensions,
        );
    }
    drawing_projected_overlay::draw(
        list, &sheet.views, projection, overlays.selected_view, area_clip, [minimum, maximum], dimensions,
    );
    list.with_clip_rect_intersect(area_clip[0], area_clip[1], || {
        drawing_detail_overlay::draw(ui, list, &sheet.views, overlays.detail_fence, [minimum, maximum], dimensions);
        drawing_section_overlay::draw(ui, list, &sheet.views, overlays.section_line, [minimum, maximum], dimensions);
        drawing_break_overlay::draw(
            list, &sheet.views, projection, overlays.break_guide, overlays.highlighted_break,
            [minimum, maximum], dimensions,
        );
    });
    drawing_view_labels::draw(
        ui, list, &sheet.views, &sheet.annotations, projection, area_clip, [minimum, maximum], dimensions,
    );
    drawing_markup::draw(ui, list, &sheet.annotations, projection, [minimum, maximum], dimensions);
    list.with_clip_rect_intersect(minimum, maximum, || {
        for table in sheet.annotations.iter().filter_map(
            oblikovati_model::drawing::DrawingAnnotationDefinition::authored_table_presentation,
        ) {
            drawing_lines::draw_table(ui, list, &table, [minimum, maximum], dimensions);
        }
    });
    if sheet.border {
        list.add_rect(border_minimum, border_maximum, LINE_COLOR)
            .build();
    }
    drawing_view_labels::draw_title_block(
        list,
        name,
        drawing,
        projection,
        paper,
        zoned,
        [border_minimum, border_maximum],
    );
}
fn presentation_panels(ui: &Ui, area: WorkspaceArea) {
    let snapshot_x = area.right - SNAPSHOT_WIDTH;
    fixed_panel(
        ui,
        "Snapshot Views",
        [snapshot_x, area.top],
        [SNAPSHOT_WIDTH, area.bottom - area.top],
        "No snapshots",
    );
    fixed_panel(
        ui,
        "Storyboard",
        [area.left, area.bottom - STORYBOARD_HEIGHT],
        [snapshot_x - area.left - 8., STORYBOARD_HEIGHT],
        "Storyboard1: no actions",
    );
}
fn fixed_panel(ui: &Ui, title: &str, position: [f32; 2], size: [f32; 2], empty: &str) {
    crate::widget_abi::window_geometry(ui, position, size, Condition::Always);
    ui.window(title)
        // `flags` replaces the flags set so far, so it comes first.
        .flags(imgui::WindowFlags::NO_DOCKING | imgui::WindowFlags::NO_FOCUS_ON_APPEARING)
        .movable(false)
        .resizable(false)
        .collapsible(false)
        .build(|| ui.text_disabled(empty));
}
#[cfg(test)]
use drawing_view_labels::{sheet_inner_bounds, title_bounds};
#[cfg(test)]
#[path = "../../../tests/application/document-creation/workspaces.rs"]
mod tests;
