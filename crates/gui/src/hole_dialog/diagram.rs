// SPDX-License-Identifier: GPL-2.0-only
//! Interactive live cross-section diagram for the Hole Properties panel.
use super::types::{GuiHoleSeatKind, GuiHoleTermination};
use crate::feature_properties::fastener_common::{
    CrossSectionParams, DIAGRAM_DIM, DIAGRAM_OUTLINE, draw_cross_section_profile,
    draw_diagram_frame,
};
use imgui::Ui;

pub(super) struct HoleDiagramSpec<'a> {
    pub seat: GuiHoleSeatKind,
    pub termination: GuiHoleTermination,
    pub drill_point_angled: bool,
    pub diameter: &'a str,
    pub depth: &'a str,
    pub seat_diameter: &'a str,
    pub seat_depth: &'a str,
    pub seat_angle: &'a str,
    pub drill_point_angle: &'a str,
    pub invalid: bool,
}

/// Draw the live Hole cross-section diagram with dimension callouts.
pub(super) fn draw_hole_diagram(ui: &Ui, spec: &HoleDiagramSpec<'_>) {
    let height = 58.0;
    let (origin, width) = draw_diagram_frame(ui, height, spec.invalid);
    let dl = ui.get_window_draw_list();
    let p_max_x = origin[0] + width;
    let cx = origin[0] + width * 0.44;
    let top_y = origin[1] + 18.0;
    let bot_y = origin[1] + height - 14.0;
    let bore_half = 14.0;
    let seat_half = 24.0;

    dl.add_line(
        [origin[0] + 14.0, top_y],
        [cx - seat_half, top_y],
        DIAGRAM_OUTLINE,
    )
    .thickness(1.2)
    .build();
    dl.add_line(
        [cx + seat_half, top_y],
        [p_max_x - 14.0, top_y],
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
            seat_y: top_y + 12.0,
            spotface_y: top_y + 10.0,
            tip_drop: 10.0,
            text_top_offset: 5.0,
            text_side_offset: 6.0,
            point_text_x_offset: 8.0,
            seat: spec.seat,
            termination: spec.termination,
            pointed_bottom: spec.drill_point_angled,
            seat_span: spec.seat_diameter,
            seat_depth: spec.seat_depth,
            seat_angle: spec.seat_angle,
            point_angle: spec.drill_point_angle,
        },
    );

    if spec.termination == GuiHoleTermination::Distance {
        if !spec.drill_point_angled {
            dl.add_text([cx + bore_half + 8.0, bot_y - 6.0], DIAGRAM_DIM, "Flat");
        }
        dl.add_text(
            [origin[0] + 8.0, (top_y + bot_y) * 0.5 - 6.0],
            DIAGRAM_DIM,
            spec.depth,
        );
    }
    let bore_callout = format!("\u{2300} {}", spec.diameter);
    dl.add_text([cx - 22.0, bot_y - 16.0], DIAGRAM_DIM, &bore_callout);
}
