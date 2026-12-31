// SPDX-License-Identifier: GPL-2.0-only
//! Curves of a 3D sketch on the faces and edges of an evaluated part (#4426).

use super::evaluated::{EvaluatedPart, eval_err};
use crate::kernel::{
    NamedSolid,
    body_queries::face_curves::{
        EdgeCurve, along_vector_on_face, closest_on_face, edge_path, face_section, plane_section,
        uv_on_face, wrapped_on_face,
    },
    edge_projection::project_edge,
    face_outline::border_edges,
};
use crate::{sketch::SketchPlane, tolerances::OUTLINE_CHORD_CM};
use martensite_tkbrep::topods::Shape;
use oblikovati_foundation::{DomainError, PlanarCurve};

type Vec3 = [f64; 3];
type Path = Vec<Vec3>;

impl EvaluatedPart {
    /// The path of the edge with the reference key `key`. A round edge also gives its center and
    /// the normal about which the path goes counterclockwise.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// assert!(evaluated.edge_path(b"no edge").is_err());
    /// ```
    pub fn edge_path(&self, key: &[u8]) -> Result<EdgeCurve, DomainError> {
        let edge = self.edge_of(key)?;
        edge_path(&edge).map_err(|cause| eval_err("edge curve", cause))
    }

    /// Project `path` on the surface of the face `key`: along `direction`, or to the nearest
    /// points without one.
    ///
    /// # Example
    /// ```no_run
    /// # fn f(part: &oblikovati_part::EvaluatedPart, face: &[u8]) {
    /// let _ = part.path_on_face(face, &[[0.0, -2.0, 1.0]], Some([0.0, 1.0, 0.0]));
    /// # }
    /// ```
    pub fn path_on_face(
        &self,
        key: &[u8],
        path: &[Vec3],
        direction: Option<Vec3>,
    ) -> Result<Path, DomainError> {
        let face = self.face_of(key)?;
        let projected = match direction {
            Some(direction) => along_vector_on_face(&face, path, direction),
            None => closest_on_face(&face, path),
        };
        projected.map_err(|cause| eval_err("projection on a face", cause))
    }

    /// Lay the flat `path` on the face `key` and keep its lengths. `frame` is the origin and the
    /// two axes of the plane of the path.
    ///
    /// # Example
    /// ```no_run
    /// # fn f(part: &oblikovati_part::EvaluatedPart, face: &[u8]) {
    /// let frame = [[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];
    /// let _ = part.wrapped_path_on_face(face, &[[0.5, -1.0, 1.0]], frame);
    /// # }
    /// ```
    pub fn wrapped_path_on_face(
        &self,
        key: &[u8],
        path: &[Vec3],
        frame: [Vec3; 3],
    ) -> Result<Path, DomainError> {
        let face = self.face_of(key)?;
        wrapped_on_face(&face, path, frame).map_err(|cause| eval_err("wrap on a face", cause))
    }

    /// The points of the face `key` with the surface parameters `uv`.
    ///
    /// # Example
    /// ```no_run
    /// # fn f(part: &oblikovati_part::EvaluatedPart, face: &[u8]) {
    /// let _ = part.uv_points_on_face(face, &[[0.0, 0.5], [1.0, 1.0]]);
    /// # }
    /// ```
    pub fn uv_points_on_face(&self, key: &[u8], uv: &[[f64; 2]]) -> Result<Path, DomainError> {
        let face = self.face_of(key)?;
        uv_on_face(&face, uv).map_err(|cause| eval_err("curve on a face", cause))
    }

    /// The curves in which the face `key` meets the infinite plane `[origin, normal]`.
    ///
    /// # Example
    /// ```no_run
    /// # fn f(part: &oblikovati_part::EvaluatedPart, face: &[u8]) {
    /// let _ = part.face_plane_section(face, [[0.0; 3], [0.0, 0.0, 1.0]]);
    /// # }
    /// ```
    pub fn face_plane_section(
        &self,
        key: &[u8],
        plane: [Vec3; 2],
    ) -> Result<Vec<Path>, DomainError> {
        let face = self.face_of(key)?;
        plane_section(&face, plane).map_err(|cause| eval_err("section of a face", cause))
    }

    /// The curves in which the faces with the keys `first` and `second` meet.
    ///
    /// # Example
    /// ```no_run
    /// # fn f(part: &oblikovati_part::EvaluatedPart, first: &[u8], second: &[u8]) {
    /// let _ = part.face_face_section(first, second);
    /// # }
    /// ```
    pub fn face_face_section(&self, first: &[u8], second: &[u8]) -> Result<Vec<Path>, DomainError> {
        let (first, second) = (self.face_of(first)?, self.face_of(second)?);
        face_section(&first, &second).map_err(|cause| eval_err("section of two faces", cause))
    }

    /// The edges around the face `key` in the coordinates of `plane`, the holes included.
    ///
    /// # Example
    /// ```ignore
    /// let curves = part.face_border_curves(&key, part.sketch_plane(&doc, sketch)?)?;
    /// ```
    pub(crate) fn face_border_curves(
        &self,
        key: &[u8],
        plane: SketchPlane,
    ) -> Result<Vec<PlanarCurve>, DomainError> {
        let refuse = |cause: String| eval_err("boundary of a face", cause);
        let map = |point| plane.to_sketch(point).map_err(|cause| cause.to_string());
        let edges = border_edges(&self.face_of(key)?).map_err(refuse)?;
        let edges = edges.iter();
        let curves = edges.map(|edge| project_edge(edge, &map, OUTLINE_CHORD_CM));
        curves.collect::<Result<_, _>>().map_err(refuse)
    }

    pub(crate) fn edge_of(&self, key: &[u8]) -> Result<Shape, DomainError> {
        let (scope, guid) = (self.scope(), self.document_guid());
        self.shape_of(key, |body| body.native_edge(scope, guid, key).cloned())
    }

    pub(crate) fn face_of(&self, key: &[u8]) -> Result<Shape, DomainError> {
        let (scope, guid) = (self.scope(), self.document_guid());
        self.shape_of(key, |body| body.native_face(scope, guid, key).cloned())
    }

    /// A key does not tell its body, thus each body gets the question.
    fn shape_of(
        &self,
        key: &[u8],
        find: impl Fn(&NamedSolid) -> Result<Shape, String>,
    ) -> Result<Shape, DomainError> {
        let mut bodies = self.evaluation().ordered_bodies();
        let found = bodies.find_map(|body| find(body).ok());
        let subject = || format!("reference key {:?}", String::from_utf8_lossy(key));
        found.ok_or_else(|| eval_err(subject(), "expected a face or an edge of this part"))
    }
}
