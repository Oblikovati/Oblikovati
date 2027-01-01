// SPDX-License-Identifier: GPL-2.0-only
//! The silhouette curves in a sketch follow the model (#4405).

use super::{
    PartFeatureSlice,
    wire_cut_edges::{self, record_followed, section_source},
    wire_ext::decode_json,
    wire_helpers::wire_err,
};
use crate::{PartDocument, PartEvaluationService};
use oblikovati_api::wire::ProjectSilhouetteArgs;
use oblikovati_foundation::{Document as _, DomainError, PlanarCurve, RecipeIdError};
use oblikovati_sketch::{DocumentSketchId, DocumentSketches, SketchEntityId, SketchError};

impl PartFeatureSlice {
    /// The outline of `sketch.projectSilhouette` on the plane of its sketch, from the model before the
    /// first feature that reads the sketch.
    ///
    /// # Example
    /// ```
    /// use oblikovati_api::wire::ProjectSilhouetteArgs;
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService, PartFeatureSlice};
    /// let part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let args = ProjectSilhouetteArgs { face_ref: "all".into(), ..Default::default() };
    /// let outline = PartFeatureSlice::silhouette_outline(&part, &mut PartEvaluationService::new(), &args);
    /// assert!(outline.is_err(), "the part has no sketch");
    /// ```
    pub fn silhouette_outline(
        doc: &PartDocument,
        eval: &mut PartEvaluationService,
        args: &ProjectSilhouetteArgs,
    ) -> Result<Vec<PlanarCurve>, DomainError> {
        silhouette_outline(doc, eval, args)
    }

    /// Synchronize the sections and the silhouettes in the sketches in place without disturbing
    /// authored geometry.
    pub fn sync_cut_edge_projections(
        doc: &mut PartDocument,
        eval: &mut PartEvaluationService,
    ) -> Result<bool, DomainError> {
        let has_cut = wire_cut_edges::sync_cut_edge_projections(doc, eval)?;
        Ok(sync_silhouettes(doc, eval)? || has_cut)
    }
}

/// The current outline for the sketch of the request. The model is the state before the first
/// feature that reads the sketch, thus a feature of the sketch does not change its own source.
fn silhouette_outline(
    doc: &PartDocument,
    eval: &mut PartEvaluationService,
    args: &ProjectSilhouetteArgs,
) -> Result<Vec<PlanarCurve>, DomainError> {
    let sketch = doc.sketches().at_wire_index(args.sketch_index);
    let sketch = sketch.map_err(outline_err)?.id();
    outline_of(doc, eval, sketch, args)
}

fn outline_of(
    doc: &PartDocument,
    eval: &mut PartEvaluationService,
    sketch: DocumentSketchId,
    args: &ProjectSilhouetteArgs,
) -> Result<Vec<PlanarCurve>, DomainError> {
    let evaluated = eval.evaluate(&mut doc.clone())?;
    let plane = evaluated.sketch_plane(doc, sketch).map_err(outline_err)?;
    section_source(doc, eval, sketch, &evaluated)?.silhouette_on(plane, args)
}

/// Move the silhouettes of each sketch. A silhouette that cannot follow makes its sketch failed,
/// and the others continue.
fn sync_silhouettes(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
) -> Result<bool, DomainError> {
    let sketches = doc.sketches().sketches().iter();
    let linked = sketches.map(|it| (it.id(), it.silhouette_requests()));
    let linked: Vec<_> = linked
        .filter(|(_, requests)| !requests.is_empty())
        .collect();
    let mut changed = false;
    for (sketch, requests) in linked {
        let followed = follow_outlines(doc, eval, sketch, &requests);
        changed |= record_followed(doc, (sketch, "silhouette"), followed)?;
    }
    Ok(changed)
}

type Outlines = Vec<(String, Vec<PlanarCurve>)>;

fn follow_outlines(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    sketch: DocumentSketchId,
    requests: &[String],
) -> Result<bool, DomainError> {
    let outlines = requests.iter().map(|request| {
        let args: ProjectSilhouetteArgs = decode_json("projectSilhouette", request)?;
        Ok((request.clone(), outline_of(doc, eval, sketch, &args)?))
    });
    let outlines = outlines.collect::<Result<Outlines, DomainError>>()?;
    if !needs_move(doc, sketch, &outlines)? {
        return Ok(false);
    }
    doc.edit_sketches(|sketches, ids, _| {
        let mut reserve = || ids.allocate().map(SketchEntityId);
        move_outlines(sketches, sketch, &outlines, &mut reserve)
    })?;
    Ok(true)
}

/// An edit of the part makes a new generation, thus only a trial, which takes no identity of the
/// part, can tell that it is necessary.
fn needs_move(
    doc: &PartDocument,
    sketch: DocumentSketchId,
    outlines: &Outlines,
) -> Result<bool, DomainError> {
    let mut next = doc.base().reservations().high_water();
    let mut trial_ids = || {
        next += 1;
        Ok(SketchEntityId(next))
    };
    let mut trial = doc.sketches().clone();
    Ok(move_outlines(&mut trial, sketch, outlines, &mut trial_ids)? > 0)
}

fn move_outlines(
    sketches: &mut DocumentSketches,
    sketch: DocumentSketchId,
    outlines: &Outlines,
    reserve: &mut dyn FnMut() -> Result<SketchEntityId, RecipeIdError>,
) -> Result<usize, DomainError> {
    let mut moved = 0;
    for (request, outline) in outlines {
        let followed = sketches.follow_silhouette(sketch, request, outline, reserve);
        moved += followed.map_err(|cause: SketchError| outline_err(cause))?;
    }
    Ok(moved)
}

fn outline_err(cause: impl std::fmt::Display) -> DomainError {
    wire_err("projectSilhouette", cause)
}
