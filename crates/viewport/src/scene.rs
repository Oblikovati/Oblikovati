// SPDX-License-Identifier: GPL-2.0-only
use crate::{ViewportCamera, ViewportDiagnosticShader, ViewportTriangle};
use martensite_tkernel::{
    quantity::{Color, ColorRgba, NamedColor},
    standard::Handle,
};
use martensite_tkservice::graphic3d::*;
use martensite_tkv3d::v3d::V3dViewer;
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct MeshDebug {
    pub normals: bool,
    /// None for ordinary shading, Some(false) for faces, Some(true) for triangles.
    pub colors: Option<bool>,
}

mod mesh_palette;

struct ResolvedTriangle<'a> {
    triangle: &'a ViewportTriangle,
    color: [f32; 4],
    normal_debug: bool,
    unlit: bool,
}

pub(crate) fn build_scene(
    viewer: &V3dViewer,
    triangles: &[ViewportTriangle],
    debug: MeshDebug,
    diagnostic: Option<&ViewportDiagnosticShader>,
    camera: ViewportCamera,
) -> Result<Vec<Handle<Graphic3dStructure>>, String> {
    // Match the signed capacity of the native vertex and index arrays.
    let max_triangles = i32::MAX as usize / 3;
    let use_diagnostic = diagnostic.is_some() && debug == MeshDebug::default();
    let shaded: Vec<ViewportTriangle> = if use_diagnostic {
        diagnostic
            .expect("checked is_some")
            .shade_scene(triangles, camera)
    } else {
        Vec::new()
    };
    let active = if use_diagnostic { &shaded } else { triangles };
    let resolved = resolve_triangles(active, debug, use_diagnostic);
    resolved
        .chunk_by(same_opaque_batch)
        .flat_map(|run| run.chunks(max_triangles))
        .map(|batch| build_batch(viewer, batch))
        .collect()
}

fn resolve_triangles(
    triangles: &[ViewportTriangle],
    debug: MeshDebug,
    unlit: bool,
) -> Vec<ResolvedTriangle<'_>> {
    triangles
        .iter()
        .enumerate()
        .map(|(index, triangle)| {
            let color_index = match debug.colors {
                Some(true) => Some(index),
                Some(false) => triangle.face_index,
                None => None,
            };
            let color = color_index.map_or(triangle.color, mesh_palette::index_color);
            let normal_debug = debug.normals && color_index.is_none();
            ResolvedTriangle {
                triangle,
                color,
                normal_debug,
                unlit: unlit && color_index.is_none() && !normal_debug,
            }
        })
        .collect()
}

fn same_opaque_batch(first: &ResolvedTriangle<'_>, second: &ResolvedTriangle<'_>) -> bool {
    first.color[3].to_bits() == 1_f32.to_bits()
        && first.color.map(f32::to_bits) == second.color.map(f32::to_bits)
        && first.normal_debug == second.normal_debug
        && first.unlit == second.unlit
}

fn build_batch(
    viewer: &V3dViewer,
    batch: &[ResolvedTriangle<'_>],
) -> Result<Handle<Graphic3dStructure>, String> {
    let [first, ..] = batch else {
        return Err("viewport triangle batch: expected at least one triangle".into());
    };
    let structure = Graphic3dStructure::new(&viewer.structure_manager(), &Handle::default())
        .map_err(|error| error.to_string())?;
    let group = structure.new_group().map_err(|error| error.to_string())?;
    let aspects = triangle_aspect(first.color, first.normal_debug, first.unlit)?;
    group.set_group_primitives_aspect(&aspects.cast());
    group.add_primitive_array(&batch_vertices(batch)?.cast(), true);
    Ok(structure)
}
fn triangle_aspect(
    color: [f32; 4],
    normal_debug: bool,
    unlit: bool,
) -> Result<Handle<Graphic3dAspects>, String> {
    let aspects = Handle::new(Graphic3dAspects::default());
    aspects.set_polygon_offsets(0, 0., 0.);
    if normal_debug {
        aspects.set_shading_model(Graphic3dTypeOfShadingModel::Unlit);
        aspects.set_distinguish(true);
        aspects.set_face_culling(Graphic3dTypeOfBackfacingModel::DoubleSided);
        aspects.set_interior_color(Color::named(NamedColor::GREEN));
        aspects.set_back_interior_color(Color::named(NamedColor::RED));
        return Ok(aspects);
    }
    if unlit || color == crate::SECTION_CAP_COLOR {
        aspects.set_shading_model(Graphic3dTypeOfShadingModel::Unlit);
        aspects.set_interior_color_rgba(
            ColorRgba::new(color[0], color[1], color[2], color[3])
                .map_err(|error| error.to_string())?,
        );
        return Ok(aspects);
    }
    shaded_aspect(color)
}

/// The lit surface style of the scene for one linear color; the client graphics have it too.
pub(crate) fn shaded_aspect(color: [f32; 4]) -> Result<Handle<Graphic3dAspects>, String> {
    let aspects = Handle::new(Graphic3dAspects::default());
    aspects.set_polygon_offsets(0, 0., 0.);
    aspects.set_shading_model(Graphic3dTypeOfShadingModel::Phong);
    // #4044: use the full scene color as ambient reflectance, as in the Go shaded view.
    aspects.change_front_material(|material| {
        material.set_ambient_color(Color::named(NamedColor::WHITE))
    });
    let [red, green, blue, alpha] = color;
    aspects.set_interior_color_rgba(
        ColorRgba::new(red, green, blue, alpha).map_err(|error| error.to_string())?,
    );
    if alpha < 0.999 {
        let mut material = aspects.front_material();
        material
            .set_transparency(1.0 - alpha)
            .map_err(|error| error.to_string())?;
        aspects.set_front_material(material);
        aspects.set_alpha_mode(Graphic3dAlphaMode::Blend, 0.);
    }
    Ok(aspects)
}
fn batch_vertices(
    batch: &[ResolvedTriangle<'_>],
) -> Result<Handle<Graphic3dArrayOfPrimitives>, String> {
    let count = batch
        .len()
        .checked_mul(3)
        .and_then(|value| i32::try_from(value).ok())
        .ok_or_else(|| {
            format!(
                "viewport batch triangles {}: expected 32-bit vertex count",
                batch.len()
            )
        })?;
    let vertices = Handle::new(
        Graphic3dArrayOfPrimitives::new(
            Graphic3dTypeOfPrimitiveArray::Triangles,
            count,
            0,
            count,
            GRAPHIC3D_ARRAY_FLAGS_VERTEX_NORMAL,
        )
        .map_err(|error| error.to_string())?,
    );
    for item in batch {
        append_triangle(&vertices, item.triangle).map_err(|error| error.to_string())?;
    }
    Ok(vertices)
}

fn append_triangle(
    vertices: &Graphic3dArrayOfPrimitives,
    triangle: &ViewportTriangle,
) -> Result<(), martensite_tkernel::standard::Failure> {
    let normals = triangle
        .normals
        .unwrap_or_else(|| [crate::render_normal::triangle_normal(triangle.positions); 3]);
    let [a, b, c] = triangle.positions;
    let [na, nb, nc] = normals;
    let a = vertices.add_vertex_normal(a, na)?;
    let b = vertices.add_vertex_normal(b, nb)?;
    let c = vertices.add_vertex_normal(c, nc)?;
    vertices.add_edges3(a, b, c)?;
    Ok(())
}

#[cfg(test)]
mod tests;
