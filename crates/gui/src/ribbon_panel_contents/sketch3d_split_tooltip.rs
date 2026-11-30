// SPDX-License-Identifier: GPL-2.0-only
//! Illustrated guidance graphic for the 3D Sketch Split ribbon tooltip.
use imgui::Ui;

pub(super) fn draw_split_tooltip_illustration(ui: &Ui) {
    let origin = ui.cursor_screen_pos();
    let width = 220.0_f32;
    let height = 64.0_f32;
    let draw_list = ui.get_window_draw_list();
    let p = |dx: f32, dy: f32| [origin[0] + dx, origin[1] + dy];
    let bg = [0.96, 0.97, 0.98, 1.0];
    let border = [0.76, 0.80, 0.85, 1.0];
    let slate = [0.22, 0.28, 0.36, 1.0];
    let yellow_wire = [0.92, 0.76, 0.14, 1.0];
    let red_curve = [0.90, 0.16, 0.16, 1.0];
    let highlight_ring = [1.0, 0.86, 0.18, 1.0];
    draw_list
        .add_rect(p(0.0, 0.0), p(width, height), bg)
        .filled(true)
        .build();
    draw_list
        .add_rect(p(0.0, 0.0), p(width, height), border)
        .thickness(1.0)
        .build();
    draw_list
        .add_polyline(
            vec![
                p(52.0, 10.0),
                p(168.0, 10.0),
                p(188.0, 54.0),
                p(32.0, 54.0),
                p(52.0, 10.0),
            ],
            slate,
        )
        .thickness(1.5)
        .build();
    draw_list
        .add_line(p(110.0, 10.0), p(110.0, 54.0), yellow_wire)
        .thickness(1.8)
        .build();
    draw_list
        .add_line(p(42.0, 32.0), p(178.0, 32.0), yellow_wire)
        .thickness(1.5)
        .build();
    draw_list
        .add_line(p(18.0, 48.0), p(110.0, 32.0), red_curve)
        .thickness(2.6)
        .build();
    draw_list
        .add_line(p(110.0, 32.0), p(202.0, 16.0), red_curve)
        .thickness(2.6)
        .build();
    draw_list
        .add_circle(p(110.0, 32.0), 6.0, highlight_ring)
        .filled(true)
        .build();
    draw_list
        .add_circle(p(110.0, 32.0), 6.0, slate)
        .thickness(1.4)
        .build();
    draw_list
        .add_circle(p(110.0, 32.0), 2.5, red_curve)
        .filled(true)
        .build();
    ui.dummy([width, height]);
}
