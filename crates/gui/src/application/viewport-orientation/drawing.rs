// SPDX-License-Identifier: GPL-2.0-only
//! How the orientation control looks: the cube, its labels and arrows, and the compass.
use super::*;
fn faded(color: [f32; 4], alpha: f32) -> [f32; 4] {
    [color[0], color[1], color[2], color[3] * alpha]
}
pub(super) fn draw_compass(
    ui: &Ui,
    layout: &GuiOrientationLayout,
    origin: [f32; 2],
    alpha: f32,
    north_degrees: f32,
) {
    let center = [origin[0] + layout.center[0], origin[1] + layout.center[1]];
    let radius = layout.half + COMPASS_REACH;
    let color = faded(ui.style_color(StyleColor::Text), alpha);
    record_compass_ring(center, radius, north_degrees);
    ui.get_window_draw_list()
        .add_circle(center, radius, color)
        .num_segments(48)
        .build();
    // North turns clockwise by its angle; the other letters keep their quarter turns from it.
    for (letter, quarter) in [("N", 0.), ("E", 90.), ("S", 180.), ("W", 270.)] {
        draw_compass_letter(ui, center, radius, north_degrees + quarter, letter, color);
    }
}

fn record_compass_ring(center: [f32; 2], radius: f32, north_degrees: f32) {
    let bounds = [
        center[0] - radius,
        center[1] - radius,
        center[0] + radius,
        center[1] + radius,
    ];
    let val = format!("N,E,S,W north={:.0}", north_degrees.rem_euclid(360.));
    crate::declarative::accessible_values::record_annotation(
        "ViewCube Compass",
        &val,
        bounds,
        None,
    );
}

fn draw_compass_letter(
    ui: &Ui,
    center: [f32; 2],
    radius: f32,
    degrees: f32,
    letter: &str,
    color: [f32; 4],
) {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let at = [center[0] + sin * radius, center[1] - cos * radius];
    let [width, height] = ui.calc_text_size(letter);
    let pos = [at[0] - width / 2., at[1] - height / 2.];
    ui.get_window_draw_list().add_text(pos, color, letter);
    if letter == "N" {
        record_compass_north(pos, [width, height]);
    }
}

fn record_compass_north(pos: [f32; 2], [width, height]: [f32; 2]) {
    let bounds = [
        pos[0],
        pos[1],
        pos[0] + width.max(8.),
        pos[1] + height.max(8.),
    ];
    crate::declarative::accessible_values::record_annotation(
        "ViewCube Compass N",
        "N",
        bounds,
        None,
    );
}

pub(super) fn draw_control(
    ui: &Ui,
    axes: &GuiViewAxes,
    layout: &GuiOrientationLayout,
    origin: [f32; 2],
    faces: &[ShownFace],
    hit: Option<&hotspots::CubeHit>,
    opacity: [f32; 2],
) {
    let bg = ui.style_color(StyleColor::WindowBg);
    let paint = cube_paint(bg);
    let params = CubeDrawParams::new(axes, layout, origin, faces, hit);
    let side = layout.center[0] * 2.;
    let cube_bounds = [origin[0], origin[1], origin[0] + side, origin[1] + side];
    crate::declarative::accessible_values::record_annotation("ViewCube", "", cube_bounds, None);
    draw_cube_geometry(ui, &params, &paint, opacity);
    draw_cube_labels(ui, layout.half, faces, &paint, bg[0] > 0.5, opacity[0]);
}

struct CubeDrawParams<'a> {
    axes: &'a GuiViewAxes,
    layout: &'a GuiOrientationLayout,
    origin: [f32; 2],
    faces: &'a [ShownFace],
    hit: Option<&'a hotspots::CubeHit>,
}

impl<'a> CubeDrawParams<'a> {
    fn new(
        axes: &'a GuiViewAxes,
        layout: &'a GuiOrientationLayout,
        origin: [f32; 2],
        faces: &'a [ShownFace],
        hit: Option<&'a hotspots::CubeHit>,
    ) -> Self {
        Self {
            axes,
            layout,
            origin,
            faces,
            hit,
        }
    }
}

fn draw_cube_geometry(
    ui: &Ui,
    params: &CubeDrawParams<'_>,
    paint: &CubePaint,
    [alpha, chrome]: [f32; 2],
) {
    let list = ui.get_window_draw_list();
    draw_contact_shadow(&list, params.faces, params.layout.half, alpha);
    draw_cube_faces(&list, params.faces, paint, alpha);
    if let Some(hit) = params.hit {
        draw_cube_hit(ui, &list, hit, chrome);
    }
    if chrome > 0. {
        draw_cube_chrome(ui, &list, params.axes, params.layout, params.origin, chrome);
    }
}

