// SPDX-License-Identifier: GPL-2.0-only
//! The measurement of each locator on the exact B-rep (#4405).

use super::{
    Locator,
    LocatorAnchor::{self, OnEdge},
    LocatorKind,
};
use crate::{
    eval::EvaluatedPart,
    kernel::{
        ReferenceShape,
        body_queries::{
            decode_hex_key,
            locator_geometry::{edge_circle, edge_curvature, edge_place, face_place, nearest_on},
        },
    },
    tolerances::{CONFUSION_TOL, SINGULARITY_TOL},
    vec3::{add, cross, dot, norm, normalize, scale, sub},
};
use martensite_tkbrep::topods::Shape;
use oblikovati_foundation::Dimension;

type Vec3 = [f64; 3];

/// One value of a locator, in centimeters or in radians.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LocatorValue {
    /// The name of the value, which is also the key of the place of its label.
    pub(crate) name: &'static str,
    /// `None` for a radius without an end, such as the one of a straight line.
    pub(crate) amount: Option<f64>,
    pub(crate) dimension: Dimension,
    /// Where the label is when the user did not move it.
    pub(crate) at: Vec3,
    /// A different place gives the same value.
    pub(crate) is_tie: bool,
}

/// What a locator shows now.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LocatorReading {
    pub(crate) values: Vec<LocatorValue>,
    /// The lines from place to place that the view draws.
    pub(crate) lines: Vec<Vec<Vec3>>,
    /// The places that the locator found or follows.
    pub(crate) marks: Vec<Vec3>,
}

/// The geometry of an anchor in the part as it is now.
enum Resolved {
    Point(Vec3),
    Edge(Shape),
    Face(Shape),
}

impl EvaluatedPart {
    /// Measure again. The error tells why the locator has no value now.
    pub(crate) fn read_locator(&self, locator: &Locator) -> Result<LocatorReading, String> {
        let along = locator.options.projected_along;
        match (locator.kind, locator.anchors.as_slice()) {
            (LocatorKind::Distance, [from, to]) => {
                let ends = [self.place_of(from)?, self.place_of(to)?];
                Ok(length_reading(ends, along, false))
            }
            (LocatorKind::Angle, places) => {
                let places = places.iter().map(|anchor| self.place_of(anchor));
                angle_reading(&places.collect::<Result<Vec<_>, _>>()?, along)
            }
            (LocatorKind::Radius, [OnEdge(key, part)]) => self.radius_reading(key, *part),
            (LocatorKind::Diameter, [OnEdge(key, part)]) => self.diameter_reading(key, *part),
            (LocatorKind::ClosestPoint, [from, to]) => self.closest_reading(from, to, along),
            (LocatorKind::Annotation, [at]) => {
                Ok(place_reading("Annotation", None, self.place_of(at)?))
            }
            (kind, anchors) => Err(wrong_items(kind, anchors)),
        }
    }

    fn radius_reading(&self, key: &str, part: f64) -> Result<LocatorReading, String> {
        let edge = self.locator_edge(key)?;
        let at = edge_place(&edge, part)?;
        let curvature = edge_curvature(&edge, part)?;
        let radius = (curvature > 0.0).then(|| curvature.recip());
        Ok(place_reading("Radius", radius, at))
    }

    fn diameter_reading(&self, key: &str, part: f64) -> Result<LocatorReading, String> {
        let edge = self.locator_edge(key)?;
        let (center, _, radius) = edge_circle(&edge)?.ok_or("the curve is not a circle")?;
        let at = edge_place(&edge, part)?;
        let mut reading = place_reading("Diameter", Some(2.0 * radius), at);
        reading.lines.push(vec![at, sub(scale(center, 2.0), at)]);
        Ok(reading)
    }

    fn closest_reading(
        &self,
        from: &LocatorAnchor,
        to: &LocatorAnchor,
        along: Option<Vec3>,
    ) -> Result<LocatorReading, String> {
        let source = self.place_of(from)?;
        let (foot, is_tie) = match self.resolve(to)? {
            Resolved::Point(at) => (at, false),
            Resolved::Edge(shape) | Resolved::Face(shape) => nearest_on(&shape, source)?,
        };
        Ok(length_reading([source, foot], along, is_tie))
    }

    fn place_of(&self, anchor: &LocatorAnchor) -> Result<Vec3, String> {
        match self.resolve(anchor)? {
            Resolved::Point(at) => Ok(at),
            Resolved::Edge(_) | Resolved::Face(_) => {
                Err(format!("{anchor}: expected a point or a place on geometry"))
            }
        }
    }

