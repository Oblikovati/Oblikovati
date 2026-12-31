// SPDX-License-Identifier: GPL-2.0-only

//! Access of the host to the 2D sketch session of one document.

use super::*;

impl SketchWireSession {
    /// The saved identity of the sketch that the user edits.
    ///
    /// # Example
    /// ```
    /// assert_eq!(oblikovati_sketch::SketchWireSession::default().edited_sketch(), None);
    /// ```
    pub fn edited_sketch(&self) -> Option<u64> {
        self.editing_sketch
    }

    /// The format that new sketch geometry gets.
    ///
    /// # Example
    /// ```
    /// let session = oblikovati_sketch::SketchWireSession::default();
    /// assert!(!session.format_modes().construction);
    /// ```
    pub fn format_modes(&self) -> &SketchFormatModes {
        &self.format_modes
    }

    /// The line type, the weight, and the color that the next drawn curves get.
    ///
    /// # Example
    /// ```
    /// let session = oblikovati_sketch::SketchWireSession::default();
    /// assert_eq!(session.curve_format().line_weight, 0.0);
    /// ```
    pub fn curve_format(&self) -> &SketchEntityFormat {
        &self.curve_format
    }

    /// Set the format of the next drawn curves.
    ///
    /// # Example
    /// ```
    /// use oblikovati_api::types::SketchEntityFormat;
    /// let mut session = oblikovati_sketch::SketchWireSession::default();
    /// let thick = SketchEntityFormat { line_weight: 0.61, ..Default::default() };
    /// session.set_curve_format(thick);
    /// assert_eq!(session.curve_format().line_weight, 0.61);
    /// ```
    pub fn set_curve_format(&mut self, format: SketchEntityFormat) {
        self.curve_format = format;
    }

    /// The name and the description of each line type in the text of a `.lin` file.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::SketchWireSession;
    /// let listed = SketchWireSession::line_types_in("*BORDER,Border __ .\nA,.5,-.25,0,-.25");
    /// assert_eq!(listed, [("BORDER".to_owned(), "Border __ .".to_owned())]);
    /// ```
    pub fn line_types_in(content: &str) -> Vec<(String, String)> {
        super::line_types::headers(content)
    }

    /// The sketch settings after the last request.
    ///
    /// # Example
    /// ```
    /// let session = oblikovati_sketch::SketchWireSession::default();
    /// assert!(session.settings().infer_constraints);
    /// ```
    pub fn settings(&self) -> &SketchSettings {
        &self.settings
    }

    /// Give the sketch settings of the document to the next request.
    ///
    /// # Example
    /// ```
    /// let mut session = oblikovati_sketch::SketchWireSession::default();
    /// let mut settings = session.settings().clone();
    /// settings.infer_constraints = false;
    /// session.set_settings(settings);
    /// assert!(!session.settings().infer_constraints);
    /// ```
    pub fn set_settings(&mut self, settings: SketchSettings) {
        self.settings = settings;
    }

    /// The geometry that inference may use in `sketch`; `None` means the lines of the current command.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::SketchWireSession;
    /// assert!(SketchWireSession::default().inference_scope(1).is_none());
    /// ```
    pub fn inference_scope(&self, sketch: u64) -> Option<&(SketchInferenceScope, Vec<u64>)> {
        self.inference_scopes.get(&sketch)
    }

    /// Set the geometry that inference may use in `sketch`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_api::types::INFERENCE_SCOPE_ALL_GEOMETRY;
    /// use oblikovati_sketch::SketchWireSession;
    /// let mut session = SketchWireSession::default();
    /// session.set_inference_scope(1, INFERENCE_SCOPE_ALL_GEOMETRY, Vec::new());
    /// assert_eq!(session.inference_scope(1).map(|(s, _)| s), Some(&INFERENCE_SCOPE_ALL_GEOMETRY));
    /// ```
    pub fn set_inference_scope(
        &mut self,
        sketch: u64,
        scope: SketchInferenceScope,
        entities: Vec<u64>,
    ) {
        self.inference_scopes.insert(sketch, (scope, entities));
    }

    /// Load host parameter collection and downstream feature dependents before wire dispatch.
    ///
    /// # Example
    /// ```no_run
    /// let mut session = oblikovati_sketch::SketchWireSession::default();
    /// let units = oblikovati_foundation::UnitsOfMeasure::default();
    /// session.set_host_state(oblikovati_parameters::ParameterCollection::new(units), Default::default());
    /// ```
    pub fn set_host_state(
        &mut self,
        parameters: ParameterCollection<u64>,
        feature_dependents: BTreeMap<u64, Vec<SketchDependent>>,
    ) {
        self.transient.host_parameters = Some(parameters);
        self.transient.host_feature_dependents = feature_dependents;
        self.transient.pending_expression_updates.clear();
        self.transient.pending_added_parameters.clear();
    }

    /// Drain parameter expression updates produced by `sketch.driveDimension`.
    ///
    /// # Example
    /// ```no_run
    /// let mut session = oblikovati_sketch::SketchWireSession::default();
    /// assert!(session.take_updated_expressions().is_empty());
    /// ```
    pub fn take_updated_expressions(&mut self) -> Vec<(u64, String)> {
        std::mem::take(&mut self.transient.pending_expression_updates)
    }

    /// Drain model parameters created by `sketch.autoDimension`.
    ///
    /// # Example
    /// ```no_run
    /// let mut session = oblikovati_sketch::SketchWireSession::default();
    /// assert!(session.take_added_parameters().is_empty());
    /// ```
    pub fn take_added_parameters(&mut self) -> Vec<(u64, String, String, Dimension)> {
        std::mem::take(&mut self.transient.pending_added_parameters)
    }

    /// Supply pre-resolved 3D B-Rep edge/face polylines for `sketch.project`.
    ///
    /// # Example
    /// ```no_run
    /// let mut session = oblikovati_sketch::SketchWireSession::default();
    /// session.set_host_brep_polylines(std::collections::BTreeMap::new());
    /// ```
    pub fn set_host_brep_polylines(&mut self, polylines: BTreeMap<String, Vec<Vec<[f64; 3]>>>) {
        self.transient.host_brep_polylines = polylines;
    }

    /// Supply the current planes of the planar sketches by sketch identity, for a projection.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_sketch::{SketchPlane, SketchWireSession};
    /// let mut session = SketchWireSession::default();
    /// session.set_host_planes([(1, SketchPlane::xz())].into());
    /// ```
    pub fn set_host_planes(&mut self, planes: BTreeMap<u64, SketchPlane>) {
        self.transient.host_planes = planes;
    }

    /// Supply the exact outline for `sketch.projectSilhouette` in sketch coordinates, or the
    /// reason why the part has none. The next request takes it.
    ///
    /// # Example
    /// ```
    /// let mut session = oblikovati_sketch::SketchWireSession::default();
    /// session.set_host_silhouette(Err("faceRef \"x\": expected a face of this part".into()));
    /// ```
    pub fn set_host_silhouette(&mut self, outline: Result<Vec<PlanarCurve>, String>) {
        self.transient.host_silhouette = Some(outline);
    }
}
