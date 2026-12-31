// SPDX-License-Identifier: GPL-2.0-only
//! Evaluated host body/plane context and plane-frame resolution for `sketch3d.*` wire commands.

use super::*;
use crate::spatial_sketch::SpatialProjectFacePlane;
use std::rc::Rc;

/// Evaluated body from the workspace host: the keys of its faces, and its exact outline.
#[derive(Clone)]
pub(super) struct SpatialBodyInput {
    pub name: String,
    pub faces: Vec<Vec<u8>>,
    pub(super) outline: BodyOutline,
}

/// A part of an outline: the center and the normal of a round curve, and the path. A straight
/// part has two points.
pub(super) type OutlinePart = (Option<[[f64; 3]; 2]>, Vec<[f64; 3]>);

/// The outline of a body along a direction. Only the command knows the direction, and only the
/// host has the B-rep (#4397).
type BodyOutline = Rc<dyn Fn([f64; 3]) -> Result<Vec<OutlinePart>, String>>;

/// Evaluated work plane or planar face frame passed from the workspace host.
#[derive(Clone, Debug, Default)]
pub(super) struct SpatialPlaneInput {
    pub aliases: Vec<String>,
    pub face_index: usize,
    pub origin: [f64; 3],
    pub u_axis: [f64; 3],
    pub v_axis: [f64; 3],
    pub normal: [f64; 3],
}

/// Evaluated 3D point or segment reference (work point/axis or B-rep vertex/edge) for `sketch3d.include`.
#[derive(Clone, Debug)]
pub(super) enum SpatialIncludeKind {
    Point([f64; 3]),
    Segment([f64; 3], [f64; 3]),
    Curve(SpatialEdgeCurve),
}

/// A curved edge: its path, and the center and the normal of a round edge. The path of a round
/// edge goes counterclockwise about the normal.
#[derive(Clone, Debug)]
pub(super) struct SpatialEdgeCurve {
    pub round: Option<[[f64; 3]; 2]>,
    pub path: Vec<[f64; 3]>,
}

/// The evaluated geometry of the host that a `sketch3d.*` command can name: bodies, planes, points,
/// lines, and curved edges. A request can use each alias of an item.
///
/// ```
/// use oblikovati_sketch::SpatialHostGeometry;
/// let frame = [[0.0, 0.0, 2.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
/// let mut geometry = SpatialHostGeometry::default();
/// geometry.add_plane(vec!["Lid".into()], 0, frame);
/// assert_eq!(geometry.plane_frame("lid"), Some(frame));
/// ```
#[derive(Clone, Default)]
pub struct SpatialHostGeometry {
    pub(super) bodies: Vec<SpatialBodyInput>,
    pub(super) planes: Vec<SpatialPlaneInput>,
    pub(super) includes: Vec<(Vec<String>, SpatialIncludeKind)>,
}

impl SpatialHostGeometry {
    /// Add a body with the keys of its faces. `outline` gives the exact outline along a direction.
    /// Example: `geometry.add_body("Solid1".into(), keys, |along| part.outline(along))`.
    pub fn add_body(
        &mut self,
        name: String,
        faces: Vec<Vec<u8>>,
        outline: impl Fn([f64; 3]) -> Result<Vec<OutlinePart>, String> + 'static,
    ) {
        self.bodies.push(SpatialBodyInput {
            name,
            faces,
            outline: Rc::new(outline),
        });
    }

    /// Add a work plane or a flat face: its origin, its two axes, and its normal.
    /// Example: `geometry.add_plane(vec!["plane/3".into()], 0, frame)`.
    pub fn add_plane(&mut self, aliases: Vec<String>, face_index: usize, frame: [[f64; 3]; 4]) {
        let [origin, u_axis, v_axis, normal] = frame;
        self.planes.push(SpatialPlaneInput {
            aliases,
            face_index,
            origin,
            u_axis,
            v_axis,
            normal,
        });
    }

    /// Add a work point or a vertex.
    /// Example: `geometry.add_point(vec!["vertex:0".into()], [1.0, 0.0, 0.0])`.
    pub fn add_point(&mut self, aliases: Vec<String>, at: [f64; 3]) {
        self.includes.push((aliases, SpatialIncludeKind::Point(at)));
    }

    /// Add a work axis or a straight edge with its two ends.
    /// Example: `geometry.add_segment(vec!["edge:0".into()], [[0.0; 3], [1.0, 0.0, 0.0]])`.
    pub fn add_segment(&mut self, aliases: Vec<String>, [start, end]: [[f64; 3]; 2]) {
        self.includes
            .push((aliases, SpatialIncludeKind::Segment(start, end)));
    }

