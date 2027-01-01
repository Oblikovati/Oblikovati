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

mod face_edges;
#[cfg(test)]
mod face_edges_tests;
mod mesh_palette;
pub(crate) use face_edges::face_edges;

/// The color of a face in the picture.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum FacePaint {
    /// The color of the part.
    Own,
    /// The gray that has the same brightness.
    Gray,
    /// One color for all faces, without light.
    Flat([f32; 4]),
}

/// How the faces show.
#[derive(Clone, Copy)]
pub(crate) struct SolidStyle<'a> {
    pub paint: FacePaint,
    pub debug: MeshDebug,
    pub diagnostic: Option<&'a ViewportDiagnosticShader>,
}

impl FacePaint {
    fn color(self, own: [f32; 4]) -> [f32; 4] {
        match self {
            Self::Own => own,
            Self::Flat(color) => color,
            Self::Gray => {
                let [r, g, b, alpha] = own;
                // The luminance of linear channels, ITU-R BT.709.
                let gray = 0.2126 * r + 0.7152 * g + 0.0722 * b;
                [gray, gray, gray, alpha]
            }
        }
    }
}

struct ResolvedTriangle<'a> {
    triangle: &'a ViewportTriangle,
    color: [f32; 4],
    normal_debug: bool,
    unlit: bool,
}

pub(crate) fn build_scene(
    viewer: &V3dViewer,
    triangles: &[ViewportTriangle],
    style: SolidStyle<'_>,
    camera: ViewportCamera,
) -> Result<Vec<Handle<Graphic3dStructure>>, String> {
    // Match the signed capacity of the native vertex and index arrays.
    let max_triangles = i32::MAX as usize / 3;
    let use_diagnostic = style.diagnostic.is_some() && style.debug == MeshDebug::default();
    let shaded = diagnostic_triangles(triangles, style, camera, use_diagnostic);
    let active = if use_diagnostic { &shaded } else { triangles };
    let mut resolved = resolve_triangles(active, style.debug, use_diagnostic);
    apply_face_paint(&mut resolved, style.paint);
    resolved
        .chunk_by(same_opaque_batch)
        .flat_map(|run| run.chunks(max_triangles))
        .map(|batch| build_batch(viewer, batch))
        .collect()
}

fn diagnostic_triangles(
    triangles: &[ViewportTriangle],
    style: SolidStyle<'_>,
    camera: ViewportCamera,
    use_diagnostic: bool,
) -> Vec<ViewportTriangle> {
    match style.diagnostic.filter(|_| use_diagnostic) {
        Some(shader) => shader.shade_scene(triangles, camera),
        None => Vec::new(),
    }
}

fn apply_face_paint(resolved: &mut [ResolvedTriangle<'_>], paint: FacePaint) {
    if paint == FacePaint::Own {
        return;
    }
    for face in resolved {
        face.color = paint.color(face.color);
        face.unlit |= matches!(paint, FacePaint::Flat(_));
    }
}

fn resolve_triangles(
    triangles: &[ViewportTriangle],
    debug: MeshDebug,
    unlit: bool,
) -> Vec<ResolvedTriangle<'_>> {
    triangles
        .iter()
        .enumerate()
        .map(|(index, triangle)| resolve_triangle(index, triangle, debug, unlit))
        .collect()
}

fn resolve_triangle(
    index: usize,
    triangle: &ViewportTriangle,
    debug: MeshDebug,
    unlit: bool,
) -> ResolvedTriangle<'_> {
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
    if normal_debug {
        return Ok(normal_debug_aspect());
    }
    if unlit || color == crate::SECTION_CAP_COLOR {
        return unlit_aspect(color);
    }
    shaded_aspect(color)
}

fn normal_debug_aspect() -> Handle<Graphic3dAspects> {
    let aspects = Handle::new(Graphic3dAspects::default());
    aspects.set_polygon_offsets(0, 0., 0.);
    aspects.set_shading_model(Graphic3dTypeOfShadingModel::Unlit);
    aspects.set_distinguish(true);
    aspects.set_face_culling(Graphic3dTypeOfBackfacingModel::DoubleSided);
    aspects.set_interior_color(Color::named(NamedColor::GREEN));
    aspects.set_back_interior_color(Color::named(NamedColor::RED));
    aspects
}

fn unlit_aspect(color: [f32; 4]) -> Result<Handle<Graphic3dAspects>, String> {
    let aspects = Handle::new(Graphic3dAspects::default());
    aspects.set_polygon_offsets(0, 0., 0.);
    aspects.set_shading_model(Graphic3dTypeOfShadingModel::Unlit);
    let rgba = ColorRgba::new(color[0], color[1], color[2], color[3])
        .map_err(|error| error.to_string())?;
    aspects.set_interior_color_rgba(rgba);
    Ok(aspects)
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
    let rgba = ColorRgba::new(red, green, blue, alpha).map_err(|error| error.to_string())?;
    aspects.set_interior_color_rgba(rgba);
    apply_transparency(&aspects, alpha)?;
    Ok(aspects)
}

fn apply_transparency(aspects: &Graphic3dAspects, alpha: f32) -> Result<(), String> {
    if alpha >= 0.999 {
        return Ok(());
    }
    let mut material = aspects.front_material();
    material
        .set_transparency(1.0 - alpha)
        .map_err(|error| error.to_string())?;
    aspects.set_front_material(material);
    aspects.set_alpha_mode(Graphic3dAlphaMode::Blend, 0.);
    Ok(())
}

fn batch_vertices(
    batch: &[ResolvedTriangle<'_>],
) -> Result<Handle<Graphic3dArrayOfPrimitives>, String> {
    let count = batch_vertex_count(batch.len())?;
    let array = Graphic3dArrayOfPrimitives::new(
        Graphic3dTypeOfPrimitiveArray::Triangles,
        count,
        0,
        count,
        GRAPHIC3D_ARRAY_FLAGS_VERTEX_NORMAL,
    )
    .map_err(|error| error.to_string())?;
    let vertices = Handle::new(array);
    for item in batch {
        append_triangle(&vertices, item.triangle).map_err(|error| error.to_string())?;
    }
    Ok(vertices)
}

fn batch_vertex_count(triangles: usize) -> Result<i32, String> {
    triangles
        .checked_mul(3)
        .and_then(|value| i32::try_from(value).ok())
        .ok_or_else(|| {
            format!("viewport batch triangles {triangles}: expected 32-bit vertex count")
        })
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
