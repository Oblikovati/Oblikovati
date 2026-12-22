// SPDX-License-Identifier: GPL-2.0-only
//! Interactive drawing sheet overlays: preview boundary, directional markers, double-click edit, and view menus.
use super::auxiliary_view_dialog::AuxiliaryViewDialog;
use super::base_view_dialog::BaseViewDialog;
use super::break_view_dialog::{BreakStage, BreakViewDialog};
use super::detail_view_dialog::{DetailStage, DetailViewDialog};
use super::drawing_lines::screen_point;
use super::drawing_sheet_hit_test::{
    handle_auxiliary_sheet_input, hit_test_detail_fence, hit_test_section_line, hit_test_view,
    screen_to_sheet_mm,
};
use super::projected_view_tool::{ProjectedStage, ProjectedViewTool};
use super::section_view_dialog::{SectionStage, SectionViewDialog};
use super::{WorkspaceArea, sheet_rectangle};
use crate::{GuiCommandState, GuiDrawingProjection, GuiDrawingViewAlignmentMode, GuiShellAction};
use imgui::{MouseButton, Ui};
use oblikovati_api::types::DRAWING_VIEW_PROJECTED;

const VIEW_MENU_POPUP: &str = "##drawing-view-context-menu";
const FENCE_MENU_POPUP: &str = "##drawing-detail-fence-menu";
const SECTION_LINE_MENU_POPUP: &str = "##drawing-section-line-menu";
const BOUNDARY_COLOR: [f32; 4] = [0.12, 0.56, 0.24, 1.];
const MARKER_FILL: [f32; 4] = [0.16, 0.68, 0.30, 0.92];
const MARKER_OUTLINE: [f32; 4] = [0.06, 0.34, 0.14, 1.];

#[derive(Default)]
pub(super) struct DrawingSheetInteraction {
    context_view: Option<String>,
    context_fence: Option<String>,
    context_section_line: Option<String>,
    selected_view: Option<String>,
}

impl DrawingSheetInteraction {
    pub(super) fn take_selected_view(&mut self) -> Option<String> {
        self.selected_view.take()
    }

