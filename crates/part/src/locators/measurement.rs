// SPDX-License-Identifier: GPL-2.0-only
//! The measurement of each locator on the exact B-rep (#4405).

use super::{
    Locator,
    LocatorAnchor::{self, OnEdge},
    LocatorKind,
    continuity_verdict::ContinuityVerdict,
    deviation_samples::DeviationSample,
    paint::LocatorPaint,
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

type Vec3 = [f64; 3];

/// What the amount of a value is, and thus how its label shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ValueUnit {
    /// In centimeters.
    Length,
    /// In radians.
    Angle,
    /// A difference as a part of the larger value.
    Percent,
    /// In 1/cm.
    Curvature,
    /// In 1/cm².
    GaussianCurvature,
}

/// One value of a locator.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LocatorValue {
    /// The name of the value, which is also the key of the place of its label.
    pub(crate) name: &'static str,
    /// `None` for a radius without an end, such as the one of a straight line.
    pub(crate) amount: Option<f64>,
    pub(crate) unit: ValueUnit,
    /// Where the label is when the user did not move it.
    pub(crate) at: Vec3,
    /// A different place gives the same value.
    pub(crate) is_tie: bool,
}

/// A line of a comb with the size of its deviation in cm.
pub(crate) type SizedLine = (f64, Vec<Vec3>);

/// What a locator shows now.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct LocatorReading {
    pub(crate) values: Vec<LocatorValue>,
    /// The lines from place to place that the view draws.
    pub(crate) lines: Vec<Vec<Vec3>>,
    /// The places that the locator found or follows.
    pub(crate) marks: Vec<Vec3>,
    /// The place that the user can move along the measured curve.
    pub(crate) marker: Option<Vec3>,
    /// The two places of the smallest and of the largest value.
    pub(crate) spans: Vec<(&'static str, [Vec3; 2])>,
    /// The name and the place of each value that is at one place only.
    pub(crate) places: Vec<(&'static str, Vec3)>,
    /// The largest possible error in cm of the smallest and the largest value.
    pub(crate) tolerance: Option<f64>,
    /// The largest possible error of values that are not lengths.
    pub(crate) value_error: Option<(f64, ValueUnit)>,
    /// Other rows of the browser.
    pub(crate) notes: Vec<String>,
    /// The places of a check, each with the difference that is too large.
    pub(crate) stations: Vec<(Vec3, Option<String>)>,
    /// The results of the edges, each at its place, and whether the edge passes.
    pub(crate) edges: Vec<(Vec3, String, bool)>,
    /// The needles of a deviation, each with its size in cm.
    pub(crate) needles: Vec<SizedLine>,
    /// The lines of a comb, each with whether the check passes there.
    pub(crate) comb: Vec<(Vec<Vec3>, bool)>,
    /// The colors on the surfaces.
    pub(crate) paint: LocatorPaint,
    /// The measured places of a deviation or of a continuity, for the table.
    pub(crate) samples: Vec<DeviationSample>,
    /// The continuity of each edge or joint that the locator checks.
    pub(crate) verdicts: Vec<ContinuityVerdict>,
    /// The two ends and the amount of each needle on a curve.
    pub(crate) curve_needles: Vec<(Vec3, Vec3, f64)>,
}

/// The geometry of an anchor in the part as it is now.
pub(super) enum Resolved {
    Point(Vec3),
    /// A place and the unit normal.
    Plane([Vec3; 2]),
    Edge(Shape),
    Face(Shape),
    /// A full mesh.
    Body(Shape),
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
            (LocatorKind::Angle, sides) => self.sides_reading(sides, along),
            (LocatorKind::Radius, [OnEdge(key, part)]) => self.radius_reading(key, *part),
            (LocatorKind::Diameter, [OnEdge(key, part)]) => self.diameter_reading(key, *part),
            (LocatorKind::ClosestPoint | LocatorKind::Deviation, [from, to]) => {
                self.closest_reading(from, to, along)
            }
            (LocatorKind::Annotation, [at]) => {
                Ok(place_reading("Annotation", None, self.place_of(at)?))
            }
            _ => self.compared_reading(locator),
        }
    }

    /// The locators that compare two objects at many places.
    fn compared_reading(&self, locator: &Locator) -> Result<LocatorReading, String> {
        match locator.kind {
            LocatorKind::GapCheck => self.gap_reading(locator),
            LocatorKind::SurfaceContinuity => self.continuity_reading(locator),
            LocatorKind::CurveContinuity => self.curve_continuity_reading(locator),
            LocatorKind::CurveDeviation => self.curve_deviation_reading(locator),
            LocatorKind::CurveCurvature => self.curve_curvature_reading(locator),
            LocatorKind::AngularDeviation => self.angular_reading(locator),
            LocatorKind::ArcLength => self.arc_length_reading(locator),
            LocatorKind::MeshDeviation => self.mesh_deviation_reading(locator),
            LocatorKind::MinMaxCurvature => self.min_max_curvature_reading(locator),
            LocatorKind::DeviationMap => self.deviation_map_reading(locator),
            LocatorKind::ContactAnalysis => self.contact_reading(locator),
            LocatorKind::PatchPrecision => self.patch_precision_reading(locator),
            LocatorKind::CurvatureCurves => self.curvature_curves_reading(locator),
            LocatorKind::Horizon => self.horizon_reading(locator),
            kind if kind.has_range() => self.deviation_reading(locator),
            kind => Err(wrong_items(kind, &locator.anchors)),
        }
    }

    fn sides_reading(
        &self,
        sides: &[LocatorAnchor],
        along: Option<Vec3>,
    ) -> Result<LocatorReading, String> {
        let places = sides.iter().map(|anchor| self.place_of(anchor));
        angle_reading(&places.collect::<Result<Vec<_>, _>>()?, along)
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
            Resolved::Plane(_) | Resolved::Body(_) => {
                return Err(format!("{to}: expected a curve or a surface"));
            }
        };
        Ok(length_reading([source, foot], along, is_tie))
    }

    fn place_of(&self, anchor: &LocatorAnchor) -> Result<Vec3, String> {
        match self.resolve(anchor)? {
            Resolved::Point(at) => Ok(at),
            _ => Err(format!("{anchor}: expected a point or a place on geometry")),
        }
    }

    pub(super) fn resolve(&self, anchor: &LocatorAnchor) -> Result<Resolved, String> {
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
            LocatorAnchor::Body(key) => Resolved::Body(self.locator_body(key)?),
            LocatorAnchor::Work(item) => self.work_item(item)?,
        })
    }

    fn work_item(&self, item: &str) -> Result<Resolved, String> {
        if let Some(found) = origin_item(item) {
            return Ok(found);
        }
        match self.reference_shape(item) {
            Ok(ReferenceShape::Point { at }) => Ok(Resolved::Point(at)),
            Ok(ReferenceShape::Plane { at, normal, .. }) => Ok(Resolved::Plane([at, normal])),
            Ok(_) => Err(format!("{item}: expected a point or a plane")),
            Err(cause) => Err(format!("{item} is not in the model now: {cause}")),
        }
    }

    pub(crate) fn locator_edge(&self, key: &str) -> Result<Shape, String> {
        let key = decode_hex_key(key)?;
        let edge = self.edge_of(&key);
        edge.map_err(|_| "the curve is not in the model now".into())
    }

    pub(crate) fn locator_face(&self, key: &str) -> Result<Shape, String> {
        let key = decode_hex_key(&self.current_face_key(key))?;
        let face = self.face_of(&key);
        face.map_err(|_| "the surface is not in the model now".into())
    }
}

