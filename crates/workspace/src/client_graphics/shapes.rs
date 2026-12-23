// SPDX-License-Identifier: GPL-2.0-only
//! Change the stored nodes into the triangles, lines, points, and labels that a view draws.

mod host;
mod matrix;
mod topology;

use super::colors::{ColorSource, PrimitiveColors};
use matrix::NodeMatrix;
use oblikovati_api::wire::{GraphicsNode, GraphicsPrimitive};

pub(super) use host::{HostShape, HostShapeKey, HostShapes, host_shape_keys};
pub(super) use topology::item_count;

const DEFAULT_LINE_WIDTH: f64 = 1.5;
const DEFAULT_POINT_SIZE: f64 = 6.0;
const DEFAULT_FONT_SIZE: f64 = 14.0;

/// One corner of a graphic in model coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GraphicsCorner {
    pub at: [f64; 3],
    /// Not always of unit length; `None` asks the view for the normal of the triangle.
    pub normal: Option<[f64; 3]>,
    pub color: [f32; 4],
}

/// The geometry of one graphic. Sizes are in pixels.
#[derive(Clone, Debug, PartialEq)]
pub enum DrawnShape {
    Triangles(Vec<[GraphicsCorner; 3]>),
    Lines {
        segments: Vec<[GraphicsCorner; 2]>,
        /// "continuous", "dashed", or "dotted"
        line_type: String,
        width: f64,
    },
    Points {
        points: Vec<GraphicsCorner>,
        /// "circle", "cross", "dot", "plus", or "square"
        style: String,
        size: f64,
    },
    Label {
        at: GraphicsCorner,
        text: String,
        size: f64,
        capsule: bool,
    },
}

/// One primitive of a client, ready for a view and for a pick.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawnGraphic {
    /// Empty for interaction graphics.
    pub client: String,
    pub node: String,
    pub selectable: bool,
    /// The model does not cover this graphic.
    pub on_top: bool,
    pub priority: i64,
    pub shape: DrawnShape,
}

/// The graphics of a document, in the order in which a view draws them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrawnGraphics {
    pub graphics: Vec<DrawnGraphic>,
    /// The keys of model parts that are not in the model now. Their graphics are not drawn.
    pub missing: Vec<String>,
}

/// Where the graphics of a group go.
pub(super) struct Placement<'a> {
    pub(super) client: &'a str,
    pub(super) on_top: bool,
    pub(super) host: &'a HostShapes,
}

impl Placement<'_> {
    pub(super) fn node(&self, node: &GraphicsNode, colors: &ColorSource<'_>) -> Vec<DrawnGraphic> {
        if node.visible.as_deref() == Some(&false) {
            return Vec::new();
        }
        let matrix = NodeMatrix::new(node.transform.as_deref().unwrap_or_default());
        let primitives = node.primitives.iter().flatten();
        let drawn = primitives.filter_map(|primitive| {
            let vertices = Vertices {
                primitive,
                matrix: &matrix,
                colors: colors.of(node, primitive),
            };
            let shape = self.shape(&vertices)?;
            Some(self.graphic(node, primitive, shape))
        });
        drawn.collect()
    }

    fn graphic(
        &self,
        node: &GraphicsNode,
        primitive: &GraphicsPrimitive,
        shape: DrawnShape,
    ) -> DrawnGraphic {
        let own = primitive.selectable.as_deref().copied();
        DrawnGraphic {
            client: self.client.to_owned(),
            node: node.id.clone(),
            selectable: own.unwrap_or(node.selectable),
            on_top: self.on_top || primitive.on_top,
            priority: primitive.depth_priority,
            shape,
        }
    }

    /// `None` when the primitive has nothing to draw.
    fn shape(&self, vertices: &Vertices<'_>) -> Option<DrawnShape> {
        let primitive = vertices.primitive;
        let shape = match primitive.kind.as_str() {
            "text" => return vertices.label(),
            "surface" | "curve" => vertices.host_shape(self.host)?,
            "points" => vertices.points(),
            "lines" | "lineStrip" => vertices.lines(vertices.segments()),
            _ => DrawnShape::Triangles(vertices.triangles()),
        };
        (!shape.is_empty()).then_some(shape)
    }
}

