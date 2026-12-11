// SPDX-License-Identifier: GPL-2.0-only
//! Interactive Section View creation, Edit Section Properties, Change Arrowhead, and Sketch state.
use super::{base_view_dialog::STYLES, drawing_section_overlay::SectionLinePreview};
use crate::{
    GuiCommandState, GuiDrawingSectionAction, GuiDrawingSectionPropertiesEditRequest,
    GuiDrawingSectionViewRequest, GuiShellAction,
    declarative::view_models::drawing::{
        DEFAULT_SECTION_DEPTH_MM, GuiSectionArrowheadStyle as SectionArrowheadStyle,
        GuiSectionCutEdges as SectionCutEdges, GuiSectionDepthMode as SectionDepthMode,
        GuiSectionMethod as SectionMethod, format_scale, next_section_identifier,
    },
    dockable_window::DockableWindow,
};
use imgui::Ui;

#[path = "section_view_panels.rs"]
mod panels;

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) enum SectionStage {
    #[default]
    Idle,
    SelectParentView,
    DrawCuttingLine {
        points_mm: Vec<[f64; 2]>,
    },
    PickLocation {
        points_mm: Vec<[f64; 2]>,
        preview_center_mm: [f64; 2],
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ArrowheadEnd {
    First,
    Second,
}

#[derive(Default)]
pub(super) struct SectionViewDialog {
    pub(super) drawing: Option<u64>,
    pub(super) dock_state: crate::dockable_lifecycle::DockableState,
    pub(super) props_dock_state: crate::dockable_lifecycle::DockableState,
    pub(super) arrowhead_dock_state: crate::dockable_lifecycle::DockableState,
    pub(super) sketch_dock_state: crate::dockable_lifecycle::DockableState,
    pub(super) stage: SectionStage,
    pub(super) parent_view: Option<String>,
    pub(super) parent_center_mm: [f64; 2],
    pub(super) parent_scale: f64,
    pub(super) editing_props_view: Option<String>,
    pub(super) editing_arrowhead: Option<(String, ArrowheadEnd)>,
    pub(super) editing_sketch: Option<(String, String, Vec<[f64; 2]>)>,
    pub(super) pending_line_menu: bool,
    pub(super) preview_active: bool,
    pub(super) preview_dirty: bool,
    pub(super) identifier: String,
    pub(super) scale: f64,
    pub(super) scale_text: String,
    pub(super) scale_from_base: bool,
    pub(super) style: usize,
    pub(super) style_from_base: bool,
    pub(super) show_label: bool,
    pub(super) reversed: bool,
    pub(super) depth_mode: SectionDepthMode,
    pub(super) depth_text: String,
    pub(super) include_slice: bool,
    pub(super) slice_whole_part: bool,
    pub(super) method: SectionMethod,
    pub(super) cut_edges: SectionCutEdges,
    pub(super) view_projection: SectionMethod,
    pub(super) arrowhead_choice: SectionArrowheadStyle,
}

impl DockableWindow for SectionViewDialog {}

impl SectionViewDialog {
    pub(super) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Section View", &self.dock_state)?;
        registry.register::<Self>("Edit Section Properties", &self.props_dock_state)?;
        registry.register::<Self>("Change Arrowhead", &self.arrowhead_dock_state)?;
        registry.register::<Self>("Drawing Sketch", &self.sketch_dock_state)
    }

    pub(super) fn is_active(&self) -> bool {
        self.stage != SectionStage::Idle
    }

    pub(super) fn needs_frame(&self) -> bool {
        self.is_active()
            || self.editing_props_view.is_some()
            || self.editing_arrowhead.is_some()
            || self.editing_sketch.is_some()
            || self.pending_line_menu
    }

    pub(super) fn status_prompt(&self) -> Option<&'static str> {
        if self.editing_sketch.is_some() {
            return Some("Editing section cutting-line sketch — click Finish Sketch when done");
        }
        match &self.stage {
            SectionStage::Idle => None,
            SectionStage::SelectParentView => {
                Some("Select a view or view sketch to create a section view")
            }
            SectionStage::DrawCuttingLine { points_mm } if points_mm.len() < 2 => {
                Some("Click section line endpoints on the parent view")
            }
            SectionStage::DrawCuttingLine { .. } => {
                Some("Click additional points or right-click and choose Continue")
            }
            SectionStage::PickLocation { .. } => Some("Select view location for section view"),
        }
    }

    pub(super) fn preview_line(&self) -> Option<SectionLinePreview<'_>> {
        if let Some((_, _, pts)) = &self.editing_sketch {
            return Some(SectionLinePreview {
                points_mm: pts,
                identifier: &self.identifier,
                show_indicators: false,
                reversed: self.reversed,
                sketch_edit: true,
            });
        }
        match &self.stage {
            SectionStage::DrawCuttingLine { points_mm } if !points_mm.is_empty() => {
                Some(SectionLinePreview {
                    points_mm,
                    identifier: &self.identifier,
                    show_indicators: false,
                    reversed: self.reversed,
                    sketch_edit: false,
                })
            }
            SectionStage::PickLocation { points_mm, .. } => Some(SectionLinePreview {
                points_mm,
                identifier: &self.identifier,
                show_indicators: true,
                reversed: self.reversed,
                sketch_edit: false,
            }),
            _ => None,
        }
    }

    pub(super) fn start(&mut self, state: &GuiCommandState) {
        self.close_subdialogs();
        self.drawing = state.document;
        self.parent_view = None;
        self.stage = SectionStage::SelectParentView;
        self.dock_state.set_open(false);
        self.preview_dirty = false;
    }

    pub(super) fn select_parent(&mut self, state: &GuiCommandState, parent_name: &str) {
        let Some(drawing_id) = state.document else {
            return;
        };
        let Some(drawing) = state.drawing_documents.get(&drawing_id) else {
            return;
        };
        let sheet = &drawing.sheets()[drawing.active_sheet()];
        let Some(parent) = sheet.views.iter().find(|v| v.name == parent_name) else {
            return;
        };
        self.close_subdialogs();
        self.drawing = Some(drawing_id);
        self.parent_view = Some(parent.name.clone());
        self.parent_center_mm = [parent.center_x_mm, parent.center_y_mm];
        self.parent_scale = parent.scale;
        self.identifier = next_section_identifier(
            sheet
                .views
                .iter()
                .filter_map(|v| v.section.as_ref().map(|s| s.identifier.as_str())),
        );
        self.scale = parent.scale;
        self.scale_text = format_scale(self.scale);
        self.scale_from_base = true;
        self.style = super::base_view_tabs::style_index(parent.style);
        self.style_from_base = true;
        self.show_label = true;
        self.reversed = false;
        self.depth_mode = SectionDepthMode::Full;
        self.depth_text = format!("{DEFAULT_SECTION_DEPTH_MM:.1}");
        self.include_slice = false;
        self.slice_whole_part = false;
        self.method = SectionMethod::Projected;
        self.cut_edges = SectionCutEdges::Smooth;
        self.view_projection = SectionMethod::Projected;
        self.stage = SectionStage::DrawCuttingLine {
            points_mm: Vec::new(),
        };
        self.dock_state.set_open(false);
    }

    pub(super) fn handle_sheet_click(
        &mut self,
        sheet_mm: [f64; 2],
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        match &mut self.stage {
            SectionStage::DrawCuttingLine { points_mm } => {
                points_mm.push(sheet_mm);
            }
            SectionStage::PickLocation { points_mm, .. } => {
                let pts = points_mm.clone();
                self.commit_create(pts, sheet_mm, state, actions);
            }
            SectionStage::Idle | SectionStage::SelectParentView => {}
        }
    }

    pub(super) fn request_line_menu(&mut self) {
        if let SectionStage::DrawCuttingLine { points_mm } = &self.stage
            && points_mm.len() >= 2
        {
            self.pending_line_menu = true;
        }
    }

    pub(super) fn update_hover(&mut self, sheet_mm: [f64; 2]) {
        if let SectionStage::PickLocation {
            preview_center_mm, ..
        } = &mut self.stage
            && (preview_center_mm[0] - sheet_mm[0]).hypot(preview_center_mm[1] - sheet_mm[1]) > 2.0
        {
            *preview_center_mm = sheet_mm;
            self.preview_dirty = true;
        }
    }

    pub(super) fn open_edit_properties(&mut self, state: &GuiCommandState, view_name: &str) {
        let Some((drawing_id, spec)) = find_section_spec(state, view_name) else {
            return;
        };
        self.close_subdialogs();
        self.stage = SectionStage::Idle;
        self.dock_state.set_open(false);
        self.drawing = Some(drawing_id);
        self.editing_props_view = Some(view_name.to_owned());
        self.depth_mode = spec.depth_mode;
        self.depth_text = format!("{:.1}", spec.depth_distance_mm);
        self.include_slice = spec.include_slice;
        self.slice_whole_part = spec.slice_whole_part;
        self.method = spec.method;
        self.cut_edges = spec.cut_edges;
        self.props_dock_state.set_open(true);
    }

    pub(super) fn open_change_arrowhead(
        &mut self,
        state: &GuiCommandState,
        view_name: &str,
        end: ArrowheadEnd,
    ) {
        let Some((drawing_id, spec)) = find_section_spec(state, view_name) else {
            return;
        };
        self.close_subdialogs();
        self.stage = SectionStage::Idle;
        self.dock_state.set_open(false);
        self.drawing = Some(drawing_id);
        self.editing_arrowhead = Some((view_name.to_owned(), end));
        self.arrowhead_choice = match end {
            ArrowheadEnd::First => spec.first_arrowhead,
            ArrowheadEnd::Second => spec.second_arrowhead,
        };
        self.arrowhead_dock_state.set_open(true);
    }

    pub(super) fn open_edit_sketch(&mut self, state: &GuiCommandState, view_name: &str) {
        let Some(drawing_id) = state.document else {
            return;
        };
        let Some(drawing) = state.drawing_documents.get(&drawing_id) else {
            return;
        };
        let sheet = &drawing.sheets()[drawing.active_sheet()];
        let Some(view) = sheet.views.iter().find(|v| v.name == view_name) else {
            return;
        };
        let Some(spec) = view.section.as_ref() else {
            return;
        };
        let parent_center = view
            .parent_view
            .as_deref()
            .and_then(|p| sheet.views.iter().find(|v| v.name == p))
            .map_or([0., 0.], |p| [p.center_x_mm, p.center_y_mm]);
        let sheet_pts: Vec<[f64; 2]> = spec
            .line_points_mm
            .iter()
            .map(|p| [parent_center[0] + p[0], parent_center[1] + p[1]])
            .collect();
        self.close_subdialogs();
        self.stage = SectionStage::Idle;
        self.dock_state.set_open(false);
        self.drawing = Some(drawing_id);
        self.identifier = spec.identifier.clone();
        self.editing_sketch = Some((view.name.clone(), spec.sketch_name.clone(), sheet_pts));
        self.sketch_dock_state.set_open(true);
    }

    pub(super) fn cancel(&mut self, actions: &mut Vec<GuiShellAction>) {
        self.stage = SectionStage::Idle;
        self.parent_view = None;
        self.pending_line_menu = false;
        self.dock_state.set_open(false);
        self.clear_preview(actions);
    }

    fn close_subdialogs(&mut self) {
        self.editing_props_view = None;
        self.editing_arrowhead = None;
        self.editing_sketch = None;
        self.props_dock_state.set_open(false);
        self.arrowhead_dock_state.set_open(false);
        self.sketch_dock_state.set_open(false);
    }

    fn clear_preview(&mut self, actions: &mut Vec<GuiShellAction>) {
        self.preview_dirty = false;
        if self.preview_active {
            actions.push(GuiShellAction::DrawingSection(
                GuiDrawingSectionAction::Preview(None),
            ));
            self.preview_active = false;
        }
    }

    pub(super) fn sync_before_docking(
        &mut self,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.drawing != state.document
            || state.document_type != Some(oblikovati_api::types::DOCUMENT_DRAWING)
        {
            self.cancel(actions);
            self.close_subdialogs();
        }
    }

    pub(super) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.sync_before_docking(state, actions);
        self.draw_line_menu_popup(ui, actions);
        self.draw_create_dialog(ui, actions);
        self.draw_properties_dialog(ui, state, actions);
        self.draw_arrowhead_dialog(ui, state, actions);
        self.draw_sketch_dialog(ui);
        self.sync_preview(state, actions);
    }

    fn sync_preview(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        if !self.preview_dirty {
            return;
        }
        self.preview_dirty = false;
        let SectionStage::PickLocation {
            points_mm,
            preview_center_mm,
        } = self.stage.clone()
        else {
            return;
        };
        if let Some(req) = self.build_request(points_mm, preview_center_mm) {
            let action = GuiShellAction::DrawingSection(GuiDrawingSectionAction::Preview(Some(
                Box::new(req),
            )));
            if action.dispatchable(state) {
                actions.push(action);
                self.preview_active = true;
            }
        }
    }

    fn build_request(
        &self,
        sheet_points_mm: Vec<[f64; 2]>,
        center: [f64; 2],
    ) -> Option<GuiDrawingSectionViewRequest> {
        let drawing = self.drawing?;
        let parent_view = self.parent_view.clone()?;
        let line_points_mm: Vec<[f64; 2]> = sheet_points_mm
            .into_iter()
            .map(|p| {
                [
                    p[0] - self.parent_center_mm[0],
                    p[1] - self.parent_center_mm[1],
                ]
            })
            .collect();
        let depth_distance_mm =
            parse_positive_mm(&self.depth_text).unwrap_or(DEFAULT_SECTION_DEPTH_MM);
        Some(GuiDrawingSectionViewRequest {
            drawing,
            parent_view,
            identifier: if self.identifier.trim().is_empty() {
                "A".into()
            } else {
                self.identifier.trim().to_owned()
            },
            scale: if self.scale_from_base {
                self.parent_scale
            } else {
                self.scale
            },
            style: if self.style_from_base {
                "fromBase".into()
            } else {
                STYLES[self.style].1.into()
            },
            show_label: self.show_label,
            line_points_mm,
            center,
            reversed: self.reversed,
            show_entire_line: true,
            depth_mode: self.depth_mode,
            depth_distance_mm,
            include_slice: self.include_slice,
            slice_whole_part: self.include_slice && self.slice_whole_part,
            method: self.method,
            cut_edges: self.cut_edges,
            view_projection: self.view_projection,
            first_arrowhead: SectionArrowheadStyle::ByStyle,
            second_arrowhead: SectionArrowheadStyle::ByStyle,
            scale_from_base: self.scale_from_base,
        })
    }

    fn commit_create(
        &mut self,
        sheet_points_mm: Vec<[f64; 2]>,
        location_mm: [f64; 2],
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if let Some(req) = self.build_request(sheet_points_mm, location_mm) {
            let action =
                GuiShellAction::DrawingSection(GuiDrawingSectionAction::Create(Box::new(req)));
            if action.dispatchable(state) {
                actions.push(action);
            }
        }
        self.cancel(actions);
    }
}

pub(super) fn empty_props_edit(
    drawing: u64,
    view_name: String,
) -> GuiDrawingSectionPropertiesEditRequest {
    GuiDrawingSectionPropertiesEditRequest {
        drawing,
        view_name,
        reversed: None,
        show_entire_line: None,
        depth_mode: None,
        depth_distance_mm: None,
        include_slice: None,
        slice_whole_part: None,
        method: None,
        cut_edges: None,
        view_projection: None,
        first_arrowhead: None,
        second_arrowhead: None,
        line_points_mm: None,
    }
}

fn find_section_spec(
    state: &GuiCommandState,
    view_name: &str,
) -> Option<(
    u64,
    crate::declarative::view_models::drawing::GuiDrawingSectionSpec,
)> {
    let drawing_id = state.document?;
    let drawing = state.drawing_documents.get(&drawing_id)?;
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    let view = sheet.views.iter().find(|v| v.name == view_name)?;
    Some((drawing_id, view.section.clone()?))
}

pub(super) fn parse_positive_mm(text: &str) -> Option<f64> {
    let cleaned = text.trim().trim_end_matches("mm").trim();
    let value: f64 = cleaned.parse().ok()?;
    (value.is_finite() && value > 0.0).then_some(value)
}
