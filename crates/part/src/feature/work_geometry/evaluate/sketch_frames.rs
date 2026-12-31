// SPDX-License-Identifier: GPL-2.0-only
//! The places that sketches read from evaluated bodies: faces, edge centers, and vertices (#4430).
//!
//! A replay of the datums has no bodies. A reader of the document needs these places too, or it
//! cannot read a sketch that has a model edge as its origin.

use super::{WorkGeometryEvaluation, WorkPlaneError};
use crate::sketch::SketchPlane;
use oblikovati_sketch::{PlacedSketch, SketchFrameOrigin, SketchPlacement};
use std::{collections::BTreeMap, sync::Arc};

pub(super) type SketchFaces = BTreeMap<Vec<u8>, Result<SketchPlane, WorkPlaneError>>;
pub(super) type SketchFrameOrigins = BTreeMap<Vec<u8>, Result<[f64; 3], WorkPlaneError>>;

/// The body places of the last evaluation. A copy is cheap; a file does not keep them.
#[derive(Clone, Debug, Default)]
pub(crate) struct EvaluatedSketchFrames {
    faces: Arc<SketchFaces>,
    origins: Arc<SketchFrameOrigins>,
}

impl WorkGeometryEvaluation {
    /// Example: `document.keep_sketch_frames(evaluation.sketch_frames())`
    pub(crate) fn sketch_frames(&self) -> EvaluatedSketchFrames {
        EvaluatedSketchFrames {
            faces: Arc::new(self.sketch_faces.clone()),
            origins: Arc::new(self.sketch_frame_origins.clone()),
        }
    }

    /// Add the body places to a replay that has only datums.
    /// Example: `datums.with_sketch_frames(&document_frames)`
    pub(crate) fn with_sketch_frames(mut self, frames: &EvaluatedSketchFrames) -> Self {
        self.sketch_faces.clone_from(&frames.faces);
        self.sketch_frame_origins.clone_from(&frames.origins);
        self
    }
}

/// The place of this sketch comes from a body.
/// Example: `sketches.iter().any(reads_body_place)`
pub(crate) fn reads_body_place(sketch: &PlacedSketch) -> bool {
    let origin = sketch.frame_edit().and_then(|edit| edit.origin.as_ref());
    matches!(origin, Some(SketchFrameOrigin::Topology(_)))
        || matches!(sketch.placement(), SketchPlacement::Face(_))
}
