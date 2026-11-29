// SPDX-License-Identifier: GPL-2.0-only
//! Interactive drawing sheet overlays: preview boundary, directional markers, double-click edit, and view menus.
use super::base_view_dialog::BaseViewDialog;
use super::detail_view_dialog::{DetailStage, DetailViewDialog};
use super::drawing_lines::screen_point;
use super::{WorkspaceArea, sheet_rectangle};
use crate::{GuiCommandState, GuiDrawingProjection, GuiShellAction};
use imgui::{MouseButton, Ui};
use oblikovati_api::types::{DRAWING_VIEW_BASE, DRAWING_VIEW_DETAIL};
use oblikovati_model::drawing::{DetailFenceShape, DrawingDocument};

const VIEW_MENU_POPUP: &str = "##drawing-view-context-menu";
const FENCE_MENU_POPUP: &str = "##drawing-detail-fence-menu";
const BOUNDARY_COLOR: [f32; 4] = [0.12, 0.56, 0.24, 1.];
const MARKER_FILL: [f32; 4] = [0.16, 0.68, 0.30, 0.92];
const MARKER_OUTLINE: [f32; 4] = [0.06, 0.34, 0.14, 1.];

#[derive(Default)]
pub(super) struct DrawingSheetInteraction {
    context_view: Option<String>,
    context_fence: Option<String>,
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
        let Some([bmin, bmax]) = projection.preview_bounds_mm else {
            return;
        };
        let top_left = screen_point([bmin[0], bmax[1]], minimum, maximum, dimensions);
        let bottom_right = screen_point([bmax[0], bmin[1]], minimum, maximum, dimensions);
        let pad = 6.;
        let rect_min = [top_left[0] - pad, top_left[1] - pad];
        let rect_max = [bottom_right[0] + pad, bottom_right[1] + pad];
        list.with_clip_rect_intersect(minimum, maximum, || {
            list.add_rect(rect_min, rect_max, BOUNDARY_COLOR)
                .thickness(2.0)
                .build();
            draw_directional_markers(list, rect_min, rect_max);
        });
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn handle(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        area: WorkspaceArea,
        base_view: &mut BaseViewDialog,
        detail_view: &mut DetailViewDialog,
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

        if !over_ui && inside_area && detail_view.is_active() {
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
        } else if !over_ui && inside_area {
            if inside_sheet
                && base_view.is_open_for_create()
                && ui.is_mouse_clicked(MouseButton::Left)
            {
                let sheet_mm = screen_to_sheet_mm(pointer, minimum, maximum, dimensions);
                base_view.add_projected_at(sheet_mm);
            } else if let Some(projection) = state.drawing_projections.get(&id) {
                let fence_hit =
                    hit_test_detail_fence(pointer, drawing, minimum, maximum, dimensions);
                let hit = hit_test_view(
                    pointer, drawing, projection, minimum, maximum, dimensions, false,
                );
                if ui.is_mouse_double_clicked(MouseButton::Left)
                    && let Some(view_name) = hit.as_deref()
                {
                    base_view.open_edit(state, view_name);
                } else if ui.is_mouse_released(MouseButton::Right) {
                    if let Some(detail_name) = fence_hit {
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
        self.draw_context_popup(ui, state, base_view, detail_view);
        self.draw_fence_popup(ui, state, base_view, detail_view);
    }

    fn draw_context_popup(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        base_view: &mut BaseViewDialog,
        detail_view: &mut DetailViewDialog,
    ) {
        let Some(_popup) = ui.begin_popup(VIEW_MENU_POPUP) else {
            return;
        };
        let target = self.context_view.clone();
        ui.text_disabled("Marking Menu");
        draw_marking_ring(ui, |command| {
            if command == "Edit View"
                && let Some(name) = target.as_deref()
            {
                base_view.open_edit(state, name);
            } else if command == "Detail View"
                && let Some(name) = target.as_deref()
            {
                detail_view.select_parent(state, name);
            }
            ui.close_current_popup();
        });
        ui.separator();
        if let Some(_align) = ui.begin_menu("Alignment") {
            ui.menu_item("Horizontal");
            ui.menu_item("Vertical");
            ui.menu_item("In Position");
            ui.menu_item("Break");
        }
        ui.menu_item("Rotate");
        ui.menu_item("Show View Label");
        if ui.menu_item("Edit View Label")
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
        if ui.menu_item("Edit Detail Properties")
            && let Some(name) = target.as_deref()
        {
            detail_view.open_edit_properties(state, name);
        }
        if ui.menu_item("Edit View")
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
        if crate::widget_abi::button(ui, label, [110., 0.]) {
            on_click(label);
        }
    }
}

fn screen_to_sheet_mm(
    pointer: [f32; 2],
    minimum: [f32; 2],
    maximum: [f32; 2],
    dimensions: [f64; 2],
) -> [f64; 2] {
    let u = f64::from((pointer[0] - minimum[0]) / (maximum[0] - minimum[0]).max(1.));
    let v = f64::from((maximum[1] - pointer[1]) / (maximum[1] - minimum[1]).max(1.));
    [u * dimensions[0], v * dimensions[1]]
}

fn hit_test_detail_fence(
    pointer: [f32; 2],
    drawing: &DrawingDocument,
    minimum: [f32; 2],
    maximum: [f32; 2],
    dimensions: [f64; 2],
) -> Option<String> {
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    let sx = (maximum[0] - minimum[0]) / dimensions[0].max(1.) as f32;
    let sy = (maximum[1] - minimum[1]) / dimensions[1].max(1.) as f32;
    for view in sheet.views.iter().rev() {
        if view.kind != DRAWING_VIEW_DETAIL {
            continue;
        }
        let Some(spec) = view.detail.as_ref() else {
            continue;
        };
        let Some(parent) = view
            .parent_view
            .as_deref()
            .and_then(|name| sheet.views.iter().find(|v| v.name == name))
        else {
            continue;
        };
        let fence_mm = [
            parent.center_x_mm + spec.fence_center_mm[0],
            parent.center_y_mm + spec.fence_center_mm[1],
        ];
        let c = screen_point(fence_mm, minimum, maximum, dimensions);
        let rx = (spec.fence_extents_mm[0] as f32 * sx).max(8.) + 10.;
        let ry = (spec.fence_extents_mm[1] as f32 * sy).max(8.) + 10.;
        let hit = match spec.fence_shape {
            DetailFenceShape::Circular => {
                (pointer[0] - c[0]).hypot(pointer[1] - c[1]) <= rx.max(ry)
            }
            DetailFenceShape::Rectangular => {
                (pointer[0] - c[0]).abs() <= rx && (pointer[1] - c[1]).abs() <= ry
            }
        };
        if hit {
            return Some(view.name.clone());
        }
    }
    None
}

fn hit_test_view(
    pointer: [f32; 2],
    drawing: &DrawingDocument,
    projection: &GuiDrawingProjection,
    minimum: [f32; 2],
    maximum: [f32; 2],
    dimensions: [f64; 2],
    base_only: bool,
) -> Option<String> {
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    let pad = 20.;
    for view in sheet.views.iter().rev() {
        let allowed = if base_only {
            view.kind == DRAWING_VIEW_BASE
        } else {
            matches!(view.kind, DRAWING_VIEW_BASE | DRAWING_VIEW_DETAIL)
        };
        if !allowed {
            continue;
        }
        let Some([bmin, bmax]) = projection.view_bounds_mm.get(&view.name) else {
            continue;
        };
        let top_left = screen_point([bmin[0], bmax[1]], minimum, maximum, dimensions);
        let bottom_right = screen_point([bmax[0], bmin[1]], minimum, maximum, dimensions);
        if pointer[0] >= top_left[0] - pad
            && pointer[0] <= bottom_right[0] + pad
            && pointer[1] >= top_left[1] - pad
            && pointer[1] <= bottom_right[1] + pad
        {
            return Some(view.name.clone());
        }
    }
    None
}