    /// Add a curved edge. `round` is the center and the normal of a circle or an arc.
    /// Example: `geometry.add_curve(vec!["edge:1".into()], None, path)`.
    pub fn add_curve(
        &mut self,
        aliases: Vec<String>,
        round: Option<[[f64; 3]; 2]>,
        path: Vec<[f64; 3]>,
    ) {
        let curve = SpatialEdgeCurve { round, path };
        self.includes
            .push((aliases, SpatialIncludeKind::Curve(curve)));
    }

    /// The origin, the axes, and the normal of a plane that the host added.
    /// Example: `geometry.plane_frame("plane/3")`.
    pub fn plane_frame(&self, alias: &str) -> Option<[[f64; 3]; 4]> {
        let plane = self.plane(alias)?;
        Some([plane.origin, plane.u_axis, plane.v_axis, plane.normal])
    }

    /// The plane of a face, a work plane, or an origin plane as the target of a projection.
    /// Example: `geometry.projection_target("origin/plane/xy")?`.
    pub(crate) fn projection_target(
        &self,
        reference: &str,
    ) -> Result<SpatialProjectFacePlane, String> {
        let frame = resolve_plane_frame(reference, self);
        frame
            .map(super::model_curves::project_face_plane)
            .map_err(|cause| cause.0)
    }

    fn plane(&self, alias: &str) -> Option<&SpatialPlaneInput> {
        let is_named = |it: &String| it.eq_ignore_ascii_case(alias.trim());
        let mut planes = self.planes.iter();
        planes.find(|plane| plane.aliases.iter().any(is_named))
    }
}

/// Resolved 3D plane frame for surface-curve and on-face constraint placement.
#[derive(Clone, Copy)]
pub(super) struct ResolvedPlane {
    pub face_index: usize,
    pub origin: [f64; 3],
    pub u_axis: [f64; 3],
    pub v_axis: [f64; 3],
    pub normal: [f64; 3],
}

pub(super) fn resolve_plane_frame(
    reference: &str,
    host: &SpatialHostGeometry,
) -> Result<ResolvedPlane, Error> {
    let key = reference.trim();
    if let Some(origin_plane) = resolve_origin_plane(key) {
        return Ok(origin_plane);
    }
    let p = host
        .plane(key)
        .ok_or_else(|| unknown_plane_error(reference))?;
    Ok(ResolvedPlane {
        face_index: p.face_index,
        origin: p.origin,
        u_axis: p.u_axis,
        v_axis: p.v_axis,
        normal: p.normal,
    })
}

fn unknown_plane_error(reference: &str) -> Error {
    Error(format!(
        "unknown plane or face ref {reference:?} (expected xy|xz|yz, origin/plane/<xy|xz|yz>, or an existing work plane/face ref)"
    ))
}

fn resolve_origin_plane(reference: &str) -> Option<ResolvedPlane> {
    let (u_axis, v_axis, normal) = match reference.to_ascii_lowercase().as_str() {
        "xy" | "xy plane" | "origin/plane/xy" => ([1., 0., 0.], [0., 1., 0.], [0., 0., 1.]),
        "yz" | "yz plane" | "origin/plane/yz" => ([0., 1., 0.], [0., 0., 1.], [1., 0., 0.]),
        "xz" | "xz plane" | "origin/plane/xz" => ([1., 0., 0.], [0., 0., 1.], [0., 1., 0.]),
        _ => return None,
    };
    Some(ResolvedPlane {
        face_index: 0,
        origin: [0.0; 3],
        u_axis,
        v_axis,
        normal,
    })
}

/// Resolve a `sketch3d.include` reference: origin point/axes, else an alias the host minted
/// for a work point/axis or body edge/vertex. Ordinals are never re-parsed here, so a ref
/// resolves to exactly the entity the host named.
pub(super) fn resolve_include_ref(
    reference: &str,
    host: &SpatialHostGeometry,
) -> Option<SpatialIncludeKind> {
    let key = reference.trim();
    if let Some(origin) = resolve_origin_include_ref(key) {
        return Some(origin);
    }
    host.includes
        .iter()
        .find(|(aliases, _)| aliases.iter().any(|a| a.eq_ignore_ascii_case(key)))
        .map(|(_, kind)| kind.clone())
}

fn resolve_origin_include_ref(reference: &str) -> Option<SpatialIncludeKind> {
    match reference.to_ascii_lowercase().as_str() {
        "origin/point/center" | "center point" => Some(SpatialIncludeKind::Point([0.0; 3])),
        "origin/axis/x" | "x axis" => Some(SpatialIncludeKind::Segment([0.0; 3], [1.0, 0.0, 0.0])),
        "origin/axis/y" | "y axis" => Some(SpatialIncludeKind::Segment([0.0; 3], [0.0, 1.0, 0.0])),
        "origin/axis/z" | "z axis" => Some(SpatialIncludeKind::Segment([0.0; 3], [0.0, 0.0, 1.0])),
        _ => None,
    }
}
