// SPDX-License-Identifier: GPL-2.0-only
//! The faces and the edges of the solid scene in the look of the view (#4423).

use super::{RenderView, lighting::LightOverlay, sketch_structure::SketchStructure};
use crate::{
    ViewportBackground, ViewportEdges, ViewportFaces, ViewportLook, ViewportScene,
    ViewportTriangle,
    scene::{FacePaint, MeshDebug, SolidStyle, face_edges},
};
use martensite_tkernel::{
    quantity::{Color, ColorSpace},
    standard::Handle,
};
use martensite_tkservice::{
    aspect::{AspectPolygonOffsetMode, AspectTypeOfLine},
    graphic3d::*,
};
use martensite_tkv3d::v3d::V3dViewer;
use std::{cell::Cell, collections::BTreeMap, rc::Rc};

/// The color of a visible edge and of an edge behind a face, over a dark or a light picture.
const VISIBLE_ON_FACES: [f64; 3] = [0.02; 3];
const HIDDEN_ON_FACES: [f64; 3] = [0.25; 3];
const VISIBLE_ON_DARK: [f64; 3] = [0.8; 3];
const HIDDEN_ON_DARK: [f64; 3] = [0.3; 3];
/// A background with less light than this needs light lines.
const DARK: f64 = 0.2;
const VISIBLE_WIDTH: f64 = 1.5;
const HIDDEN_WIDTH: f64 = 1.;
/// An edge is on its faces, thus it must win at equal depth.
const DEPTH_STEPS: f32 = -1.;

type Line = [[f32; 3]; 2];

#[derive(Default)]
pub(super) struct SolidLook {
    pub(super) look: ViewportLook,
    pub(super) lights: LightOverlay,
    layers: SharedEdgeLayers,
    edges: Vec<SketchStructure>,
}

/// The edge layers of all views of one graphic driver. The driver keeps the layers of all views in
/// one list, but each viewer counts its layers from 1. Thus a second viewer cannot add its own
/// ones, and the first view with edges makes the layers for all (#4422).
pub(crate) type SharedEdgeLayers = Rc<Cell<Option<EdgeLayers>>>;

/// The dashed lines come over the faces without a depth test. The visible lines come after them,
/// and then the sketch grid and the images without a depth test. The sketch curves are in the topmost
/// layer.
#[derive(Clone, Copy)]
pub(crate) struct EdgeLayers {
    dashed: Graphic3dZLayerId,
    visible: Graphic3dZLayerId,
    grid: Graphic3dZLayerId,
    picture: Graphic3dZLayerId,
}

impl SolidLook {
    pub(super) fn with_layers(layers: SharedEdgeLayers) -> Self {
        Self {
            layers,
            ..Self::default()
        }
    }
}

impl RenderView {
    /// Show the scene in another look; false when the view has this look.
    pub(crate) fn set_look(
        &mut self,
        scene: Option<&ViewportScene>,
        look: &ViewportLook,
    ) -> Result<bool, String> {
        if self.solid.look == *look {
            return Ok(false);
        }
        self.solid.lights.replace(&self.viewer, &look.lights)?;
        self.view
            .change_rendering_params(&mut |params| params.nb_msaa_samples = look.samples);
        self.solid.look = look.clone();
        if let Some(scene) = scene {
            self.show_solid(scene)?;
        }
        Ok(true)
    }

    /// Build the faces and the edges again.
    pub(super) fn show_solid(&mut self, scene: &ViewportScene) -> Result<(), String> {
        let faces = self.solid_faces(scene)?;
        let edges = self.solid_edges(scene)?;
        self.replace_structures(faces);
        self.solid.edges = edges;
        for edge in &self.solid.edges {
            edge.0.display();
        }
        Ok(())
    }

    pub(super) fn clear_solid_edges(&mut self) {
        self.solid.edges.clear();
    }

    /// A diagnostic picture is about the faces, thus it always shows them.
    fn is_diagnostic(&self) -> bool {
        self.diagnosis.shader.is_some() || self.diagnosis.mesh != MeshDebug::default()
    }

    fn solid_faces(
        &self,
        scene: &ViewportScene,
    ) -> Result<Vec<Handle<Graphic3dStructure>>, String> {
        let paint = match self.solid.look.faces {
            _ if self.is_diagnostic() => FacePaint::Own,
            ViewportFaces::Lit => FacePaint::Own,
            ViewportFaces::Gray => FacePaint::Gray,
            ViewportFaces::Masked => FacePaint::Flat(self.background_color(scene)?),
            ViewportFaces::Hidden => return Ok(Vec::new()),
        };
        let style = SolidStyle {
            paint,
            debug: self.diagnosis.mesh,
            diagnostic: self.diagnosis.shader.as_ref(),
        };
        crate::scene::build_scene(&self.viewer, &scene.triangles, style, self.camera_state())
    }