fn draw_cube_faces(list: &imgui::DrawListMut, faces: &[ShownFace], paint: &CubePaint, alpha: f32) {
    for shown in faces.iter().rev() {
        let fill = faded(paint.fill(shown.face), alpha);
        list.add_polyline(shown.corners.to_vec(), fill)
            .filled(true)
            .build();
        for index in 0..4 {
            let next = shown.corners[(index + 1) % 4];
            list.add_line(shown.corners[index], next, faded(paint.edge, alpha))
                .build();
        }
    }
}

fn draw_cube_hit(ui: &Ui, list: &imgui::DrawListMut, hit: &hotspots::CubeHit, chrome: f32) {
    let accent = ui.style_color(StyleColor::NavHighlight);
    crate::widget_abi::fill_joined_quads(ui, &hit.regions, faded(accent, 0.32 * chrome));
    list.add_polyline(hit.outline(), faded(accent, chrome))
        .thickness(1.5)
        .build();
    if let Some(bounds) = hit_bounds(&hit.regions) {
        let label = hit_annotation_label(hit.command);
        crate::declarative::accessible_values::record_annotation(&label, "", bounds, None);
    }
}

fn hit_annotation_label(command: GuiOrientCommand) -> String {
    match command {
        GuiOrientCommand::Face(face) => format!("ViewCube Hover: {}", face.label()),
        GuiOrientCommand::Bevel(dir) if dir.iter().filter(|&&v| v != 0).count() >= 3 => {
            "ViewCube Hover: Corner".to_owned()
        }
        GuiOrientCommand::Bevel(_) => "ViewCube Hover: Edge".to_owned(),
        GuiOrientCommand::Corner { .. } => "ViewCube Hover: Corner".to_owned(),
        GuiOrientCommand::Step(_) | GuiOrientCommand::Roll { .. } => {
            "ViewCube Hover: Control".to_owned()
        }
    }
}

fn hit_bounds(regions: &[[[f32; 2]; 4]]) -> Option<[f32; 4]> {
    let first = regions.first()?[0];
    let mut b = [first[0], first[1], first[0], first[1]];
    for &[x, y] in regions.iter().flatten() {
        b = [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)];
    }
    Some(b)
}

fn draw_cube_chrome(
    ui: &Ui,
    list: &imgui::DrawListMut,
    axes: &GuiViewAxes,
    layout: &GuiOrientationLayout,
    origin: [f32; 2],
    chrome: f32,
) {
    let at = |p: [f32; 2]| [origin[0] + p[0], origin[1] + p[1]];
    let ink = faded(ui.style_color(StyleColor::Text), chrome);
    let home = at(layout.home);
    draw_home(list, home, ink);
    record_label_box("Home", home, 8., 8.);
    draw_menu_chevron(list, at(layout.menu), ink);
    if is_face_on(axes) {
        draw_arrows(list, layout, origin, ink);
    }
}

fn draw_menu_chevron(list: &imgui::DrawListMut, [x, y]: [f32; 2], ink: [f32; 4]) {
    list.add_triangle([x - 4., y - 2.], [x + 4., y - 2.], [x, y + 2.], ink)
        .filled(true)
        .build();
}

fn record_label_box(label: &str, c: [f32; 2], hx: f32, hy: f32) {
    let bounds = [c[0] - hx, c[1] - hy, c[0] + hx, c[1] + hy];
    crate::declarative::accessible_values::record_annotation(label, "", bounds, None);
}

fn draw_cube_labels(
    ui: &Ui,
    half: f32,
    faces: &[ShownFace],
    paint: &CubePaint,
    light_bg: bool,
    alpha: f32,
) {
    // Keep dark ink readable over the Light face while it fades. Zero still hides the control.
    let label_alpha = if light_bg && alpha > 0. { 1. } else { alpha };
    // A heavier glyph keeps a visible core when the projected face is foreshortened.
    let _font =
        crate::ui_scale::sketch_content_font(ui, true, false).map(|font| ui.push_font(font));
    for shown in faces.iter().filter(|shown| shown.facing > LABEL_SHOWS_FROM) {
        draw_face_label(ui, shown, half, faded(paint.label, label_alpha));
    }
}
fn draw_face_label(ui: &Ui, shown: &ShownFace, half: f32, color: [f32; 4]) {
    let center: [f32; 2] = std::array::from_fn(|axis| {
        shown.corners.iter().map(|corner| corner[axis]).sum::<f32>() / 4.
    });
    let label = shown.face.label().to_ascii_uppercase();
    let width = ui.calc_text_size(&label)[0];
    let scale = (1.7 * half / width).min(1.2);
    let basis = shown
        .label_basis(half)
        .map(|edge| edge.map(|component| component * scale));
    crate::widget_abi::projected_text(ui, center, color, &label, basis);
    record_label_box(&label, center, 10., 8.);
}

