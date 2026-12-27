// SPDX-License-Identifier: GPL-2.0-only
use super::sketch_marker::SketchPointGlyph;
use super::sketch_vertices;
use crate::ViewportPlaneFrame;
use martensite_tkernel::{
    quantity::{Color, ColorRgba, ColorSpace},
    standard::Handle,
};
use martensite_tkservice::{aspect::AspectTypeOfLine, graphic3d::*};
use martensite_tkv3d::v3d::V3dViewer;
use oblikovati_command_core::{
    SketchLineStyle, SketchPointStyle, SketchRenderPlane, SketchRenderPrimitive,
};

pub(super) struct SketchStructure(pub(super) Handle<Graphic3dStructure>);
impl Drop for SketchStructure {
    fn drop(&mut self) {
        self.0.remove();
    }
}

pub(super) fn build_primitive(
    viewer: &V3dViewer,
    primitive: &SketchRenderPrimitive,
) -> Result<SketchStructure, String> {
    match primitive {
        SketchRenderPrimitive::Point2D { .. } | SketchRenderPrimitive::Point3D { .. } => {
            build_point_primitive(viewer, primitive)
        }
        SketchRenderPrimitive::Paths2D { .. } | SketchRenderPrimitive::Paths3D { .. } => {
            build_paths_primitive(viewer, primitive)
        }
    }
}

fn build_point_primitive(
    viewer: &V3dViewer,
    primitive: &SketchRenderPrimitive,
) -> Result<SketchStructure, String> {
    use SketchRenderPrimitive as P;
    match primitive {
        P::Point2D { .. } => build_point_2d(viewer, primitive),
        P::Point3D {
            position,
            style,
            color,
            transient,
        } => point_3d(viewer, *position, glyph(*style), color, *transient),
        _ => unreachable!(),
    }
}

fn build_point_2d(
    viewer: &V3dViewer,
    p: &SketchRenderPrimitive,
) -> Result<SketchStructure, String> {
    let SketchRenderPrimitive::Point2D {
        plane,
        position,
        style,
        color,
        transient,
    } = p
    else {
        unreachable!()
    };
    let frame = plane_frame(plane)?;
    point(viewer, frame, *position, glyph(*style), color, *transient)
}

fn build_paths_primitive(
    viewer: &V3dViewer,
    primitive: &SketchRenderPrimitive,
) -> Result<SketchStructure, String> {
    use SketchRenderPrimitive as P;
    match primitive {
        P::Paths2D { .. } => build_paths_2d(viewer, primitive),
        P::Paths3D { .. } => build_paths_3d(viewer, primitive),
        _ => unreachable!(),
    }
}

fn build_paths_2d(
    viewer: &V3dViewer,
    p: &SketchRenderPrimitive,
) -> Result<SketchStructure, String> {
    let SketchRenderPrimitive::Paths2D {
        plane,
        paths,
        color,
        line_style,
        width,
        transient,
    } = p
    else {
        unreachable!()
    };
    let (frame, kind) = (plane_frame(plane)?, line_kind(*line_style));
    curve_paths_styled(viewer, frame, paths, color, kind, *width, *transient)
}

fn build_paths_3d(
    viewer: &V3dViewer,
    p: &SketchRenderPrimitive,
) -> Result<SketchStructure, String> {
    let SketchRenderPrimitive::Paths3D {
        paths,
        color,
        line_style,
        width,
        transient,
    } = p
    else {
        unreachable!()
    };
    let kind = line_kind(*line_style);
    curve_paths_3d_styled(viewer, paths, color, kind, *width, *transient)
}

fn plane_frame(plane: &SketchRenderPlane) -> Result<ViewportPlaneFrame, String> {
    ViewportPlaneFrame::new(plane.origin, plane.x_axis, plane.y_axis)
}

fn glyph(style: SketchPointStyle) -> SketchPointGlyph {
    match style {
        SketchPointStyle::Dot => SketchPointGlyph::Dot,
        SketchPointStyle::Cross => SketchPointGlyph::Cross,
    }
}

fn line_kind(style: SketchLineStyle) -> AspectTypeOfLine {
    match style {
        SketchLineStyle::Solid => AspectTypeOfLine::Solid,
        SketchLineStyle::Dash => AspectTypeOfLine::Dash,
        SketchLineStyle::Dot => AspectTypeOfLine::Dot,
        SketchLineStyle::DotDash => AspectTypeOfLine::Dotdash,
    }
}

pub(super) fn grouped_structure(
    viewer: &V3dViewer,
    transient: bool,
) -> Result<(SketchStructure, Handle<dyn Graphic3dGroup>), String> {
    let structure = SketchStructure(
        Graphic3dStructure::new(&viewer.structure_manager(), &Handle::default())
            .map_err(|cause| cause.to_string())?,
    );
    // Transient geometry must not change Fit/Home or take part in model depth tests.
    // Committed geometry participates in framing; both paths share depth-independent drawing.
    structure.0.set_infinite_state(transient);
    structure.0.set_z_layer(GRAPHIC3D_ZLAYER_ID_TOPMOST);
    let group = structure.0.new_group().map_err(|cause| cause.to_string())?;
    Ok((structure, group))
}

pub(super) fn curve_paths_styled<P: AsRef<[[f64; 2]]>>(
    viewer: &V3dViewer,
    plane: ViewportPlaneFrame,
    paths: &[P],
    color: &oblikovati_api::types::Rgba,
    kind: AspectTypeOfLine,
    width: f64,
    transient: bool,
) -> Result<SketchStructure, String> {
    let (structure, group) = grouped_structure(viewer, transient)?;
    line_aspect(&group, color, kind, width)?;
    if !paths.is_empty() {
        group.add_primitive_array(&sketch_vertices::polylines(plane, paths)?.cast(), true);
    }
    Ok(structure)
}

