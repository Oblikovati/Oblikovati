// SPDX-License-Identifier: GPL-2.0-only
//! `sketch3d.addSurfaceCurve` on a face that is not flat, and the intersection of each face
//! (#4426, #4430).
//!
//! The sketch knows only planes without a border. The evaluated part has the exact surface, thus it computes the
//! curve, and the sketch keeps the result.

use super::{sketch::active_part_id, sketch_placement::decode_hex_key};
use crate::{DocumentFiles, Workspace, WorkspaceError};
use oblikovati_api::wire::AddSketch3DSurfaceCurveArgs;
use oblikovati_foundation::DomainError;
use oblikovati_part::{EvaluatedPart, PartDocument};
use oblikovati_sketch::{Sketch3D, SpatialHostGeometry};

type Vec3 = [f64; 3];
type Path = Vec<Vec3>;

/// The spans in which a source curve is projected; the Go host has the same number.
const PROJECTION_SPANS: f64 = 64.0;
/// Chord height of a round source curve, in cm.
const SOURCE_DEFLECTION_CM: f64 = 1.0e-3;

/// A face of the model: its names, its number in the model, and its reference key.
pub(super) struct ModelFace {
    pub aliases: Vec<String>,
    pub ordinal: usize,
    pub key: Vec<u8>,
    pub is_flat: bool,
}

/// What the names of a request mean in the evaluated part.
pub(super) struct FaceCurveSolver<'a> {
    pub evaluated: &'a EvaluatedPart,
    pub part: &'a PartDocument,
    pub faces: &'a [ModelFace],
    /// The names and the frames `[origin, x axis, y axis, normal]` of flat faces and work planes.
    pub planes: &'a SpatialHostGeometry,
}

/// One of the two surfaces of an intersection.
enum Operand<'a> {
    Face(&'a ModelFace),
    Plane([Vec3; 2]),
}

impl<F: DocumentFiles> Workspace<F> {
    /// The curve that Curve on Face makes through the parameters `uv` of a face of the active
    /// Part, for the picture of the open command. `face` is a reference key, also with `face:`
    /// before it. Less than two points have no curve.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.face_curve_points("face:0a", &[[0.0, 0.0], [1.0, 1.0]]).is_err());
    /// ```
    pub fn face_curve_points(
        &mut self,
        face: &str,
        uv: &[[f64; 2]],
    ) -> Result<Vec<[f64; 3]>, WorkspaceError> {
        if uv.len() < 2 {
            return Ok(Vec::new());
        }
        let name = face.strip_prefix("face:").unwrap_or(face);
        let key = decode_hex_key(name).map_err(|cause| WorkspaceError::Invalid(cause.0))?;
        let part = active_part_id(&self.state);
        let part = part.map_err(|cause| WorkspaceError::Invalid(cause.0))?;
        // The result of the part is kept until the part changes, thus this call is cheap.
        let evaluated = self.state.evaluate_part(part)?;
        Ok(smooth_path(&evaluated, &key, uv)?)
    }
}

/// A smooth curve between the parameters, not between the points, stays on the surface.
fn smooth_path(
    evaluated: &EvaluatedPart,
    key: &[u8],
    pairs: &[[f64; 2]],
) -> Result<Path, DomainError> {
    evaluated.uv_points_on_face(key, &Sketch3D::smooth_parameters(pairs))
}

