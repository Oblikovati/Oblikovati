// SPDX-License-Identifier: GPL-2.0-only
//! Cylindrical/conical face eligibility queries and Thread evaluation during ordered Part replay (#3918).
use super::blend::thread::{
    ThreadableFaceInfo, build_thread_overlay_triangles, inspect_threadable_face,
    is_threadable_surface, validate_thread_compatibility,
};
use super::display_marks::inherit_display;
use super::*;
use crate::feature::thread::ResolvedThread;
use crate::kernel::prism::FaceLines;

impl NamedSolid {
    /// Inspect one named face and return its cylindrical/conical thread geometry if eligible.
    /// Example: `solid.threadable_face_info(&history, document, &face_key)?`.
    pub fn threadable_face_info(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        face_key: &[u8],
    ) -> Result<Option<ThreadableFaceInfo>, String> {
        let shape = self.native_shape(history, document)?;
        let face = self.native_face(history, document, face_key)?;
        inspect_threadable_face(Some(shape), face)
    }

    /// Return whether this solid contains at least one cylindrical or conical face.
    /// Example: `solid.has_threadable_faces(&history, document)`.
    pub fn has_threadable_faces(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> bool {
        let Ok(keys) = self.face_reference_keys(history, document) else {
            return false;
        };
        keys.iter().any(|key| {
            self.native_face(history, document, key)
                .is_ok_and(is_threadable_surface)
        })
    }

    /// The thread lines on the faces of this solid.
    pub(crate) fn thread_overlays(&self) -> &[FaceLines] {
        match self {
            Self::Prism(_) => &[],
            Self::Derived(body) => body.thread_overlays(),
        }
    }

    /// The triangles of all thread lines that this solid shows, for the view and for a picture.
    /// Example: `let has_threads = !body.thread_overlay_triangles().is_empty();`
    pub fn thread_overlay_triangles(&self) -> Vec<crate::kernel::DisplayTriangle> {
        let lines = self.thread_overlays().iter();
        lines.flat_map(|face| &face.triangles).copied().collect()
    }

    /// Compute cosmetic thread overlay triangles for a live preview before committing.
    pub fn thread_preview_triangles(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        input: &ResolvedThread,
    ) -> Result<Vec<crate::kernel::DisplayTriangle>, String> {
        let shape = self.native_shape(history, document)?;
        let face = self.native_face(history, document, &input.face)?;
        let info = inspect_threadable_face(Some(shape), face)?
            .ok_or_else(|| "thread preview: expected a cylindrical or conical face".to_owned())?;
        validate_thread_compatibility(&info, input)?;
        build_thread_overlay_triangles(face, &info, input)
    }
}

impl CertifiedNamedSolidEvaluator<'_> {
    pub(super) fn evaluate_named_thread(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: ResolvedThread,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let overlays = self.compute_thread_overlays(feature, body, &input)?;
        let candidate = body
            .rigid_candidate(
                self.history,
                self.document,
                &[RigidMotion::Translation([0.0; 3])],
            )
            .map_err(|message| thread_failure(feature, message))?;
        let mut named = candidate
            .name_topology(self.history, self.document, feature)
            .map_err(|message| thread_failure(feature, message))?;
        apply_thread_overlays(&mut named, body, input.face, overlays);
        self.verify_and_return(body, NamedSolid::Derived(Box::new(named)))
    }

    fn compute_thread_overlays(
        &self,
        f: FeatureId,
        body: &NamedSolid,
        input: &ResolvedThread,
    ) -> Result<Vec<crate::kernel::DisplayTriangle>, PartFeatureFailure<EvaluationFailure>> {
        let (h, d) = (self.history, self.document);
        let shape = body
            .native_shape(h, d)
            .map_err(PartFeatureFailure::BodyReference)?;
        let face = body
            .native_face(h, d, &input.face)
            .map_err(PartFeatureFailure::BodyReference)?;
        let info = inspect_thread_face(f, shape, face)?;
        validate_thread_compatibility(&info, input).map_err(|m| thread_failure(f, m))?;
        build_thread_overlay_triangles(face, &info, input).map_err(|m| thread_failure(f, m))
    }
}

fn inspect_thread_face(
    f: FeatureId,
    shape: &Shape,
    face: &Shape,
) -> Result<
    crate::kernel::prism::named::blend::thread::ThreadableFaceInfo,
    PartFeatureFailure<EvaluationFailure>,
> {
    inspect_threadable_face(Some(shape), face)
        .map_err(|m| thread_failure(f, m))?
        .ok_or_else(|| {
            thread_failure(
                f,
                "thread face: expected a cylindrical or conical face".into(),
            )
        })
}

fn apply_thread_overlays(
    named: &mut BlendNamedTopology,
    body: &NamedSolid,
    face: Vec<u8>,
    triangles: Vec<crate::kernel::DisplayTriangle>,
) {
    inherit_display(named, body);
    let mut threads = body.thread_overlays().to_vec();
    threads.push(FaceLines { face, triangles });
    named.set_thread_overlays(threads);
}

fn thread_failure(feature: FeatureId, message: String) -> PartFeatureFailure<EvaluationFailure> {
    PartFeatureFailure::Kernel(
        Phase::Hole
            .refused(Kind::InvalidResult, Entity::Body, message)
            .for_feature(feature),
    )
}
