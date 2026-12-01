// SPDX-License-Identifier: GPL-2.0-only
//! Browser multi-feature toggle and undoable sketch/feature deletion.
use crate::owner::{
    DesktopOwner, DispatchWakeup, DocumentFiles, DocumentObserverFactory, GuidSource,
    HeadInvalidation, TransactionObserver, WorkspaceObserver,
};
use oblikovati_api::Error;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::FeatureId,
    history::{DocumentDatumDeleteError, DocumentSketchDeleteError, DocumentSnapshot},
};
use oblikovati_session::selection::SelectionClickMode;

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn toggle_browser_feature(
        &mut self,
        document: u64,
        feature: FeatureId,
    ) -> Result<bool, String> {
        self.require_browser_document(document)?;
        let changed = self
            .files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .toggle_browser_feature_selection(feature)
            .map_err(|cause| cause.to_string())?;
        self.model_face = None;
        self.model_edges.clear();
        self.face_appearance_picks.clear();
        self.selected_occurrence = None;
        Ok(changed)
    }

    pub(in crate::owner) fn delete_browser_items(
        &mut self,
        document: u64,
        sketches: &[DocumentSketchId],
        features: &[FeatureId],
    ) -> Result<bool, String> {
        self.require_browser_document(document)?;
        if self.active_sketch_edit().is_some() || self.active_spatial_sketch_for(document).is_some()
        {
            return Err("cannot delete browser items while editing a sketch".into());
        }
        if sketches.is_empty() && features.is_empty() {
            return Ok(false);
        }
        let label = delete_label(sketches.len(), features.len());
        oblikovati_automation::edit_part_with_checkpoints(
            &mut self.files,
            &mut self.part_scenes,
            document,
            label,
            |snapshot, _| delete_items_from_snapshot(snapshot, sketches, features),
        )
        .map_err(|cause| cause.0)?;
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .set_browser_sketch_selection(None, SelectionClickMode::Replace, false)
            .map_err(|cause| cause.to_string())?;
        self.model_face = None;
        self.model_edges.clear();
        self.face_appearance_picks.clear();
        self.selected_occurrence = None;
        if self
            .create_features
            .spatial_sketch
            .last_finished
            .is_some_and(|(doc, _)| doc == document)
        {
            self.create_features.spatial_sketch.last_finished = None;
        }
        if let Some((shown_doc, shown_feature)) = self.shown_feature_dimensions
            && shown_doc == document
            && features.contains(&shown_feature)
        {
            self.shown_feature_dimensions = None;
        }
        Ok(true)
    }
}

fn delete_label(sketches: usize, features: usize) -> &'static str {
    match (sketches, features) {
        (1, 0) => "Delete Sketch",
        (0, 1) => "Delete Feature",
        _ => "Delete",
    }
}

fn delete_items_from_snapshot(
    snapshot: &mut DocumentSnapshot,
    sketches: &[DocumentSketchId],
    features: &[FeatureId],
) -> Result<(), Error> {
    let mut remaining_sketches = unique_sketches(sketches);
    let mut remaining_features = ordered_features(snapshot, features);
    let mut pruned_by_sketch = std::collections::BTreeSet::new();
    while !remaining_features.is_empty() || !remaining_sketches.is_empty() {
        let mut progress = false;
        let mut deferred_features = Vec::new();
        for id in remaining_features {
            if pruned_by_sketch.contains(&id) {
                progress = true;
                continue;
            }
            match snapshot.delete_datum(id) {
                Ok(_) => progress = true,
                Err(DocumentDatumDeleteError::Consumed { .. }) => deferred_features.push(id),
                Err(cause) => return Err(Error(cause.to_string())),
            }
        }
        let mut deferred_sketches = Vec::new();
        for id in remaining_sketches {
            match snapshot.delete_sketch(id) {
                Ok(report) => {
                    pruned_by_sketch.extend(report.construction_datums);
                    progress = true;
                }
                Err(DocumentSketchDeleteError::Consumed { .. }) => deferred_sketches.push(id),
                Err(cause) => return Err(Error(cause.to_string())),
            }
        }
        remaining_features = deferred_features;
        remaining_sketches = deferred_sketches;
        if !progress {
            if let Some(&id) = remaining_features.first() {
                snapshot
                    .delete_datum(id)
                    .map_err(|cause| Error(cause.to_string()))?;
            }
            if let Some(&id) = remaining_sketches.first() {
                snapshot
                    .delete_sketch(id)
                    .map_err(|cause| Error(cause.to_string()))?;
            }
            break;
        }
    }
    Ok(())
}

fn unique_sketches(sketches: &[DocumentSketchId]) -> Vec<DocumentSketchId> {
    let mut unique = Vec::with_capacity(sketches.len());
    for &id in sketches {
        if !unique.contains(&id) {
            unique.push(id);
        }
    }
    unique
}

fn ordered_features(snapshot: &DocumentSnapshot, features: &[FeatureId]) -> Vec<FeatureId> {
    let mut unique = Vec::with_capacity(features.len());
    for &id in features {
        if !unique.contains(&id) {
            unique.push(id);
        }
    }
    // Reverse topological order lets later dependent features delete before their parents.
    let mut ordered: Vec<FeatureId> = snapshot
        .work_geometry
        .features()
        .iter()
        .rev()
        .map(|feature| feature.id())
        .filter(|id| unique.contains(id))
        .collect();
    for id in unique {
        if !ordered.contains(&id) {
            ordered.push(id);
        }
    }
    ordered
}