impl FaceCurveSolver<'_> {
    /// The number of the face and the curves of the request; `None` when the sketch does the request
    /// itself: all surfaces are work planes, or the curve is on a flat face.
    pub(super) fn solve(
        &self,
        request: &AddSketch3DSurfaceCurveArgs,
    ) -> Result<Option<(usize, Vec<Path>)>, DomainError> {
        let faces = request.face_refs.as_deref().unwrap_or_default();
        if request.kind == "intersection" {
            let works = request.work_refs.as_deref().unwrap_or_default();
            return self.intersection(faces, works);
        }
        let ([name], "onFace" | "projectToSurface") = (faces, request.kind.as_str()) else {
            return Ok(None);
        };
        let Some(face) = self.curved_face(name) else {
            return Ok(None);
        };
        let path = self.single_face_curve(face, request)?;
        Ok(Some((face.ordinal, vec![path])))
    }

    fn single_face_curve(
        &self,
        face: &ModelFace,
        request: &AddSketch3DSurfaceCurveArgs,
    ) -> Result<Path, DomainError> {
        match request.kind.as_str() {
            "onFace" => self.on_face(face, request),
            _ => self.projection(face, request),
        }
    }

    fn face(&self, name: &str) -> Option<&ModelFace> {
        let mut faces = self.faces.iter();
        faces.find(|face| is_named(&face.aliases, name))
    }

    fn curved_face(&self, name: &str) -> Option<&ModelFace> {
        self.face(name).filter(|face| !face.is_flat)
    }

    /// The curves go only to the border of each face. The square that the sketch gives to a plane
    /// made a curve that was longer than a small flat face (#4430).
    fn intersection(
        &self,
        faces: &[String],
        works: &[String],
    ) -> Result<Option<(usize, Vec<Path>)>, DomainError> {
        let mut names = faces.iter().chain(works);
        let Some(first) = names.find_map(|name| self.face(name)) else {
            return Ok(None);
        };
        let mut paths = Vec::new();
        for [a, b] in surface_pairs(faces, works)? {
            paths.extend(self.pair_section(a, b)?);
        }
        Ok(Some((first.ordinal, paths)))
    }

    fn pair_section(&self, a: &str, b: &str) -> Result<Vec<Path>, DomainError> {
        let evaluated = self.evaluated;
        match (self.operand(a)?, self.operand(b)?) {
            (Operand::Face(a), Operand::Face(b)) => evaluated.face_face_section(&a.key, &b.key),
            (Operand::Face(face), Operand::Plane(plane))
            | (Operand::Plane(plane), Operand::Face(face)) => {
                evaluated.face_plane_section(&face.key, plane)
            }
            (Operand::Plane(_), Operand::Plane(_)) => Err(refused(
                "intersection",
                format!("a face of the model in each pair, got {a:?} and {b:?}"),
            )),
        }
    }

    fn operand(&self, name: &str) -> Result<Operand<'_>, DomainError> {
        if let Some(face) = self.face(name) {
            return Ok(Operand::Face(face));
        }
        let [origin, _, _, normal] = self.plane(name)?;
        Ok(Operand::Plane([origin, normal]))
    }

    /// The frame of a flat face, a work plane, or an origin plane.
    fn plane(&self, name: &str) -> Result<[Vec3; 4], DomainError> {
        if let Some(frame) = self.planes.plane_frame(name) {
            return Ok(frame);
        }
        let name = match name.trim().to_ascii_lowercase().as_str() {
            short @ ("xy" | "xz" | "yz") => format!("origin/plane/{short}"),
            _ => name.trim().to_owned(),
        };
        let [origin, x, y] = self.evaluated.item_axes(self.part, &name)?;
        let normal = std::array::from_fn(|i| {
            let (j, k) = ((i + 1) % 3, (i + 2) % 3);
            x[j].mul_add(y[k], -(x[k] * y[j]))
        });
        Ok([origin, x, y, normal])
    }

    fn on_face(
        &self,
        face: &ModelFace,
        request: &AddSketch3DSurfaceCurveArgs,
    ) -> Result<Path, DomainError> {
        let raw = request.uv.as_deref().unwrap_or_default();
        let (pairs, rest) = raw.as_chunks::<2>();
        if pairs.len() < 2 || !rest.is_empty() {
            let expected = format!("two or more [u, v] pairs in uv, got {} numbers", raw.len());
            return Err(refused("onFace", expected));
        }
        smooth_path(self.evaluated, &face.key, pairs)
    }

    fn projection(
        &self,
        face: &ModelFace,
        request: &AddSketch3DSurfaceCurveArgs,
    ) -> Result<Path, DomainError> {
        let source = self.source_path(request)?;
        match request.projection_type.as_str() {
            "" | "closestPoint" => self.evaluated.path_on_face(&face.key, &source, None),
            "alongVector" => {
                self.evaluated
                    .path_on_face(&face.key, &source, Some(self.direction(request)?))
            }
            "wrap" => self.wrap_projection(face, &source, &request.wrap_plane_ref),
            other => Err(refused(
                "projectionType",
                format!("closestPoint, alongVector, or wrap, got {other:?}"),
            )),
        }
    }

    fn wrap_projection(
        &self,
        face: &ModelFace,
        source: &Path,
        wrap_plane_ref: &str,
    ) -> Result<Path, DomainError> {
        let [origin, x, y, _] = self.plane(wrap_plane_ref)?;
        self.evaluated
            .wrapped_path_on_face(&face.key, source, [origin, x, y])
    }

    fn source_path(&self, request: &AddSketch3DSurfaceCurveArgs) -> Result<Path, DomainError> {
        let index = usize::try_from(request.sketch_index).ok();
        let sketch = index.and_then(|i| self.part.sketches().spatial_sketches().get(i));
        let id = request.source_entity_id;
        let path = sketch.and_then(|sketch| sketch.curve_path(id, SOURCE_DEFLECTION_CM));
        let path = path.ok_or_else(|| {
            let index = request.sketch_index;
            refused(
                "sourceEntityId",
                format!("a curve of the 3D sketch {index}, got {id}"),
            )
        })?;
        Ok(divided(&path))
    }

    /// The direction of the request, or that of the first line or plane in `workRefs`.
    fn direction(&self, request: &AddSketch3DSurfaceCurveArgs) -> Result<Vec3, DomainError> {
        if let Some(raw) = request.project_direction.as_deref() {
            return Vec3::try_from(raw)
                .map_err(|_| refused("projectDirection", format!("[x, y, z], got {raw:?}")));
        }
        let works = request.work_refs.as_deref().unwrap_or_default();
        let name = works.iter().find(|n| !n.trim().is_empty()).ok_or_else(|| {
            refused(
                "projectToSurface",
                "projectDirection or a line in workRefs for alongVector".into(),
            )
        })?;
        self.work_ref_direction(name)
    }

    fn work_ref_direction(&self, name: &str) -> Result<Vec3, DomainError> {
        if let Ok([_, _, _, normal]) = self.plane(name) {
            return Ok(normal);
        }
        match self.evaluated.item_outline(self.part, name)?.as_slice() {
            [[start, end]] if start != end => Ok(std::array::from_fn(|i| end[i] - start[i])),
            _ => Err(refused(
                "workRefs",
                format!("a line or a plane, got {name:?}"),
            )),
        }
    }
}

