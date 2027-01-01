// SPDX-License-Identifier: GPL-2.0-only
//! The exact point, line, or surface behind a named face, edge, or vertex, for assembly
//! relationships that hold on real geometry (#4380).

use super::surface_pick::outward_sign;
use super::*;
use crate::{
    identity::ReferenceEnvelope, kernel::body_queries::nurbs_extract::face_to_bspline_model,
    surfacing::primary_surfaces::NurbsSurfacePatch,
};
use martensite_tkbrep::{
    brep_adaptor::{BRepAdaptorCurve, BRepAdaptorSurface},
    topexp::Explorer,
    topods,
};
use martensite_tkg3d::{
    adaptor3d::{Adaptor3dCurve, Adaptor3dSurface},
    top_abs::ShapeEnum,
};
use martensite_tkgeombase::gprop::GProps;
use martensite_tkmath::{
    geom_abs::{CurveType, SurfaceType},
    gp::Cylinder3,
};
use martensite_tktopalgo::brep_gprop::BRepGProp;

const FACE_KEY: u32 = 1;
const EDGE_KEY: u32 = 2;
const VERTEX_KEY: u32 = 3;

/// The analytic geometry of one named entity, in the frame of the part and in cm. Directions are
/// unit vectors. A plane and a circle have the outward normal of the solid; an axis has no sense.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ReferenceShape {
    Point {
        at: [f64; 3],
    },
    Line {
        at: [f64; 3],
        along: [f64; 3],
    },
    Circle {
        center: [f64; 3],
        normal: [f64; 3],
        radius: f64,
    },
    /// `across` is a direction in the plane that stays with the face.
    Plane {
        at: [f64; 3],
        normal: [f64; 3],
        across: [f64; 3],
    },
    Cylinder {
        at: [f64; 3],
        axis: [f64; 3],
        radius: f64,
    },
    Sphere {
        center: [f64; 3],
        radius: f64,
    },
}

impl NamedSolid {
    /// Read the exact geometry of a face, an edge, or a vertex. A cone, a torus, and a free-form
    /// entity are refused, because no assembly relationship holds on them.
    /// Example: `body.reference_shape(&history, document, &key)?`.
    pub fn reference_shape(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
    ) -> Result<ReferenceShape, String> {
        let kind = ReferenceEnvelope::decode(key)
            .map_err(|c| c.to_string())?
            .kind;
        match kind {
            FACE_KEY => self.face_reference_shape(history, document, key),
            EDGE_KEY => self.edge_shape(history, document, key),
            VERTEX_KEY => self
                .subentity_point(history, document, key)
                .map(|at| ReferenceShape::Point { at }),
            other => Err(format!(
                "reference kind {other}: expected a face, an edge, or a vertex"
            )),
        }
    }

    fn face_reference_shape(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
    ) -> Result<ReferenceShape, String> {
        let face = self.native_face(history, document, key)?;
        face_shape(face, self.planar_face_frame(history, document, key)?)
    }

    fn edge_shape(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
    ) -> Result<ReferenceShape, String> {
        let native = self.native_edge(history, document, key)?;
        let curve =
            BRepAdaptorCurve::with_edge(&topods::edge(native).map_err(text)?).map_err(text)?;
        match curve.get_type().map_err(text)? {
            CurveType::Line => line_shape(&curve),
            CurveType::Circle => self.circle_edge_shape(history, document, native, &curve),
            other => Err(format!(
                "edge curve {other:?}: expected a straight or a circular edge"
            )),
        }
    }

    fn circle_edge_shape(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        native: &Shape,
        curve: &BRepAdaptorCurve,
    ) -> Result<ReferenceShape, String> {
        let circle = curve.circle().map_err(text)?;
        let axis = *circle.axis().direction().coordinates();
        let normal = self.normal_beside(history, document, native, axis)?;
        Ok(ReferenceShape::Circle {
            center: *circle.location().coordinates(),
            normal: normal.unwrap_or(axis),
            radius: circle.radius(),
        })
    }

    /// The outward normal of the flat face that the circular edge bounds. The sense of the circle
    /// itself is an accident of the construction, thus an insert must not read it.
    fn normal_beside(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        edge: &Shape,
        axis: [f64; 3],
    ) -> Result<Option<[f64; 3]>, String> {
        for key in self.face_reference_keys(history, document)? {
            let Some([_, _, _, normal]) = self.planar_face_frame(history, document, &key)? else {
                continue;
            };
            let along: f64 = normal.iter().zip(axis).map(|(a, b)| a * b).sum();
            let is_square = 1.0 - along.abs() <= crate::tolerances::PART_POLICY_ANGULAR_TOL;
            if is_square && has_edge(self.native_face(history, document, &key)?, edge)? {
                return Ok(Some(normal));
            }
        }
        Ok(None)
    }
}

