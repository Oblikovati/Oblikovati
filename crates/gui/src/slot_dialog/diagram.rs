// SPDX-License-Identifier: GPL-2.0-only
//! Interactive live cross-section diagram for the Part Modify Slot Properties panel.
use crate::declarative::view_models::feature::SlotShape;
use crate::feature_properties::fastener_common::{
    CrossSectionParams, DIAGRAM_DIM, DIAGRAM_OUTLINE, draw_cross_section_profile,
    draw_diagram_frame,
};
use crate::{GuiHoleSeatKind, GuiHoleTermination};
use imgui::Ui;

pub(super) struct SlotDiagramSpec<'a> {
    pub shape: SlotShape,
    pub seat: GuiHoleSeatKind,
    pub termination: GuiHoleTermination,
    pub end_mill_pointed: bool,
    pub length: &'a str,
    pub width: &'a str,
    pub depth: &'a str,
    pub seat_width: &'a str,
    pub seat_depth: &'a str,
    pub seat_angle: &'a str,
    pub end_mill_angle: &'a str,
    pub invalid: bool,
}

/// Draw the live Slot cross-section and plan preview diagram with dimension callouts.
pub(super) fn draw_slot_diagram(ui: &Ui, spec: &SlotDiagramSpec<'_>) {
    let height = 56.0;
    let (origin, width) = draw_diagram_frame(ui, height, spec.invalid);
    let dl = ui.get_window_draw_list();
    let p_max_x = origin[0] + width;

    let plan_x = origin[0] + 10.0;
    let plan_y = origin[1] + 16.0;
    let plan_w = 42.0;
    let plan_h = 18.0;
    let rounding = if spec.shape == SlotShape::Rounded {
        plan_h * 0.5
    } else {
        0.0
    };
    dl.add_rect(
        [plan_x, plan_y],
        [plan_x + plan_w, plan_y + plan_h],
        DIAGRAM_OUTLINE,
    )
    .rounding(rounding)
    .thickness(1.4)
    .build();
    dl.add_text([plan_x, origin[1] + 2.0], DIAGRAM_DIM, spec.length);
    dl.add_text([plan_x, plan_y + plan_h + 2.0], DIAGRAM_DIM, spec.width);

    let cx = origin[0] + width * 0.64;
    let top_y = origin[1] + 16.0;
    let bot_y = origin[1] + height - 13.0;
    let bore_half = 12.0;
    let seat_half = 22.0;

    dl.add_line(
        [cx - seat_half - 10.0, top_y],
        [cx - seat_half, top_y],
        DIAGRAM_OUTLINE,
    )
    .thickness(1.2)
    .build();
    dl.add_line(
        [cx + seat_half, top_y],
        [p_max_x - 8.0, top_y],
        DIAGRAM_OUTLINE,
    )
    .thickness(1.2)
    .build();

    draw_cross_section_profile(
        &dl,
        &CrossSectionParams {
            origin_y: origin[1],
            cx,
            top_y,
            bot_y,
            bore_half,
            seat_half,
            seat_y: top_y + 11.0,
            spotface_y: top_y + 9.0,
            tip_drop: 8.0,
            text_top_offset: 2.0,
            text_side_offset: 4.0,
            point_text_x_offset: 5.0,
            seat: spec.seat,
            termination: spec.termination,
            pointed_bottom: spec.end_mill_pointed,
            seat_span: spec.seat_width,
            seat_depth: spec.seat_depth,
            seat_angle: spec.seat_angle,
            point_angle: spec.end_mill_angle,
        },
    );

    if spec.termination == GuiHoleTermination::Distance {
        dl.add_text(
            [cx - seat_half - 24.0, (top_y + bot_y) * 0.5 - 5.0],
            DIAGRAM_DIM,
            spec.depth,
        );
    }
}