    /// The linear color of the background; a gradient gives the color of its center.
    fn background_color(&self, scene: &ViewportScene) -> Result<[f32; 4], String> {
        let [r, g, b] = match self.background {
            None => scene.background,
            Some(ViewportBackground::Solid(rgb)) => linear(rgb.map(f64::from))?,
            Some(ViewportBackground::VerticalGradient { top, bottom }) => {
                let center = |axis: usize| f64::from(top[axis]).midpoint(f64::from(bottom[axis]));
                linear(std::array::from_fn(center))?
            }
        };
        Ok([r as f32, g as f32, b as f32, 1.])
    }

    fn solid_edges(&mut self, scene: &ViewportScene) -> Result<Vec<SketchStructure>, String> {
        let shown = self.solid.look.edges;
        if shown == ViewportEdges::Hidden || scene.triangles.is_empty() {
            return Ok(Vec::new());
        }
        let layers = self.edge_layers()?;
        let mut built = Vec::new();
        for group in edge_groups(scene, self.edge_colors(scene)?) {
            built.extend(self.build_edge_group(&group, layers, shown)?);
        }
        Ok(built)
    }

    fn build_edge_group(
        &self,
        group: &EdgeGroup,
        layers: EdgeLayers,
        shown: ViewportEdges,
    ) -> Result<Vec<SketchStructure>, String> {
        let mut built = Vec::new();
        if group.lines.is_empty() {
            return Ok(built);
        }
        if shown == ViewportEdges::VisibleAndDashed && !group.is_old {
            let style = EdgeLineStyle::dashed(group.colors[1]);
            built.push(lines(&self.viewer, &group.lines, layers.dashed, style)?);
        }
        let style = group.visible_style();
        built.push(lines(&self.viewer, &group.lines, layers.visible, style)?);
        Ok(built)
    }

    fn edge_colors(&self, scene: &ViewportScene) -> Result<[[f64; 3]; 2], String> {
        let faces = self.solid.look.faces;
        let on_background = matches!(faces, ViewportFaces::Masked | ViewportFaces::Hidden);
        let [r, g, b, _] = self.background_color(scene)?;
        if on_background && f64::from(r + g + b) < 3. * DARK {
            return Ok([VISIBLE_ON_DARK, HIDDEN_ON_DARK]);
        }
        Ok([VISIBLE_ON_FACES, HIDDEN_ON_FACES])
    }

    /// The layers without a depth test: for dashed lines below the edges, and for solid lines.
    pub(super) fn layers_over_faces(&self) -> Result<[Graphic3dZLayerId; 2], String> {
        self.edge_layers()
            .map(|layers| [layers.dashed, layers.grid])
    }

    pub(super) fn grid_layer(&self) -> Result<Graphic3dZLayerId, String> {
        self.edge_layers().map(|layers| layers.grid)
    }

    pub(super) fn picture_layer(&self) -> Result<Graphic3dZLayerId, String> {
        self.edge_layers().map(|layers| layers.picture)
    }

    fn edge_layers(&self) -> Result<EdgeLayers, String> {
        if let Some(layers) = self.solid.layers.get() {
            return Ok(layers);
        }
        let dashed = add_layer(&self.viewer, GRAPHIC3D_ZLAYER_ID_DEFAULT, false)?;
        let visible = add_layer(&self.viewer, dashed, true)?;
        let grid = add_layer(&self.viewer, visible, false)?;
        let picture = add_layer(&self.viewer, grid, false)?;
        let layers = EdgeLayers {
            dashed,
            visible,
            grid,
            picture,
        };
        self.solid.layers.set(Some(layers));
        Ok(layers)
    }
}

/// Edges that have one look.
struct EdgeGroup {
    lines: Vec<Line>,
    /// The color of a visible edge and of an edge behind a face.
    colors: [[f64; 3]; 2],
    /// The edges of a shape that stays from a feature that fails now.
    is_old: bool,
}

impl EdgeGroup {
    fn visible_style(&self) -> EdgeLineStyle {
        match self.is_old {
            true => EdgeLineStyle::dotted(self.colors[0]),
            false => EdgeLineStyle::visible(self.colors[0]),
        }
    }
}

/// The edges of the model in the colors of the look, then those with an own color, and then those
/// of the old shapes.
fn edge_groups(scene: &ViewportScene, colors: [[f64; 3]; 2]) -> Vec<EdgeGroup> {
    let group = |faces: &[ViewportTriangle], colors, is_old| EdgeGroup {
        lines: face_edges(faces),
        colors,
        is_old,
    };
    if scene.dotted_faces.is_empty() && scene.edge_colors.is_empty() {
        return vec![group(&scene.triangles, colors, false)];
    }
    let groups = faces_by_look(scene).into_iter();
    let groups = groups.map(|((is_old, own), faces)| {
        let own = own.map(|bits| [bits.map(|part| f64::from(f32::from_bits(part))); 2]);
        group(&faces, own.unwrap_or(colors), is_old)
    });
    groups.collect()
}