/// Each face with each work item, or the two surfaces of one list.
fn surface_pairs<'a>(
    faces: &'a [String],
    works: &'a [String],
) -> Result<Vec<[&'a str; 2]>, DomainError> {
    match (faces, works) {
        ([a, b], []) | ([], [a, b]) => Ok(vec![[a, b]]),
        ([_, ..], [_, ..]) => {
            let pairs = faces.iter().flat_map(|a| works.iter().map(move |b| [a, b]));
            Ok(pairs.map(|pair| pair.map(String::as_str)).collect())
        }
        _ => {
            let count = faces.len() + works.len();
            let expected = format!("two surfaces in total, got {count}");
            Err(refused("intersection", expected))
        }
    }
}

fn is_named(aliases: &[String], name: &str) -> bool {
    aliases
        .iter()
        .any(|it| it.eq_ignore_ascii_case(name.trim()))
}

fn refused(subject: &str, expected: String) -> DomainError {
    DomainError::Validation {
        subject: format!("sketch3d.addSurfaceCurve {subject}"),
        expected,
    }
}

/// Divide the chords of a path into almost equal spans, because the image of a straight line on
/// a curved surface is not straight.
fn divided(path: &[Vec3]) -> Path {
    let length = |[a, b]: &[Vec3; 2]| {
        let gap = a.iter().zip(b).map(|(a, b)| (b - a) * (b - a));
        gap.sum::<f64>().sqrt()
    };
    let total: f64 = path.array_windows().map(length).sum();
    let spans = path.array_windows().flat_map(|chord| {
        let [a, b] = *chord;
        let count = (PROJECTION_SPANS * length(chord) / total).ceil().max(1.0);
        let steps = 1..=count as usize;
        steps.map(move |step| {
            let t = step as f64 / count;
            std::array::from_fn(|i| a[i] + t * (b[i] - a[i]))
        })
    });
    path.first().copied().into_iter().chain(spans).collect()
}