pub(super) fn wrong_items(kind: LocatorKind, anchors: &[LocatorAnchor]) -> String {
    let wanted: Vec<_> = kind.tool().slots.iter().map(|(slot, _)| slot).collect();
    format!("{kind:?} on {anchors:?}: expected {wanted:?}")
}

/// The items of the origin are not features, thus the part does not resolve them.
fn origin_item(item: &str) -> Option<Resolved> {
    let normal = match item {
        "origin/point/center" => return Some(Resolved::Point([0.0; 3])),
        "origin/plane/xy" => [0.0, 0.0, 1.0],
        "origin/plane/xz" => [0.0, 1.0, 0.0],
        "origin/plane/yz" => [1.0, 0.0, 0.0],
        _ => return None,
    };
    Some(Resolved::Plane([[0.0; 3], normal]))
}

fn place_reading(name: &'static str, amount: Option<f64>, at: Vec3) -> LocatorReading {
    let value = LocatorValue {
        name,
        amount,
        unit: ValueUnit::Length,
        at,
        is_tie: false,
    };
    LocatorReading {
        values: vec![value],
        marks: vec![at],
        ..LocatorReading::default()
    }
}

fn length_reading(ends: [Vec3; 2], along: Option<Vec3>, is_tie: bool) -> LocatorReading {
    let [from, to] = ends;
    let length = norm(projected(sub(to, from), along));
    let value = LocatorValue {
        name: "Distance",
        amount: Some(length),
        unit: ValueUnit::Length,
        at: scale(add(from, to), 0.5),
        is_tie,
    };
    LocatorReading {
        values: vec![value],
        lines: vec![ends.to_vec()],
        marks: ends.to_vec(),
        ..LocatorReading::default()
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
    reading.values[0].unit = ValueUnit::Angle;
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
