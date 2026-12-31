// SPDX-License-Identifier: GPL-2.0-only
//! Depth-tested datum overlays, separate from solid scene structures.
use super::{RenderView, sketch_structure::SketchStructure};
use crate::{ViewportDatumAxis, ViewportDatumPlane};
use martensite_tkernel::{
    quantity::{Color, ColorRgba, ColorSpace},
    standard::Handle,
};
use martensite_tkservice::{aspect::AspectTypeOfLine, graphic3d::*};
use martensite_tkv3d::v3d::V3dViewer;
use oblikovati_api::types::Rgba;

#[derive(Default)]
pub(super) struct DatumOverlay {
    source: Vec<ViewportDatumPlane>,
    axes_source: Vec<ViewportDatumAxis>,
    structures: Vec<SketchStructure>,
    axis_structures: Vec<SketchStructure>,
    /// It does not count as a datum for Fit and Home.
    pub(super) grid: super::sketch_grid::SketchGridOverlay,
}

impl RenderView {
    pub(crate) fn datum_planes(&mut self, planes: &[ViewportDatumPlane]) -> Result<bool, String> {
        if self.datums.source == planes {
            return Ok(false);
        }
        let structures = build_planes(&self.viewer, planes)?;
        for structure in &structures {
            structure.0.display();
        }
        self.datums.source = planes.to_vec();
        self.datums.structures = structures;
        Ok(true)
    }

    pub(crate) fn datum_axes(&mut self, axes: &[ViewportDatumAxis]) -> Result<bool, String> {
        if self.datums.axes_source == axes {
            return Ok(false);
        }
        let over_faces = axes.iter().any(|axis| axis.over_faces);
        let layer = over_faces.then(|| self.layers_over_faces()).transpose()?;
        let structures = build_axes(&self.viewer, axes, layer)?;
        for structure in &structures {
            structure.0.display();
        }
        self.datums.axes_source = axes.to_vec();
        self.datums.axis_structures = structures;
        Ok(true)
    }
}

impl DatumOverlay {
    pub(super) fn is_empty(&self) -> bool {
        self.structures.is_empty() && self.axis_structures.is_empty()
    }
    pub(super) fn clear(&mut self) {
        self.structures.clear();
        self.axis_structures.clear();
        self.source.clear();
        self.axes_source.clear();
        self.grid.clear();
    }
}

fn build_planes(
    viewer: &V3dViewer,
    planes: &[ViewportDatumPlane],
) -> Result<Vec<SketchStructure>, String> {
    let mut structures = Vec::with_capacity(planes.len() * 2);
    for plane in planes {
        plane.validate()?;
        structures.push(fill(viewer, plane)?);
        structures.push(border(viewer, plane)?);
    }
    Ok(structures)
}

fn build_axes(
    viewer: &V3dViewer,
    axes: &[ViewportDatumAxis],
    over_faces: Option<[Graphic3dZLayerId; 2]>,
) -> Result<Vec<SketchStructure>, String> {
    for axis in axes {
        axis.validate()?;
    }
    // The outline of a curved edge has hundreds of segments; one structure for each is slow.
    let runs = axes.chunk_by(|a, b| {
        let style = |it: &ViewportDatumAxis| (it.selected, it.over_faces, it.width.to_bits());
        style(a) == style(b) && a.color == b.color
    });
    let layer = |axis: &ViewportDatumAxis| {
        let [dashed, solid] = over_faces.filter(|_| axis.over_faces)?;
        Some(if axis.selected { solid } else { dashed })
    };
    let built = runs.map(|run| axis_lines(viewer, run, layer(&run[0])));
    built.collect()
}

/// Draw segments that have the style of the first one; `chunk_by` never gives an empty run.
fn axis_lines(
    viewer: &V3dViewer,
    run: &[ViewportDatumAxis],
    layer: Option<Graphic3dZLayerId>,
) -> Result<SketchStructure, String> {
    let axis = &run[0];
    let (structure, group) = new_group(viewer)?;
    if let Some(layer) = layer {
        structure.0.set_z_layer(layer);
    }
    let line_type = match (axis.selected, axis.over_faces) {
        (true, _) => AspectTypeOfLine::Solid,
        (_, true) => AspectTypeOfLine::Dash,
        _ => AspectTypeOfLine::Dotdash,
    };
    group.set_group_primitives_aspect(&axis_line_style(axis, line_type)?.cast());
    group.add_primitive_array(&axis_vertices(run)?.cast(), true);
    Ok(structure)
}

fn axis_line_style(
    axis: &ViewportDatumAxis,
    line_type: AspectTypeOfLine,
) -> Result<Handle<Graphic3dAspectLine3d>, String> {
    let rgba = color(&axis.color)?;
    let style = Handle::new(
        Graphic3dAspectLine3d::new(*rgba.rgb(), line_type, f64::from(axis.width))
            .map_err(|cause| cause.to_string())?,
    );
    style.set_interior_color_rgba(rgba);
    style.set_alpha_mode(Graphic3dAlphaMode::MaskBlend, 0.);
    Ok(style)
}