struct CubePaint {
    faces: [[f32; 4]; 3],
    edge: [f32; 4],
    label: [f32; 4],
}
impl CubePaint {
    fn fill(&self, face: GuiCubeFace) -> [f32; 4] {
        self.faces[match face {
            GuiCubeFace::Top | GuiCubeFace::Bottom => 0,
            GuiCubeFace::Front | GuiCubeFace::Back => 1,
            GuiCubeFace::Left | GuiCubeFace::Right => 2,
        }]
    }
}
fn cube_paint(background: [f32; 4]) -> CubePaint {
    let [top, front, side, edge, label] = if background[0] > 0.5 {
        [0xffffff, 0xeef1f6, 0xdce1eb, 0xaeb6c6, 0x1e2430]
    } else if background[..3].iter().all(|channel| *channel < 0.01) {
        [0x212734, 0x0a0a0d, 0x141820, 0xa7aebd, 0xffffff]
    } else {
        [0x3b4152, 0x2b303e, 0x1e222d, 0x4b5368, 0xeceef2]
    }
    .map(crate::theme::hex_rgb);
    CubePaint {
        faces: [top, front, side],
        edge,
        label,
    }
}
fn draw_contact_shadow(list: &imgui::DrawListMut, faces: &[ShownFace], half: f32, alpha: f32) {
    let Some((center, bottom)) = shadow_anchor(faces) else {
        return;
    };
    for (width, height) in [(1.2, 0.14), (1., 0.10), (0.8, 0.06)] {
        let outline = (0..24)
            .map(|index| {
                let (sin, cos) = (index as f32 * std::f32::consts::TAU / 24.).sin_cos();
                [
                    center + half * width * cos,
                    bottom + 2. + half * height * sin,
                ]
            })
            .collect();
        list.add_polyline(outline, [0., 0., 0., 0.08 * alpha])
            .filled(true)
            .build();
    }
}

fn shadow_anchor(faces: &[ShownFace]) -> Option<(f32, f32)> {
    let first = faces.first()?;
    let (mut left, mut right, mut bottom) = (
        first.corners[0][0],
        first.corners[0][0],
        first.corners[0][1],
    );
    for &[x, y] in faces.iter().flat_map(|face| &face.corners) {
        left = left.min(x);
        right = right.max(x);
        bottom = bottom.max(y);
    }
    Some(((left + right) / 2., bottom))
}

fn draw_home(list: &imgui::DrawListMut, [x, y]: [f32; 2], color: [f32; 4]) {
    list.add_polyline(vec![[x - 7., y], [x, y - 6.], [x + 7., y]], color)
        .thickness(1.4)
        .build();
    list.add_polyline(
        vec![
            [x - 5., y - 1.],
            [x - 5., y + 6.],
            [x + 5., y + 6.],
            [x + 5., y - 1.],
        ],
        color,
    )
    .thickness(1.4)
    .build();
}

fn draw_arrows(
    list: &imgui::DrawListMut,
    layout: &GuiOrientationLayout,
    origin: [f32; 2],
    color: [f32; 4],
) {
    let at = |point: [f32; 2]| [origin[0] + point[0], origin[1] + point[1]];
    const R: f32 = 5.;
    let [x, y] = at(layout.step_right);
    draw_arrow_triangle(list, [x + R, y], [x - R / 2., y], color);
    let [x, y] = at(layout.step_left);
    draw_arrow_triangle(list, [x - R, y], [x + R / 2., y], color);
    let [x, y] = at(layout.step_up);
    draw_arrow_triangle(list, [x, y - R], [x, y + R / 2.], color);
    let [x, y] = at(layout.step_down);
    draw_arrow_triangle(list, [x, y + R], [x, y - R / 2.], color);
    draw_roll_arc(list, at(layout.roll_upper), 1., color);
    draw_roll_arc(list, at(layout.roll_lower), -1., color);
}

fn draw_arrow_triangle(list: &imgui::DrawListMut, tip: [f32; 2], base: [f32; 2], color: [f32; 4]) {
    let across = [-(tip[1] - base[1]), tip[0] - base[0]];
    let a = [base[0] + across[0], base[1] + across[1]];
    let b = [base[0] - across[0], base[1] - across[1]];
    list.add_triangle(tip, a, b, color).filled(true).build();
}

fn draw_roll_arc(list: &imgui::DrawListMut, center: [f32; 2], direction: f32, color: [f32; 4]) {
    let arc: Vec<_> = (0..=12)
        .map(|step| {
            let angle = 0.8 + step as f32 * 3.8 / 12.;
            [
                center[0] + direction * 5. * angle.cos(),
                center[1] + 5. * angle.sin(),
            ]
        })
        .collect();
    list.add_polyline(arc.clone(), color).thickness(1.4).build();
    let [tx, ty] = arc[12];
    let head = vec![
        [tx - direction * 4., ty - 3.],
        [tx, ty],
        [tx - direction * 4., ty + 3.],
    ];
    list.add_polyline(head, color).thickness(1.4).build();
}