    fn resolve(&self, anchor: &LocatorAnchor) -> Result<Resolved, String> {
        Ok(match anchor {
            LocatorAnchor::Vertex(key) => {
                let found = self.vertex_point(key);
                Resolved::Point(found.ok_or("the point is not in the model now")?)
            }
            OnEdge(key, part) => Resolved::Point(edge_place(&self.locator_edge(key)?, *part)?),
            LocatorAnchor::OnFace(key, uv) => {
                Resolved::Point(face_place(&self.locator_face(key)?, *uv)?)
            }
            LocatorAnchor::Edge(key) => Resolved::Edge(self.locator_edge(key)?),
            LocatorAnchor::Face(key) => Resolved::Face(self.locator_face(key)?),
            LocatorAnchor::Work(item) => Resolved::Point(self.work_place(item)?),
        })
    }

    fn work_place(&self, item: &str) -> Result<Vec3, String> {
        if item == ORIGIN_CENTER {
            return Ok([0.0; 3]);
        }
        match self.reference_shape(item) {
            Ok(ReferenceShape::Point { at }) => Ok(at),
            Ok(_) => Err(format!("{item}: expected a point")),
            Err(cause) => Err(format!("the work point is not in the model now: {cause}")),
        }
    }

    pub(super) fn locator_edge(&self, key: &str) -> Result<Shape, String> {
        let key = decode_hex_key(key)?;
        let edge = self.edge_of(&key);
        edge.map_err(|_| "the curve is not in the model now".into())
    }

    pub(super) fn locator_face(&self, key: &str) -> Result<Shape, String> {
        let key = decode_hex_key(key)?;
        let face = self.face_of(&key);
        face.map_err(|_| "the surface is not in the model now".into())
    }
}

fn wrong_items(kind: LocatorKind, anchors: &[LocatorAnchor]) -> String {
    let wanted = kind.tool().slots.len();
    format!("{kind:?} on {anchors:?}: expected {wanted} items of the correct kind")
}

/// The reference of the center of the origin.
const ORIGIN_CENTER: &str = "origin/point/center";

fn place_reading(name: &'static str, amount: Option<f64>, at: Vec3) -> LocatorReading {
    let value = LocatorValue {
        name,
        amount,
        dimension: Dimension::Length,
        at,
        is_tie: false,
    };
    LocatorReading {
        values: vec![value],
        lines: Vec::new(),
        marks: vec![at],
    }
}

fn length_reading(ends: [Vec3; 2], along: Option<Vec3>, is_tie: bool) -> LocatorReading {
    let [from, to] = ends;
    let length = norm(projected(sub(to, from), along));
    let value = LocatorValue {
        name: "Distance",
        amount: Some(length),
        dimension: Dimension::Length,
        at: scale(add(from, to), 0.5),
        is_tie,
    };
    LocatorReading {
        values: vec![value],
        lines: vec![ends.to_vec()],
        marks: ends.to_vec(),
    }
}

fn angle_reading(places: &[Vec3], along: Option<Vec3>) -> Result<LocatorReading, String> {
    let &[first, vertex, second] = places else {
        return Err(format!("an angle on {places:?}: expected 3 places"));
    };
    let sides = [first, second].map(|end| projected(sub(end, vertex), along));
    if sides.iter().any(|side| norm(*side) <= CONFUSION_TOL) {
        return Err("a side of the angle has no length".into());
    }
    let angle = angle_between(sides);
    let mut reading = place_reading("Angle", Some(angle), vertex);
    reading.values[0].dimension = Dimension::Angle;
    (reading.lines, reading.marks) = (vec![places.to_vec()], places.to_vec());
    Ok(reading)
}

/// The angle in radians between two directions. The arc tangent is exact also near 0 and 180
/// degrees, where the arc cosine is not.
pub(crate) fn angle_between([a, b]: [Vec3; 2]) -> f64 {
    norm(cross(a, b)).atan2(dot(a, b))
}

/// `vector` without its part along the view direction.
fn projected(vector: Vec3, along: Option<Vec3>) -> Vec3 {
    let Some(along) = along.and_then(|along| normalize(along, SINGULARITY_TOL)) else {
        return vector;
    };
    sub(vector, scale(along, dot(vector, along)))
}
