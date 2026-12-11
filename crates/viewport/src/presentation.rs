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
            .map(|(points, normals, color, face_index)| {
                display_triangle(points, normals, color, face_index)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let scene = Self {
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

fn display_triangle(
    positions: [[f64; 3]; 3],
    normals: Option<[[f64; 3]; 3]>,
    color: [f32; 4],
    face_index: Option<usize>,
) -> Result<ViewportTriangle, String> {
    let converted = positions.map(|point| point.map(|value| value as f32));
    if converted.iter().flatten().any(|value| !value.is_finite()) {
        return Err(format!(
            "display triangle {positions:?}: expected coordinates representable as finite display floats"
        ));
    }
    let converted_normals = normals.map(|n| n.map(|vec| vec.map(|value| value as f32)));
    if converted_normals
        .iter()
        .flatten()
        .flatten()
        .any(|value| !value.is_finite())
    {
        return Err(format!(
            "display triangle normals {normals:?}: expected finite display normals"
        ));
    }
    Ok(ViewportTriangle {
        positions: converted,
        normals: converted_normals,
        color,
        face_index,
    })
}

#[cfg(test)]
mod tests;