type EdgeLook = (bool, Option<[u32; 3]>);

fn faces_by_look(scene: &ViewportScene) -> BTreeMap<EdgeLook, Vec<ViewportTriangle>> {
    let mut looks: BTreeMap<EdgeLook, Vec<ViewportTriangle>> = BTreeMap::new();
    for triangle in &scene.triangles {
        let faces = looks.entry(edge_look(scene, triangle)).or_default();
        faces.push(*triangle);
    }
    looks
}

/// Whether the edges of the triangle are of an old shape, and the bits of their own color.
fn edge_look(scene: &ViewportScene, triangle: &ViewportTriangle) -> EdgeLook {
    let Some(face) = triangle.face_index else {
        return (false, None);
    };
    let own = scene.edge_colors.get(&face);
    let own = own.map(|color| color.map(f32::to_bits));
    (scene.dotted_faces.contains(&face), own)
}

fn add_layer(
    viewer: &V3dViewer,
    after: Graphic3dZLayerId,
    depth_test: bool,
) -> Result<Graphic3dZLayerId, String> {
    let mut settings = Graphic3dZLayerSettings::default();
    settings.set_clear_depth(false);
    settings.set_enable_depth_test(depth_test);
    settings.set_enable_depth_write(false);
    let added = viewer.insert_layer_after(&settings, after);
    added
        .map_err(|cause| cause.to_string())?
        .ok_or_else(|| format!("line layer after layer {after}: expected a free layer in the view"))
}

fn linear(srgb: [f64; 3]) -> Result<[f64; 3], String> {
    let [r, g, b] = srgb.map(|channel| channel / 255.);
    let color = Color::new(r, g, b, ColorSpace::Srgb).map_err(|cause| cause.to_string())?;
    Ok([color.red(), color.green(), color.blue()])
}

/// How the lines of one layer look.
struct EdgeLineStyle {
    /// The linear red, green, and blue parts.
    color: [f64; 3],
    kind: AspectTypeOfLine,
    width: f64,
}

impl EdgeLineStyle {
    fn visible(color: [f64; 3]) -> Self {
        Self {
            color,
            kind: AspectTypeOfLine::Solid,
            width: VISIBLE_WIDTH,
        }
    }
    fn dotted(color: [f64; 3]) -> Self {
        Self {
            kind: AspectTypeOfLine::Dot,
            ..Self::visible(color)
        }
    }
    fn dashed(color: [f64; 3]) -> Self {
        Self {
            color,
            kind: AspectTypeOfLine::Dash,
            width: HIDDEN_WIDTH,
        }
    }
}

fn lines(
    viewer: &V3dViewer,
    edges: &[Line],
    layer: Graphic3dZLayerId,
    look: EdgeLineStyle,
) -> Result<SketchStructure, String> {
    let raw = Graphic3dStructure::new(&viewer.structure_manager(), &Handle::default())
        .map_err(|cause| cause.to_string())?;
    let structure = SketchStructure(raw);
    structure.0.set_z_layer(layer);
    let group = structure.0.new_group().map_err(|cause| cause.to_string())?;
    let [r, g, b] = look.color;
    let color = Color::new(r, g, b, ColorSpace::Rgb).map_err(|cause| cause.to_string())?;
    let style =
        Graphic3dAspectLine3d::new(color, look.kind, look.width).map_err(|c| c.to_string())?;
    style.set_polygon_offsets(AspectPolygonOffsetMode::ALL.0, DEPTH_STEPS, DEPTH_STEPS);
    group.set_group_primitives_aspect(&Handle::new(style).cast());
    group.add_primitive_array(&segments(edges)?.cast(), true);
    Ok(structure)
}

fn segments(edges: &[Line]) -> Result<Handle<Graphic3dArrayOfPrimitives>, String> {
    let count = i32::try_from(edges.len() * 2)
        .map_err(|_| format!("{} edge lines: expected a 32-bit count", edges.len()))?;
    let kind = Graphic3dTypeOfPrimitiveArray::Segments;
    let array = Graphic3dArrayOfPrimitives::new(kind, count, 0, 0, 0);
    let array = array.map_err(|cause| cause.to_string())?;
    for &[x, y, z] in edges.as_flattened() {
        let added = array.add_vertex(x, y, z);
        added.map_err(|cause| cause.to_string())?;
    }
    Ok(Handle::new(array))
}