impl DrawnShape {
    fn is_empty(&self) -> bool {
        match self {
            Self::Triangles(all) => all.is_empty(),
            Self::Lines { segments, .. } => segments.is_empty(),
            Self::Points { points, .. } => points.is_empty(),
            Self::Label { text, .. } => text.is_empty(),
        }
    }
}

struct Vertices<'a> {
    primitive: &'a GraphicsPrimitive,
    matrix: &'a NodeMatrix,
    colors: PrimitiveColors,
}

impl Vertices<'_> {
    fn corner(&self, item: usize, vertex: usize) -> GraphicsCorner {
        let coordinates = self.primitive.coordinates.as_deref().unwrap_or_default();
        GraphicsCorner {
            at: self.matrix.point(triple(coordinates, vertex)),
            normal: self.normal(vertex),
            color: self.colors.at(item, vertex),
        }
    }

    fn normal(&self, vertex: usize) -> Option<[f64; 3]> {
        let normals = self.primitive.normals.as_deref()?;
        let vertex = if normals.len() == 3 { 0 } else { vertex };
        (!normals.is_empty()).then(|| self.matrix.normal(triple(normals, vertex)))
    }

    fn corners<const N: usize>(&self, items: Vec<[usize; N]>) -> Vec<[GraphicsCorner; N]> {
        let items = items.into_iter().enumerate();
        items
            .map(|(item, corners)| corners.map(|vertex| self.corner(item, vertex)))
            .collect()
    }

    fn triangles(&self) -> Vec<[GraphicsCorner; 3]> {
        self.corners(topology::triangles(self.primitive))
    }

    fn segments(&self) -> Vec<[GraphicsCorner; 2]> {
        self.corners(topology::segments(self.primitive))
    }

    fn lines(&self, segments: Vec<[GraphicsCorner; 2]>) -> DrawnShape {
        DrawnShape::Lines {
            segments,
            line_type: named(&self.primitive.line_type, "continuous"),
            width: sized(self.primitive.line_weight, DEFAULT_LINE_WIDTH),
        }
    }

    fn points(&self) -> DrawnShape {
        let points = topology::corner_order(self.primitive)
            .into_iter()
            .enumerate();
        DrawnShape::Points {
            points: points
                .map(|(item, vertex)| self.corner(item, vertex))
                .collect(),
            style: named(&self.primitive.point_style, "plus"),
            size: sized(self.primitive.point_size, DEFAULT_POINT_SIZE),
        }
    }

    fn label(&self) -> Option<DrawnShape> {
        let anchor = self.primitive.anchor.as_deref()?;
        let shape = DrawnShape::Label {
            at: self.placed(triple(anchor, 0), None),
            text: self.primitive.text.clone(),
            size: sized(self.primitive.font_size, DEFAULT_FONT_SIZE),
            capsule: self.primitive.label_capsule,
        };
        (!shape.is_empty()).then_some(shape)
    }

    fn placed(&self, at: [f64; 3], normal: Option<[f64; 3]>) -> GraphicsCorner {
        GraphicsCorner {
            at: self.matrix.point(at),
            normal: normal.map(|normal| self.matrix.normal(normal)),
            color: self.colors.at(0, 0),
        }
    }

    /// A part of the model has no vertices of the client, thus it has one color.
    fn host_shape(&self, host: &HostShapes) -> Option<DrawnShape> {
        Some(match host.get(&HostShapeKey::of(self.primitive)?)? {
            HostShape::Surface(triangles) => {
                let placed =
                    |corner: &([f64; 3], Option<[f64; 3]>)| self.placed(corner.0, corner.1);
                let triangles = triangles.iter();
                DrawnShape::Triangles(triangles.map(|all| all.each_ref().map(placed)).collect())
            }
            HostShape::Curve(segments) => {
                let segments = segments.iter();
                self.lines(
                    segments
                        .map(|ends| ends.map(|at| self.placed(at, None)))
                        .collect(),
                )
            }
        })
    }
}

fn triple(cells: &[f64], index: usize) -> [f64; 3] {
    std::array::from_fn(|axis| cells[index * 3 + axis])
}

fn named(value: &str, default: &str) -> String {
    if value.is_empty() { default } else { value }.to_owned()
}

fn sized(value: f64, default: f64) -> f64 {
    if value > 0.0 { value } else { default }
}