pub(super) fn line_aspect(
    group: &Handle<dyn Graphic3dGroup>,
    color: &oblikovati_api::types::Rgba,
    kind: AspectTypeOfLine,
    width: f64,
) -> Result<(), String> {
    let rgba = srgb_rgba(color)?;
    let style = Handle::new(
        Graphic3dAspectLine3d::new(*rgba.rgb(), kind, width).map_err(|cause| cause.to_string())?,
    );
    style.set_interior_color_rgba(rgba);
    // v0.7 line rasterization admits blending through the explicit MaskBlend aspect.
    style.set_alpha_mode(Graphic3dAlphaMode::MaskBlend, 0.);
    group.set_group_primitives_aspect(&style.cast());
    Ok(())
}

pub(super) fn curve_paths_3d_styled<P: AsRef<[[f64; 3]]>>(
    viewer: &V3dViewer,
    paths: &[P],
    color: &oblikovati_api::types::Rgba,
    kind: AspectTypeOfLine,
    width: f64,
    transient: bool,
) -> Result<SketchStructure, String> {
    let (structure, group) = grouped_structure(viewer, transient)?;
    line_aspect(&group, color, kind, width)?;
    if !paths.is_empty() {
        group.add_primitive_array(&sketch_vertices::polylines_3d(paths)?.cast(), true);
    }
    Ok(structure)
}

pub(super) fn point_3d(
    viewer: &V3dViewer,
    position: [f64; 3],
    glyph: SketchPointGlyph,
    color: &oblikovati_api::types::Rgba,
    transient: bool,
) -> Result<SketchStructure, String> {
    let (structure, group) = grouped_structure(viewer, transient)?;
    marker_aspect(&group, glyph, color)?;
    let vertices = sketch_vertices::point_3d(position)?;
    group.add_primitive_array(&vertices.cast(), true);
    Ok(structure)
}

pub(super) fn point(
    viewer: &V3dViewer,
    plane: ViewportPlaneFrame,
    point: [f64; 2],
    glyph: SketchPointGlyph,
    color: &oblikovati_api::types::Rgba,
    transient: bool,
) -> Result<SketchStructure, String> {
    let (structure, group) = grouped_structure(viewer, transient)?;
    marker_aspect(&group, glyph, color)?;
    let vertices = sketch_vertices::point(plane, point)?;
    group.add_primitive_array(&vertices.cast(), true);
    Ok(structure)
}

pub(super) fn marker_aspect(
    group: &Handle<dyn Graphic3dGroup>,
    glyph: SketchPointGlyph,
    color: &oblikovati_api::types::Rgba,
) -> Result<(), String> {
    let rgba = srgb_rgba(color)?;
    let style = Handle::new(super::sketch_marker::theme_marker(rgba, glyph)?);
    style.set_interior_color_rgba(rgba);
    // v0.7 line rasterization admits blending through the explicit MaskBlend aspect.
    style.set_alpha_mode(Graphic3dAlphaMode::MaskBlend, 0.);
    group.set_group_primitives_aspect(&style.cast());
    Ok(())
}

fn srgb_rgba(value: &oblikovati_api::types::Rgba) -> Result<ColorRgba, String> {
    let color = Color::new(
        f64::from(value.r),
        f64::from(value.g),
        f64::from(value.b),
        ColorSpace::Srgb,
    )
    .map_err(|cause| {
        format!("sketch colour {value:?}: expected sRGB channels in [0, 1]: {cause}")
    })?;
    Ok(ColorRgba::from_rgb(color, value.a))
}

pub(super) fn structures_world_bounds(
    structures: &[SketchStructure],
    hidden: Option<usize>,
) -> Result<Option<[[f64; 3]; 2]>, String> {
    let mut combined: Option<[[f64; 3]; 2]> = None;
    for (index, structure) in structures.iter().enumerate() {
        if Some(index) == hidden || structure.0.is_infinite() {
            continue;
        }
        let Some(box_bounds) = structure_world_bounds(&structure.0)? else {
            continue;
        };
        combined = Some(merge_optional_bounds(combined, box_bounds));
    }
    Ok(combined)
}

fn structure_world_bounds(
    structure: &Handle<Graphic3dStructure>,
) -> Result<Option<[[f64; 3]; 2]>, String> {
    let bbox = structure.min_max_values(false);
    if bbox.is_void() || bbox.is_whole() {
        return Ok(None);
    }
    let low = bbox.corner_min().map_err(|cause| cause.to_string())?;
    let high = bbox.corner_max().map_err(|cause| cause.to_string())?;
    let bounds = [[low.x(), low.y(), low.z()], [high.x(), high.y(), high.z()]];
    if bounds.iter().flatten().any(|v| !v.is_finite()) {
        return Err(format!(
            "sketch display bounds {bounds:?}: expected finite bounds"
        ));
    }
    Ok(Some(bounds))
}

fn merge_optional_bounds(current: Option<[[f64; 3]; 2]>, next: [[f64; 3]; 2]) -> [[f64; 3]; 2] {
    let Some([low, high]) = current else {
        return next;
    };
    [
        std::array::from_fn(|axis| low[axis].min(next[0][axis])),
        std::array::from_fn(|axis| high[axis].max(next[1][axis])),
    ]
}