fn text(cause: martensite_tkernel::standard::Failure) -> String {
    cause.to_string()
}

fn has_edge(face: &Shape, edge: &Shape) -> Result<bool, String> {
    let mut edges = Explorer::new(face, ShapeEnum::Edge, ShapeEnum::Shape).map_err(text)?;
    Ok(edges.any(|candidate| candidate.is_same(edge)))
}

/// The point is the middle of the edge, thus a joint on the edge has a natural origin.
fn line_shape(curve: &BRepAdaptorCurve) -> Result<ReferenceShape, String> {
    let first = curve.first_parameter().map_err(text)?;
    let last = curve.last_parameter().map_err(text)?;
    let ends = [first, last].map(|parameter| curve.value(parameter).map_err(text));
    let [start, end] = ends;
    let [start, end] = [*start?.coordinates(), *end?.coordinates()];
    let line = crate::feature::work_axis::WorkAxisLine::through_points(start, end)
        .map_err(|cause| cause.to_string())?;
    Ok(ReferenceShape::Line {
        at: std::array::from_fn(|i| 0.5 * (start[i] + end[i])),
        along: line.direction(),
    })
}

fn face_shape(native: &Shape, plane: Option<[[f64; 3]; 4]>) -> Result<ReferenceShape, String> {
    if let Some([_, across, _, normal]) = plane {
        let at = face_centroid(native)?;
        return Ok(ReferenceShape::Plane { at, normal, across });
    }
    let face = topods::face(native).map_err(text)?;
    let surface = BRepAdaptorSurface::with_face(&face, false).map_err(text)?;
    curved_face_shape(native, &surface)
}

fn curved_face_shape(
    native: &Shape,
    surface: &BRepAdaptorSurface,
) -> Result<ReferenceShape, String> {
    match surface.get_type().map_err(text)? {
        SurfaceType::Cylinder => {
            cylinder_shape(&surface.cylinder().map_err(text)?, face_centroid(native)?)
        }
        SurfaceType::Sphere => {
            let sphere = surface.sphere().map_err(text)?;
            Ok(ReferenceShape::Sphere {
                center: *sphere.location().coordinates(),
                radius: sphere.radius(),
            })
        }
        other => flat_face_shape(native)?.ok_or_else(|| {
            format!("face surface {other:?}: expected a plane, a cylinder, or a sphere")
        }),
    }
}

/// The surface tools make flat faces that are splines or offsets, and a solid keeps them (#4405).
fn flat_face_shape(native: &Shape) -> Result<Option<ReferenceShape>, String> {
    let face = topods::face(native).map_err(text)?;
    let surface = BRepAdaptorSurface::with_face(&face, true).map_err(text)?;
    let model = face_to_bspline_model(&face, &surface)?;
    let patch = NurbsSurfacePatch::from_bspline_surface_model(&model).map_err(|c| c.to_string())?;
    let Some(frame) = patch.flat_frame() else {
        return Ok(None);
    };
    let sign = outward_sign(native);
    Ok(Some(ReferenceShape::Plane {
        at: face_centroid(native)?,
        normal: frame.normal.map(|part| sign * part),
        across: frame.along,
    }))
}

/// The axis of the cylinder starts beside the middle of the face.
fn cylinder_shape(cylinder: &Cylinder3, middle: [f64; 3]) -> Result<ReferenceShape, String> {
    let axis = *cylinder.axis().direction().coordinates();
    let origin = *cylinder.location().coordinates();
    Ok(ReferenceShape::Cylinder {
        at: beside_axis(origin, axis, middle),
        axis,
        radius: cylinder.radius(),
    })
}

/// The point of the axis at the height of `point`: the middle of a cylindrical face.
fn beside_axis(origin: [f64; 3], axis: [f64; 3], point: [f64; 3]) -> [f64; 3] {
    let height: f64 = (0..3).map(|i| (point[i] - origin[i]) * axis[i]).sum();
    std::array::from_fn(|i| origin[i] + height * axis[i])
}

fn face_centroid(face: &Shape) -> Result<[f64; 3], String> {
    let mut area = GProps::new();
    BRepGProp::surface_properties(face, &mut area, false, false)
        .map_err(|cause| format!("face centroid: {cause}"))?;
    Ok(*area.centre_of_mass().coordinates())
}
