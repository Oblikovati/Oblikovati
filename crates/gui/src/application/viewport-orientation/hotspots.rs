// SPDX-License-Identifier: GPL-2.0-only
//! Use the same projected regions for hover ink and orientation commands.
use super::*;
use cube::inside;

pub(super) struct CubeHit {
    pub(super) regions: Vec<[[f32; 2]; 4]>,
    pub(super) command: GuiOrientCommand,
}

impl CubeHit {
    pub(super) fn outline(&self) -> Vec<[f32; 2]> {
        let mut edges = Vec::new();
        for region in &self.regions {
            for index in 0..4 {
                let edge = [region[index], region[(index + 1) % 4]];
                if let Some(shared) = edges.iter().position(|other| *other == [edge[1], edge[0]]) {
                    edges.swap_remove(shared);
                } else {
                    edges.push(edge);
                }
            }
        }
        let first = edges.swap_remove(0);
        let mut outline = Vec::with_capacity(edges.len() + 2);
        outline.extend(first);
        while let Some(next) = edges
            .iter()
            .position(|edge| Some(&edge[0]) == outline.last())
        {
            outline.push(edges.swap_remove(next)[1]);
        }
        debug_assert!(edges.is_empty());
        outline
    }
}

const BEVEL_BOUNDARY: f32 = 0.84;

pub(super) fn cube_hit(
    point: [f32; 2],
    axes: &GuiViewAxes,
    layout: &GuiOrientationLayout,
    faces: &[ShownFace],
    origin: [f32; 2],
) -> Option<CubeHit> {
    let shown = faces.iter().find(|face| inside(point, &face.corners))?;
    let (across, down) = face_local_coords(point, shown, layout.half);
    let face_on = shown.facing > FACE_ON;
    let boundary = if face_on { 0.6 } else { BEVEL_BOUNDARY };
    let (h, v) = (strip(across, boundary), strip(down, boundary));
    let command = hit_command(shown.face, axes, face_on, h, v);
    let regions = hit_regions(
        faces,
        (shown.face, h, v, boundary),
        command,
        (axes, layout, origin),
    );
    Some(CubeHit { regions, command })
}

fn face_local_coords(point: [f32; 2], shown: &ShownFace, half: f32) -> (f32, f32) {
    let [[rx, ry], [dx, dy]] = shown.label_basis(half);
    let [left, bottom] = shown.corners[0];
    let [x, y] = [point[0] - left, point[1] - bottom];
    let det = (rx * dy - ry * dx) * half;
    ((x * dy - y * dx) / det - 1., (rx * y - ry * x) / det + 1.)
}

fn hit_regions(
    faces: &[ShownFace],
    (face, h, v, boundary): (GuiCubeFace, i8, i8, f32),
    command: GuiOrientCommand,
    (axes, layout, origin): (&GuiViewAxes, &GuiOrientationLayout, [f32; 2]),
) -> Vec<[[f32; 2]; 4]> {
    let proj =
        |f, hh, vv| region(f, hh, vv, boundary).map(|p| cube::project(p, axes, layout, origin));
    let GuiOrientCommand::Bevel(dir) = command else {
        return vec![proj(face, h, v)];
    };
    let dir = dir.map(f32::from);
    faces
        .iter()
        .filter(|s| s.facing <= FACE_ON && dot(dir, s.face.normal()) == 1.)
        .map(|s| {
            let f = s.face;
            proj(
                f,
                dot(dir, f.reading()) as i8,
                -dot(dir, cross(f.normal(), f.reading())) as i8,
            )
        })
        .collect()
}

fn region(face: GuiCubeFace, horizontal: i8, vertical: i8, boundary: f32) -> [[f32; 3]; 4] {
    let [xmin, xmax] = limits(horizontal, boundary);
    let [ymin, ymax] = limits(vertical, boundary);
    let normal = face.normal();
    let reading = face.reading();
    let up = cross(normal, reading);
    [(xmin, ymax), (xmax, ymax), (xmax, ymin), (xmin, ymin)]
        .map(|(u, v)| std::array::from_fn(|i| normal[i] + u * reading[i] - v * up[i]))
}

fn strip(value: f32, boundary: f32) -> i8 {
    if value > boundary {
        1
    } else if value < -boundary {
        -1
    } else {
        0
    }
}

fn limits(side: i8, boundary: f32) -> [f32; 2] {
    match side {
        -1 => [-1., -boundary],
        1 => [boundary, 1.],
        _ => [-boundary, boundary],
    }
}

fn hit_command(
    face: GuiCubeFace,
    axes: &GuiViewAxes,
    face_on: bool,
    horizontal: i8,
    vertical: i8,
) -> GuiOrientCommand {
    if horizontal == 0 && vertical == 0 {
        return GuiOrientCommand::Face(face);
    }
    if !face_on {
        let normal = face.normal();
        let reading = face.reading();
        let up = cross(normal, reading);
        return GuiOrientCommand::Bevel(std::array::from_fn(|axis| {
            normal[axis] as i8 + reading[axis] as i8 * horizontal - up[axis] as i8 * vertical
        }));
    }
    face_on_rim(face, axes, horizontal, vertical)
}

fn face_on_rim(
    face: GuiCubeFace,
    axes: &GuiViewAxes,
    horizontal: i8,
    vertical: i8,
) -> GuiOrientCommand {
    // The strips rotate with the label basis when the face is rolled.
    let reading = face.reading();
    let up = cross(face.normal(), reading);
    let offset =
        std::array::from_fn(|i| reading[i] * f32::from(horizontal) - up[i] * f32::from(vertical));
    if horizontal != 0 && vertical != 0 {
        return GuiOrientCommand::Corner {
            right: dot(offset, axes.right) > 0.,
            up: dot(offset, axes.up) > 0.,
        };
    }
    GuiOrientCommand::Face(GuiCubeFace::nearest(offset))
}