fn axis_vertices(run: &[ViewportDatumAxis]) -> Result<Handle<Graphic3dArrayOfPrimitives>, String> {
    let count = i32::try_from(run.len() * 2)
        .map_err(|cause| format!("{} overlay segments: {cause}", run.len()))?;
    let vertices = Handle::new(
        Graphic3dArrayOfPrimitives::new(Graphic3dTypeOfPrimitiveArray::Segments, count, 0, 0, 0)
            .map_err(|cause| cause.to_string())?,
    );
    for point in run.iter().flat_map(|axis| axis.endpoints) {
        vertices
            .add_vertex_f64(point[0], point[1], point[2])
            .map_err(|cause| cause.to_string())?;
    }
    Ok(vertices)
}

fn new_group(viewer: &V3dViewer) -> Result<(SketchStructure, Handle<dyn Graphic3dGroup>), String> {
    let structure = SketchStructure(
        Graphic3dStructure::new(&viewer.structure_manager(), &Handle::default())
            .map_err(|cause| cause.to_string())?,
    );
    let group = structure.0.new_group().map_err(|cause| cause.to_string())?;
    Ok((structure, group))
}

fn color(value: &Rgba) -> Result<ColorRgba, String> {
    let rgb = Color::new(
        f64::from(value.r),
        f64::from(value.g),
        f64::from(value.b),
        ColorSpace::Srgb,
    )
    .map_err(|cause| format!("datum color {value:?}: expected sRGB channels: {cause}"))?;
    Ok(ColorRgba::from_rgb(rgb, value.a))
}

fn fill(viewer: &V3dViewer, plane: &ViewportDatumPlane) -> Result<SketchStructure, String> {
    let (structure, group) = new_group(viewer)?;
    let style = Handle::new(Graphic3dAspects::default());
    style.set_shading_model(Graphic3dTypeOfShadingModel::Phong);
    style.set_interior_color_rgba(color(&plane.fill)?);
    let mut material = style.front_material();
    material
        .set_transparency(1. - plane.fill.a)
        .map_err(|cause| cause.to_string())?;
    style.set_front_material(material);
    style.set_alpha_mode(Graphic3dAlphaMode::Blend, 0.);
    group.set_group_primitives_aspect(&style.cast());
    let triangles = fill_vertices(plane)?;
    group.add_primitive_array(&triangles.cast(), true);
    Ok(structure)
}

fn fill_vertices(plane: &ViewportDatumPlane) -> Result<Handle<Graphic3dArrayOfPrimitives>, String> {
    let positions = plane.corners.map(|point| point.map(|value| value as f32));
    let normal = crate::render_normal::triangle_normal([positions[0], positions[1], positions[2]]);
    if normal == [0.; 3] {
        return Err(format!(
            "datum corners {:?}: expected a nondegenerate rectangle",
            plane.corners
        ));
    }
    let vertices = new_quad_array()?;
    for point in positions {
        vertices
            .add_vertex_normal(point, normal)
            .map_err(|c| c.to_string())?;
    }
    vertices.add_edges3(1, 2, 3).map_err(|c| c.to_string())?;
    vertices.add_edges3(1, 3, 4).map_err(|c| c.to_string())?;
    Ok(vertices)
}

fn new_quad_array() -> Result<Handle<Graphic3dArrayOfPrimitives>, String> {
    let array = Graphic3dArrayOfPrimitives::new(
        Graphic3dTypeOfPrimitiveArray::Triangles,
        4,
        0,
        6,
        GRAPHIC3D_ARRAY_FLAGS_VERTEX_NORMAL,
    )
    .map_err(|cause| cause.to_string())?;
    Ok(Handle::new(array))
}

fn border(viewer: &V3dViewer, plane: &ViewportDatumPlane) -> Result<SketchStructure, String> {
    let (structure, group) = new_group(viewer)?;
    let rgba = color(&plane.border)?;
    let style = Handle::new(
        Graphic3dAspectLine3d::new(*rgba.rgb(), AspectTypeOfLine::Solid, 1.)
            .map_err(|cause| cause.to_string())?,
    );
    style.set_interior_color_rgba(rgba);
    style.set_alpha_mode(Graphic3dAlphaMode::MaskBlend, 0.);
    group.set_group_primitives_aspect(&style.cast());
    group.add_primitive_array(&border_vertices(plane)?.cast(), true);
    Ok(structure)
}

fn border_vertices(
    plane: &ViewportDatumPlane,
) -> Result<Handle<Graphic3dArrayOfPrimitives>, String> {
    let vertices = Handle::new(
        Graphic3dArrayOfPrimitives::new(Graphic3dTypeOfPrimitiveArray::Polylines, 5, 1, 0, 0)
            .map_err(|cause| cause.to_string())?,
    );
    vertices.add_bound(5).map_err(|cause| cause.to_string())?;
    for point in plane.corners.into_iter().chain([plane.corners[0]]) {
        vertices
            .add_vertex_f64(point[0], point[1], point[2])
            .map_err(|cause| cause.to_string())?;
    }
    Ok(vertices)
}
