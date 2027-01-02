// SPDX-License-Identifier: GPL-2.0-only
//! The help of a command that needs a picture: its text, the picture, and a window for F1 (#4430).
//! A panel can also have a picture.
use crate::accessible_controls::AccessibleControls;
use crate::{GuiAccessibleRole, GuiAccessibleWidget};
use imgui::{DrawListMut, Key, Ui};

const FOOTER: &str = "Press F1 for more help";
const SIZE: [f32; 2] = [200., 90.];
const RED: [f32; 4] = [0.9, 0.16, 0.14, 1.];
const YELLOW: [f32; 4] = [1., 0.85, 0.1, 1.];
const WIRE: [f32; 4] = [0.55, 0.58, 0.64, 1.];
const BLUE: [f32; 4] = [0.25, 0.55, 0.95, 1.];
/// The corners of the wireframe plane of Split, as parts of the picture.
const PLANE: [[f32; 2]; 4] = [[0.36, 0.3], [0.56, 0.06], [0.64, 0.7], [0.44, 0.94]];
/// The two sheets of Intersection Curve, as parts of the picture. They have `CROSSING` in common.
const SHEETS: [([[f32; 2]; 4], [f32; 4]); 2] = [
    ([[0.1, 0.55], [0.3, 0.2], [0.9, 0.45], [0.7, 0.8]], WIRE),
    ([[0.4, 0.1], [0.6, 0.1], [0.6, 0.9], [0.4, 0.9]], BLUE),
];
const CROSSING: [[f32; 2]; 2] = [[0.4, 0.675], [0.6, 0.325]];
/// The ends and the handles of the curve, which goes through the middle of the plane.
const PATH: [[f32; 2]; 4] = [[0.05, 0.8], [0.35, 0.8], [0.65, 0.2], [0.95, 0.2]];

/// A place of the picture, as parts of its size, in pixels of the window.
type Place<'a> = &'a dyn Fn([f32; 2]) -> [f32; 2];

/// A picture with its accessible name.
pub(crate) struct Illustration {
    name: &'static str,
    paint: fn(&DrawListMut<'_>, Place<'_>),
}

/// The picture in the help of `command`; `None` when its text is sufficient.
///
/// # Example
/// `illustration("Sketch3D.Split")`
pub(crate) fn illustration(command: &str) -> Option<Illustration> {
    let (name, paint): (_, fn(&DrawListMut<'_>, Place<'_>)) = match command {
        "Sketch3D.Split" => ("Split illustration", paint_split),
        "Assembly.Joint" => ("Joint illustration", paint_joint),
        _ => return None,
    };
    Some(Illustration { name, paint })
}

/// Draw the picture of the panel of `command`. Most panels have none. Call it after the fields, thus
/// each field stays in the view.
///
/// # Example
/// `command_illustration::draw_in_panel(ui, "Sketch3D.IntersectionCurve")`
pub(crate) fn draw_in_panel(ui: &Ui, command: &str) {
    if command == "Sketch3D.IntersectionCurve" {
        let (name, paint) = ("Intersecting geometry illustration", paint_crossing);
        draw_picture(ui, &Illustration { name, paint });
    }
}

/// Draw the help below the pointer while it is on the last button, and the window that F1 opens.
///
/// # Example
/// `command_illustration::draw(ui, "Split\nSplits a curve.", &picture, true)`
pub(crate) fn draw(ui: &Ui, help: &str, picture: &Illustration, hovered: bool) {
    let title = format!("{} Help", help.lines().next().unwrap_or_default());
    let shown = hovered && !crate::widget_abi::any_popup_open(ui);
    if shown && ui.is_key_pressed_no_repeat(Key::F1) {
        ui.open_popup(&title);
    } else if shown {
        ui.tooltip(|| {
            draw_text_and_picture(ui, help, picture);
            ui.plain_text(FOOTER);
        });
    }
    draw_window(ui, &title, help, picture);
}

fn draw_window(ui: &Ui, title: &str, help: &str, picture: &Illustration) {
    let window = ui.modal_popup_config(title).always_auto_resize(true);
    let Some(_popup) = window.begin_popup() else {
        return;
    };
    crate::accessibility::record_dialog(ui, title);
    draw_text_and_picture(ui, help, picture);
    if ui.push_button("Close") || ui.is_key_pressed_no_repeat(Key::Escape) {
        ui.close_current_popup();
    }
}

fn draw_text_and_picture(ui: &Ui, help: &str, picture: &Illustration) {
    help.lines().for_each(|line| ui.plain_text(line));
    draw_picture(ui, picture);
}

fn draw_picture(ui: &Ui, picture: &Illustration) {
    let [x, y] = ui.cursor_screen_pos();
    let at = |[across, down]: [f32; 2]| [x + across * SIZE[0], y + down * SIZE[1]];
    (picture.paint)(&ui.get_window_draw_list(), &at);
    ui.dummy(SIZE);
    record_picture(picture.name, [x, y, x + SIZE[0], y + SIZE[1]]);
}

fn paint_split(list: &DrawListMut<'_>, at: Place<'_>) {
    let corners = PLANE.map(at);
    for side in 0..4 {
        let ends = (corners[side], corners[(side + 1) % 4]);
        list.add_line(ends.0, ends.1, WIRE).thickness(1.5).build();
    }
    let [start, first, second, end] = PATH.map(at);
    let curve = list.add_bezier_curve(start, first, second, end, RED);
    curve.thickness(3.).build();
    let middle = at([0.5, 0.5]);
    list.add_circle(middle, 5., YELLOW).filled(true).build();
}

/// Two sheets, and the curve that they have in common.
fn paint_crossing(list: &DrawListMut<'_>, at: Place<'_>) {
    for (corners, color) in SHEETS {
        let [first, second, third, fourth] = corners.map(at);
        for (from, to) in [
            (first, second),
            (second, third),
            (third, fourth),
            (fourth, first),
        ] {
            list.add_line(from, to, color).thickness(1.5).build();
        }
    }
    let [start, end] = CROSSING.map(at);
    list.add_line(start, end, RED).thickness(3.).build();
}

/// A gray and a blue component; the line joins their origins.
fn paint_joint(list: &DrawListMut<'_>, at: Place<'_>) {
    for (from, to, color) in [
        ([0.05, 0.4], [0.35, 0.9], WIRE),
        ([0.65, 0.1], [0.95, 0.6], BLUE),
    ] {
        list.add_rect(at(from), at(to), color).filled(true).build();
    }
    let [first, second] = [[0.35, 0.65], [0.65, 0.35]].map(at);
    list.add_line(first, second, YELLOW).thickness(2.).build();
    for origin in [first, second] {
        list.add_circle(origin, 5., YELLOW).filled(true).build();
    }
}

fn record_picture(name: &str, bounds: [f32; 4]) {
    crate::accessibility::record_raw_widget(GuiAccessibleWidget {
        role: GuiAccessibleRole::StaticText,
        label: name.into(),
        bounds,
        enabled: true,
        focused: false,
        checked: None,
        value: None,
    });
}
