// SPDX-License-Identifier: GPL-2.0-only
//! Show Dimensions of a feature in the Model Browser (#4429): the dimensions of the sketches that
//! the feature uses, while those sketches stay hidden.

use super::WireRequest;
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::{
    METHOD_TRANSACTION_ABORT, METHOD_TRANSACTION_BEGIN, TransactionBeginArgs,
};
use oblikovati_command_core::SketchAnnotation;
use oblikovati_foundation::{DatumFeatureId, DocumentId};
use oblikovati_gui::{GuiBrowserSketch, GuiShellAction};
use oblikovati_workspace::DocumentFiles;

/// The labels of the feature that the user chose.
#[derive(Debug)]
pub(in crate::runtime) struct FeatureDimensions {
    feature: DatumFeatureId,
    /// The document state that the labels belong to.
    state: Option<(DocumentId, u64)>,
    labels: Vec<SketchAnnotation>,
}

impl FeatureDimensions {
    pub(in crate::runtime) const fn has_labels(&self) -> bool {
        !self.labels.is_empty()
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Show the dimensions of a feature, or take them away.
    pub(in crate::runtime) fn show_feature_dimensions(
        &mut self,
        feature: Option<DatumFeatureId>,
    ) -> Result<(), String> {
        let had_labels = self.frame.feature_dimensions.take().is_some();
        if let Some(feature) = feature {
            self.frame.feature_dimensions = Some(self.read_feature_dimensions(feature)?);
        }
        if had_labels {
            self.refresh_sketch_annotations();
        }
        Ok(())
    }

    fn read_feature_dimensions(
        &mut self,
        feature: DatumFeatureId,
    ) -> Result<FeatureDimensions, String> {
        let hidden = self.hidden_sketches_of(feature);
        let labels = self.in_trial("Show Dimensions", |rt| rt.labels_of(&hidden))?;
        Ok(FeatureDimensions {
            feature,
            state: self.document_state(),
            labels,
        })
    }

    /// A visible sketch shows its own dimensions.
    fn hidden_sketches_of(&self, feature: DatumFeatureId) -> Vec<GuiBrowserSketch> {
        let browser = self.frame.projection.browser();
        let sketches = browser.into_iter().flat_map(|browser| &browser.sketches);
        let own = sketches.filter(|it| it.consumed_by == Some(feature) && !it.visible);
        own.cloned().collect()
    }

    /// Only a visible sketch has labels, thus the trial shows the sketches first.
    fn labels_of(
        &mut self,
        sketches: &[GuiBrowserSketch],
    ) -> Result<Vec<SketchAnnotation>, String> {
        for sketch in sketches {
            self.show_hidden_sketch(sketch)?;
        }
        let labels = self.workspace.sketch_annotations();
        let mut labels = labels.map_err(|cause| cause.to_string())?;
        labels.retain(|label| match label {
            SketchAnnotation::Dimension(label) => sketches.iter().any(|it| it.id.0 == label.sketch),
            _ => false,
        });
        Ok(labels)
    }

    fn show_hidden_sketch(&mut self, sketch: &GuiBrowserSketch) -> Result<(), String> {
        let document = self.active_document_number();
        let action = GuiShellAction::SetSketchVisibility {
            document: document.ok_or("Show Dimensions: expected an open document")?,
            sketch: sketch.id,
            visible: true,
        };
        if let Some(request) = self.sketch_visibility_request(&action) {
            self.request_reply(&request?)?;
        }
        Ok(())
    }

    /// Change the document, read the result, and give the document its state back.
    pub(super) fn in_trial<T>(
        &mut self,
        label: &str,
        change: impl FnOnce(&mut Self) -> Result<T, String>,
    ) -> Result<T, String> {
        let begin = TransactionBeginArgs {
            label: label.to_owned(),
        };
        self.request_reply(&WireRequest::new(METHOD_TRANSACTION_BEGIN, &begin)?)?;
        let outcome = change(self);
        self.request_reply(&WireRequest::without_arguments(METHOD_TRANSACTION_ABORT))?;
        outcome
    }

    /// Put the labels of the feature after the ones of the visible sketches. A change of the
    /// document can move them, and another document does not have them.
    pub(in crate::runtime) fn follow_feature_dimensions(&mut self) {
        let Some(shown) = &self.frame.feature_dimensions else {
            return;
        };
        let (feature, before, now) = (shown.feature, shown.state, self.document_state());
        if before != now {
            self.frame.feature_dimensions = None;
            self.refresh_sketch_annotations();
            if before.map(|it| it.0) == now.map(|it| it.0) {
                self.frame.feature_dimensions = self.read_feature_dimensions(feature).ok();
            }
        }
        self.append_feature_labels();
    }

    fn append_feature_labels(&mut self) {
        let shown = self.frame.feature_dimensions.iter();
        let labels = shown.flat_map(|shown| &shown.labels);
        let missing = labels.filter(|label| !self.frame.annotations.contains(label));
        let missing: Vec<_> = missing.cloned().collect();
        self.frame.annotations.extend(missing);
    }
}
