// SPDX-License-Identifier: GPL-2.0-only
use crate::{ViewportScene, ViewportTriangle};

impl ViewportScene {
    /// Convert colored derived triangles and reject coordinates or colors that cannot be displayed.
    /// Example: `ViewportScene::from_colored_triangles([0.; 3], &triangles)?`.
    pub fn from_colored_triangles(
        background: [f64; 3],
        triangles: &[([[f64; 3]; 3], [f32; 4])],
    ) -> Result<Self, String> {
        Self::from_indexed_triangles(
            background,
            triangles
                .iter()
                .map(|&(points, color)| (points, color, None)),
        )
    }

    /// Convert triangles with optional zero-based face ordinals in ascending face order.
    /// Example: `ViewportScene::from_indexed_triangles(background, [(points, color, Some(0))])?`.
    pub fn from_indexed_triangles(
        background: [f64; 3],
        triangles: impl IntoIterator<Item = ([[f64; 3]; 3], [f32; 4], Option<usize>)>,
    ) -> Result<Self, String> {
        Self::from_shaded_triangles(
            background,
            triangles
                .into_iter()
                .map(|(points, color, face_index)| (points, None, color, face_index)),
        )
    }

    /// Convert triangles with optional analytical per-vertex normals and face ordinals.
    /// Example: `ViewportScene::from_shaded_triangles(background, [(points, normals, color, Some(0))])?`.
    pub fn from_shaded_triangles(
        background: [f64; 3],
        triangles: impl IntoIterator<
            Item = (
                [[f64; 3]; 3],
                Option<[[f64; 3]; 3]>,
                [f32; 4],
                Option<usize>,
            ),
        >,
    ) -> Result<Self, String> {
        let triangles = triangles
            .into_iter()
            .map(display_triangle)
            .collect::<Result<_, _>>()?;
        Self::from_validated(background, triangles)
    }

    fn from_validated(
        background: [f64; 3],
        triangles: Vec<ViewportTriangle>,
    ) -> Result<Self, String> {
        let scene = Self {
            dotted_faces: Default::default(),
            edge_colors: Default::default(),
            background,
            triangles,
        };
        scene.validate()?;
        Ok(scene)
    }

    /// Combine ordered scene meshes while keeping face ordinals distinct.
    /// Example: `assembly.append_triangles(component)`.
    pub fn append_triangles(&mut self, other: Self) {
        let offset = self
            .triangles
            .iter()
            .rev()
            .find_map(|triangle| triangle.face_index)
            .map_or(0, |index| index + 1);
        self.triangles
            .extend(other.triangles.into_iter().map(|mut triangle| {
                triangle.face_index = triangle.face_index.map(|index| index + offset);
                triangle
            }));
    }
}

type ShadedTriangleInput = (
    [[f64; 3]; 3],
    Option<[[f64; 3]; 3]>,
    [f32; 4],
    Option<usize>,
);

fn display_triangle(
    (positions, normals, color, face_index): ShadedTriangleInput,
) -> Result<ViewportTriangle, String> {
    let positions = finite_triple(
        positions,
        "display triangle",
        "coordinates representable as finite display floats",
    )?;
    let normals = normals
        .map(|n| finite_triple(n, "display triangle normals", "finite display normals"))
        .transpose()?;
    Ok(ViewportTriangle {
        positions,
        normals,
        color,
        face_index,
    })
}

fn finite_triple(
    triple: [[f64; 3]; 3],
    label: &str,
    expected: &str,
) -> Result<[[f32; 3]; 3], String> {
    let converted = triple.map(|vec| vec.map(|value| value as f32));
    if converted.iter().flatten().any(|value| !value.is_finite()) {
        return Err(format!("{label} {triple:?}: expected {expected}"));
    }
    Ok(converted)
}

#[cfg(test)]
mod tests;
