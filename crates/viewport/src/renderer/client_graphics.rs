// SPDX-License-Identifier: GPL-2.0-only
//! Draw the client graphics as separate structures over the solid scene (#4389).

mod arrays;
mod marks;
mod point_cloud;

use super::{RenderView, sketch_structure::SketchStructure};
use crate::{ViewportCorner, ViewportGraphic, ViewportGraphicShape as Shape, ViewportLinePattern};
use arrays::{Paint, linear};
use martensite_tkernel::{
    quantity::{Color, NamedColor},
    standard::Handle,
};
use martensite_tkmath::gp::Point3;
use martensite_tkservice::{
    aspect::{
        AspectPolygonOffsetMode, AspectTypeOfDisplayText, AspectTypeOfLine, AspectTypeOfStyleText,
    },
    graphic3d::*,
};
use martensite_tkv3d::v3d::V3dViewer;

const LABEL_FONT: &str = "DejaVu Sans";
/// The number of depth steps that a client graphic comes in front of a coplanar face.
const DEPTH_STEPS: f32 = 1.;
const MAX_PRIORITY: i64 = 64;

#[derive(Default)]
pub(super) struct ClientGraphicsOverlay {
    source: Vec<ViewportGraphic>,
    structures: Vec<SketchStructure>,
    scan: Option<SketchStructure>,
}

impl ClientGraphicsOverlay {
    pub(super) fn is_empty(&self) -> bool {
        self.structures.is_empty() && self.scan.is_none()
    }

    pub(super) fn clear(&mut self) {
        self.structures.clear();
        self.source.clear();
        self.scan = None;
    }
}

impl RenderView {
    /// Replace all client graphics. A graphic that cannot be built leaves the view as it was.
    pub(crate) fn client_graphics(
        &mut self,
        graphics: Vec<ViewportGraphic>,
    ) -> Result<bool, String> {
        if self.client_graphics.source == graphics {
            return Ok(false);
        }
        let built = graphics.iter().map(|graphic| build(&self.viewer, graphic));
        let structures = built.collect::<Result<Vec<_>, _>>()?;
        for structure in &structures {
            structure.0.display();
        }
        self.client_graphics.source = graphics;
        self.client_graphics.structures = structures;
        Ok(true)
    }
}

fn build(viewer: &V3dViewer, graphic: &ViewportGraphic) -> Result<SketchStructure, String> {
    let structure = SketchStructure(
        Graphic3dStructure::new(&viewer.structure_manager(), &Handle::default())
            .map_err(|cause| cause.to_string())?,
    );
    if graphic.on_top {
        structure.0.set_z_layer(GRAPHIC3D_ZLAYER_ID_TOPMOST);
    }
    let group = structure.0.new_group().map_err(|cause| cause.to_string())?;
    populate_group(&group, &graphic.shape, graphic.priority)?;
    Ok(structure)
}

fn populate_group(
    group: &Handle<dyn Graphic3dGroup>,
    shape: &Shape,
    priority: i64,
) -> Result<(), String> {
    match shape {
        Shape::Triangles(all) => add_triangles(group, all, priority),
        Shape::Lines {
            segments,
            pattern,
            width,
        } => add_lines(group, segments, (*pattern, *width), priority),
        Shape::Points { points, mark, size } => marks::add_points(group, points, *mark, *size),
        Shape::Label { .. } => add_shape_label(group, shape),
    }
}

fn add_shape_label(group: &Handle<dyn Graphic3dGroup>, shape: &Shape) -> Result<(), String> {
    let Shape::Label {
        at,
        text,
        size,
        boxed,
    } = shape
    else {
        return Ok(());
    };
    add_label(group, at, text, [*size as f32, f32::from(u8::from(*boxed))])
}

fn add_triangles(
    group: &Handle<dyn Graphic3dGroup>,
    all: &[[ViewportCorner; 3]],
    priority: i64,
) -> Result<(), String> {
    let paint = Paint::of(all.as_flattened());
    let aspect = paint.shaded_aspect()?;
    bring_forward(&*aspect, priority);
    group.set_group_primitives_aspect(&aspect.cast());
    group.add_primitive_array(&arrays::triangles(all, &paint)?.cast(), true);
    Ok(())
}

fn add_lines(
    group: &Handle<dyn Graphic3dGroup>,
    segments: &[[ViewportCorner; 2]],
    (pattern, width): (ViewportLinePattern, f64),
    priority: i64,
) -> Result<(), String> {
    let paint = Paint::of(segments.as_flattened());
    let aspect = line_aspect(&paint, pattern, width)?;
    bring_forward(&aspect, priority);
    group.set_group_primitives_aspect(&Handle::new(aspect).cast());
    group.add_primitive_array(&arrays::segments(segments, &paint)?.cast(), true);
    Ok(())
}

/// A client usually puts a graphic exactly on a face, thus the graphic must win at equal depth.
fn bring_forward(aspect: &dyn Graphic3dAspectsSource, priority: i64) {
    let steps = DEPTH_STEPS + priority.clamp(0, MAX_PRIORITY) as f32;
    aspect.set_polygon_offsets(AspectPolygonOffsetMode::ALL.0, -steps, -steps);
}

fn line_aspect(
    paint: &Paint,
    pattern: ViewportLinePattern,
    width: f64,
) -> Result<Graphic3dAspectLine3d, String> {
    let kind = match pattern {
        ViewportLinePattern::Continuous => AspectTypeOfLine::Solid,
        ViewportLinePattern::Dashed => AspectTypeOfLine::Dash,
        ViewportLinePattern::Dotted => AspectTypeOfLine::Dot,
    };
    let color = paint.base()?;
    let aspect = Graphic3dAspectLine3d::new(*color.rgb(), kind, width)
        .map_err(|cause| format!("line width {width}: {cause}"))?;
    aspect.set_interior_color_rgba(color);
    aspect.set_alpha_mode(Graphic3dAlphaMode::MaskBlend, 0.);
    Ok(aspect)
}

/// `[size, 1.0]` asks for a dark box behind the text.
fn add_label(
    group: &Handle<dyn Graphic3dGroup>,
    at: &ViewportCorner,
    label: &str,
    [size, boxed]: [f32; 2],
) -> Result<(), String> {
    group.set_group_primitives_aspect(&label_style(at.color, boxed > 0.)?.cast());
    let text = Handle::new(Graphic3dText::new(size));
    text.set_text_str(label);
    let [x, y, z] = at.at;
    text.set_position(&Point3::new(x, y, z));
    group.add_text(&text, true);
    Ok(())
}

fn label_style(color: [f32; 4], boxed: bool) -> Result<Handle<Graphic3dAspectText3d>, String> {
    let display = if boxed {
        AspectTypeOfDisplayText::Subtitle
    } else {
        AspectTypeOfDisplayText::Normal
    };
    let style = Handle::new(Graphic3dAspectText3d::new(
        *linear(color)?.rgb(),
        Some(LABEL_FONT),
        1.,
        0.,
        AspectTypeOfStyleText::Normal,
        display,
    ));
    style.set_edge_color(Color::named(NamedColor::GRAY10));
    Ok(style)
}