    pub(super) fn draw_preview_decorations(
        list: &imgui::DrawListMut<'_>,
        projection: &GuiDrawingProjection,
        minimum: [f32; 2],
        maximum: [f32; 2],
        dimensions: [f64; 2],
    ) {
        if let Some(guide) = projection.auxiliary_guide {
            let e0 = screen_point(guide.edge_start, minimum, maximum, dimensions);
            let e1 = screen_point(guide.edge_end, minimum, maximum, dimensions);
            let a = screen_point(guide.anchor, minimum, maximum, dimensions);
            let c = screen_point(guide.preview_center, minimum, maximum, dimensions);
            list.with_clip_rect_intersect(minimum, maximum, || {
                list.add_line(e0, e1, [0.85, 0.25, 0.12, 1.])
                    .thickness(2.5)
                    .build();
                list.add_line(a, c, BOUNDARY_COLOR).thickness(1.5).build();
            });
        }
        let Some([bmin, bmax]) = projection.preview_bounds_mm else {
            return;
        };
        if !projection.staged_preview_bounds_mm.is_empty() {
            return;
        }
        let top_left = screen_point([bmin[0], bmax[1]], minimum, maximum, dimensions);
        let bottom_right = screen_point([bmax[0], bmin[1]], minimum, maximum, dimensions);
        let pad = 6.;
        let rect_min = [top_left[0] - pad, top_left[1] - pad];
        let rect_max = [bottom_right[0] + pad, bottom_right[1] + pad];
        list.with_clip_rect_intersect(minimum, maximum, || {
            list.add_rect(rect_min, rect_max, BOUNDARY_COLOR)
                .thickness(2.0)
                .build();
            if projection.auxiliary_guide.is_none() {
                draw_directional_markers(list, rect_min, rect_max);
            }
        });
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn handle(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        area: WorkspaceArea,
        base_view: &mut BaseViewDialog,
        projected_view: &mut ProjectedViewTool,
        auxiliary_view: &mut AuxiliaryViewDialog,
        detail_view: &mut DetailViewDialog,
        section_view: &mut SectionViewDialog,
        break_view: &mut BreakViewDialog,
        crop_tools: &mut super::crop_view_tool::DrawingCropTools,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(id) = state.document else {
            return;
        };
        let Some(drawing) = state.drawing_documents.get(&id) else {
            return;
        };
        let sheet = &drawing.sheets()[drawing.active_sheet()];
        let Ok(dimensions) = sheet.dimensions_mm() else {
            return;
        };
        let (minimum, maximum) = sheet_rectangle(area, dimensions);
        let pointer = ui.io().mouse_pos;
        let over_ui = ui.is_window_hovered_with_flags(crate::widget_abi::over_any_panel());
        let inside_area = pointer[0] >= area.left
            && pointer[0] <= area.right
            && pointer[1] >= area.top
            && pointer[1] <= area.bottom;
        let inside_sheet = pointer[0] >= minimum[0]
            && pointer[0] <= maximum[0]
            && pointer[1] >= minimum[1]
            && pointer[1] <= maximum[1];

        if !over_ui && inside_area && projected_view.is_active() {
            match projected_view.stage.clone() {
                ProjectedStage::SelectParent { .. } => {
                    if ui.is_mouse_clicked(MouseButton::Left)
                        && let Some(projection) = state.drawing_projections.get(&id)
                        && let Some(view_name) = hit_test_view(
                            pointer, drawing, projection, minimum, maximum, dimensions, false,
                        )
                    {
                        projected_view.start_with_parent(state, &view_name);
                    }
                }
                ProjectedStage::PickLocation { .. } => {
                    if ui.is_mouse_clicked(MouseButton::Left) {
                        let sheet_mm = screen_to_sheet_mm(pointer, minimum, maximum, dimensions);
                        projected_view.stage_location(sheet_mm, state, actions);
                    } else if ui.is_mouse_released(MouseButton::Right) {
                        projected_view.request_placement_menu();
                    }
                }
                ProjectedStage::AlignSelectBase { .. } => {
                    if ui.is_mouse_clicked(MouseButton::Left)
                        && let Some(projection) = state.drawing_projections.get(&id)
                        && let Some(view_name) = hit_test_view(
                            pointer, drawing, projection, minimum, maximum, dimensions, true,
                        )
                    {
                        projected_view.complete_align_base(&view_name, state, actions);
                    }
                }
                ProjectedStage::Idle => {}
            }
        } else if !over_ui && inside_area && detail_view.is_active() {
            if ui.is_mouse_clicked(MouseButton::Left) {
                match detail_view.stage {
                    DetailStage::SelectParentView => {
                        if let Some(projection) = state.drawing_projections.get(&id)
                            && let Some(view_name) = hit_test_view(
                                pointer, drawing, projection, minimum, maximum, dimensions, true,
                            )
                        {
                            detail_view.select_parent(state, &view_name);
                        }
                    }
                    DetailStage::PickFenceCenter
                    | DetailStage::PickFenceEndpoint { .. }
                    | DetailStage::PickLocation { .. } => {
                        let sheet_mm = screen_to_sheet_mm(pointer, minimum, maximum, dimensions);
                        detail_view.handle_sheet_click(sheet_mm, state, actions);
                    }
                    DetailStage::Idle => {}
                }
            }
        } else if !over_ui && inside_area && section_view.is_active() {
            match section_view.stage {
                SectionStage::SelectParentView => {
                    if ui.is_mouse_clicked(MouseButton::Left)
                        && let Some(projection) = state.drawing_projections.get(&id)
                        && let Some(view_name) = hit_test_view(
                            pointer, drawing, projection, minimum, maximum, dimensions, true,
                        )
                    {
                        section_view.select_parent(state, &view_name);
                    }
                }
                SectionStage::DrawCuttingLine { .. } => {
                    if ui.is_mouse_clicked(MouseButton::Left) {
                        let sheet_mm = screen_to_sheet_mm(pointer, minimum, maximum, dimensions);
                        section_view.handle_sheet_click(sheet_mm, state, actions);
                    } else if ui.is_mouse_released(MouseButton::Right) {
                        section_view.request_line_menu();
                    }
                }
                SectionStage::PickLocation { .. } => {
                    let sheet_mm = screen_to_sheet_mm(pointer, minimum, maximum, dimensions);
                    if ui.is_mouse_clicked(MouseButton::Left) {
                        section_view.handle_sheet_click(sheet_mm, state, actions);
                    } else {
                        section_view.update_hover(sheet_mm);
                    }
                }
                SectionStage::Idle => {}
            }
        } else if !over_ui && inside_area && break_view.is_active() {
            if ui.is_mouse_clicked(MouseButton::Left) {
                match break_view.stage {
                    BreakStage::SelectView => {
                        if let Some(projection) = state.drawing_projections.get(&id)
                            && let Some(view_name) = hit_test_view(
                                pointer, drawing, projection, minimum, maximum, dimensions, false,
                            )
                        {
                            break_view.select_view(state, &view_name);
                        }
                    }
                    BreakStage::PickStart { .. } | BreakStage::PickEnd { .. } => {
                        let sheet_mm = screen_to_sheet_mm(pointer, minimum, maximum, dimensions);
                        break_view.handle_sheet_click(sheet_mm, state, actions);
                    }
                    BreakStage::Idle | BreakStage::Edit { .. } => {}
                }
            }
        } else if !over_ui
            && inside_area
            && (super::drawing_crop_overlay::handle_sheet_input(
                ui,
                state,
                drawing,
                state.drawing_projections.get(&id),
                (pointer, minimum, maximum, dimensions),
                &mut crop_tools.crop_view,
                &mut crop_tools.drawing_sketch,
                actions,
            ) || super::drawing_break_out_overlay::handle_sheet_input(
                ui,
                state,
                drawing,
                state.drawing_projections.get(&id),
                (pointer, minimum, maximum, dimensions),
                &mut crop_tools.break_out,
                &mut crop_tools.drawing_sketch,
            ) || super::drawing_slice_overlay::handle_sheet_input(
                ui,
                state,
                drawing,
                state.drawing_projections.get(&id),
                (pointer, minimum, maximum, dimensions),
                &mut crop_tools.slice_view,
            ) || super::overlay_view_dialog::handle_overlay_input(
                ui,
                state,
                drawing,
                state.drawing_projections.get(&id),
                (pointer, minimum, maximum, dimensions),
                &mut crop_tools.overlay_view,
            ) || super::drawing_dimension::handle_sheet_input(
                ui,
                state,
                drawing,
                state.drawing_projections.get(&id),
                (pointer, minimum, maximum, dimensions),
                &mut crop_tools.general_dimension,
                actions,
            ))
        {
        } else if !over_ui && inside_sheet && auxiliary_view.is_active() {
            handle_auxiliary_sheet_input(
                ui,
                state,
                drawing,
                state.drawing_projections.get(&id),
                (pointer, minimum, maximum, dimensions),
                auxiliary_view,
                actions,
            );
        } else if !over_ui && inside_area {
            if inside_sheet
                && base_view.is_open_for_create()
                && ui.is_mouse_clicked(MouseButton::Left)
            {
                let sheet_mm = screen_to_sheet_mm(pointer, minimum, maximum, dimensions);
                base_view.add_projected_at(sheet_mm);
            } else if let Some(projection) = state.drawing_projections.get(&id) {
                let section_hit =
                    hit_test_section_line(pointer, drawing, minimum, maximum, dimensions);
                let fence_hit =
                    hit_test_detail_fence(pointer, drawing, minimum, maximum, dimensions);
                let hit = hit_test_view(
                    pointer, drawing, projection, minimum, maximum, dimensions, false,
                );
                if ui.is_mouse_double_clicked(MouseButton::Left)
                    && let Some(view_name) = hit.as_deref()
                {
                    base_view.open_edit(state, view_name);
                } else if ui.is_mouse_clicked(MouseButton::Left)
                    && let Some(view_name) = hit
                {
                    self.selected_view = Some(view_name);
                } else if ui.is_mouse_released(MouseButton::Right) {
                    if let Some(section_name) = section_hit {
                        self.selected_view = Some(section_name.clone());
                        self.context_section_line = Some(section_name);
                        ui.open_popup(SECTION_LINE_MENU_POPUP);
                    } else if let Some(detail_name) = fence_hit {
                        self.selected_view = Some(detail_name.clone());
                        self.context_fence = Some(detail_name);
                        ui.open_popup(FENCE_MENU_POPUP);
                    } else if let Some(view_name) = hit {
                        self.selected_view = Some(view_name.clone());
                        self.context_view = Some(view_name);
                        ui.open_popup(VIEW_MENU_POPUP);
                    }
                }
            }
        }
        self.draw_context_popup(
            ui,
            state,
            base_view,
            projected_view,
            auxiliary_view,
            detail_view,
            section_view,
            actions,
        );
        self.draw_fence_popup(ui, state, base_view, detail_view);
        section_view.draw_cutting_line_context_popup(
            ui,
            SECTION_LINE_MENU_POPUP,
            self.context_section_line.as_deref(),
            state,
            base_view,
            actions,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_context_popup(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        base_view: &mut BaseViewDialog,
        projected_view: &mut ProjectedViewTool,
        auxiliary_view: &mut AuxiliaryViewDialog,
        detail_view: &mut DetailViewDialog,
        section_view: &mut SectionViewDialog,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(_popup) = ui.begin_popup(VIEW_MENU_POPUP) else {
            return;
        };
        let target = self.context_view.clone();
        ui.text_disabled("Marking Menu");
        draw_marking_ring(ui, |command| {
            if let Some(name) = target.as_deref() {
                if command == "Edit View" {
                    base_view.open_edit(state, name);
                } else if command == "Projected View" {
                    projected_view.start_with_parent(state, name);
                } else if command == "Auxiliary View" {
                    auxiliary_view.select_parent(state, name.to_owned());
                } else if command == "Detail View" {
                    detail_view.select_parent(state, name);
                } else if command == "Section View" {
                    section_view.select_parent(state, name);
                }
            }
            ui.close_current_popup();
        });
        ui.separator();
        let align_state = target.as_deref().and_then(|name| {
            let doc = state.drawing_documents.get(&state.document?)?;
            doc.sheets()[doc.active_sheet()]
                .views
                .iter()
                .find(|v| v.name == name && v.kind == DRAWING_VIEW_PROJECTED)
                .map(|v| v.alignment_broken)
        });
        if let Some(_align) = ui.begin_menu("Alignment") {
            let can_align = align_state == Some(true);
            let can_break = align_state == Some(false);
            for (label, mode, enabled) in [
                (
                    "Horizontal",
                    GuiDrawingViewAlignmentMode::Horizontal,
                    can_align,
                ),
                ("Vertical", GuiDrawingViewAlignmentMode::Vertical, can_align),
                (
                    "In Position",
                    GuiDrawingViewAlignmentMode::InPosition,
                    can_align,
                ),
                (
                    "Break Alignment",
                    GuiDrawingViewAlignmentMode::Break,
                    can_break,
                ),
            ] {
                if crate::accessibility::menu_item_enabled(ui, label, enabled)
                    && let Some(name) = target.as_deref()
                {
                    projected_view.start_alignment(state, name, mode, actions);
                }
            }
        }
        crate::accessibility::record_list_item(ui, "Alignment", true);
        crate::accessibility::menu_item(ui, "Rotate");
        crate::accessibility::menu_item(ui, "Show View Label");
        if crate::accessibility::menu_item(ui, "Edit View Label")
            && let Some(name) = target.as_deref()
        {
            base_view.open_edit(state, name);
        }
    }

    fn draw_fence_popup(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        base_view: &mut BaseViewDialog,
        detail_view: &mut DetailViewDialog,
    ) {
        let Some(_popup) = ui.begin_popup(FENCE_MENU_POPUP) else {
            return;
        };
        let target = self.context_fence.clone();
        if crate::accessibility::menu_item(ui, "Edit Detail Properties")
            && let Some(name) = target.as_deref()
        {
            detail_view.open_edit_properties(state, name);
        }
        if crate::accessibility::menu_item(ui, "Edit View")
            && let Some(name) = target.as_deref()
        {
            base_view.open_edit(state, name);
        }
    }
}

fn draw_directional_markers(list: &imgui::DrawListMut<'_>, min: [f32; 2], max: [f32; 2]) {
    let cx = (min[0] + max[0]) * 0.5;
    let cy = (min[1] + max[1]) * 0.5;
    let gap = 5.;
    let size = 7.;
    let triangles = [
        // Top arrow
        [
            [cx, min[1] - gap - size],
            [cx - size, min[1] - gap],
            [cx + size, min[1] - gap],
        ],
        // Bottom arrow
        [
            [cx, max[1] + gap + size],
            [cx - size, max[1] + gap],
            [cx + size, max[1] + gap],
        ],
        // Left arrow
        [
            [min[0] - gap - size, cy],
            [min[0] - gap, cy - size],
            [min[0] - gap, cy + size],
        ],
        // Right arrow
        [
            [max[0] + gap + size, cy],
            [max[0] + gap, cy - size],
            [max[0] + gap, cy + size],
        ],
    ];
    for [a, b, c] in triangles {
        list.add_triangle(a, b, c, MARKER_FILL).filled(true).build();
        list.add_triangle(a, b, c, MARKER_OUTLINE).build();
    }
}

fn draw_marking_ring(ui: &Ui, mut on_click: impl FnMut(&str)) {
    const RING: [&str; 5] = [
        "Projected View",
        "Section View",
        "Detail View",
        "Auxiliary View",
        "Edit View",
    ];
    for (index, label) in RING.iter().enumerate() {
        if index == 2 || index == 4 {
            // Two compact rows for radial visibility inside the popup.
        } else if index > 0 {
            ui.same_line();
        }
        if crate::accessibility::button(ui, label, [110., 0.], true) {
            on_click(label);
        }
    }
}
