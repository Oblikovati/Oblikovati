// SPDX-License-Identifier: GPL-2.0-only
//! Projection of the active document into the GUI: browser tree, parameters, properties, units,
//! and history (#4308). Every value comes from the same wire methods that add-ins read.

mod browser_rows;

use super::DesktopRuntime;
use oblikovati_api::{
    types::SketchSettings,
    wire::{
        BodyListResult, DocumentUnitsInfo, ListParametersResult, ListPropertiesResult,
        ListSketchesResult, METHOD_ASSEMBLY_OCCURRENCES, METHOD_BODY_LIST,
        METHOD_DOCUMENT_GET_SKETCH_SETTINGS, METHOD_DOCUMENTS_GET_UNITS,
        METHOD_DOCUMENTS_LIST_PROPERTIES, METHOD_PARAMETERS_LIST, METHOD_SKETCH_LIST,
        METHOD_TRANSACTION_HISTORY, OccurrencesResult, ParameterInfo, PropertyInfo,
        SketchSettingsResult, TransactionHistory,
    },
};
use oblikovati_foundation::{DocumentId, DocumentKind};
use oblikovati_gui::{GuiBrowserKind, GuiCommandState, GuiModelBrowser, GuiOccurrencePath};
use oblikovati_workspace::DocumentFiles;
use serde::de::DeserializeOwned;

/// State of one document at one revision of the workspace.
#[derive(Default)]
pub(super) struct DocumentProjection {
    key: Option<ProjectionKey>,
    browser: Option<GuiModelBrowser>,
    units: Option<DocumentUnitsInfo>,
    parameters: Vec<ParameterInfo>,
    properties: Vec<PropertyInfo>,
    sketch_settings: Option<SketchSettings>,
    history: Option<TransactionHistory>,
    /// Each component as a selected item, with its row in the browser.
    components: Vec<(String, GuiOccurrencePath)>,
}

/// The projection is read again when one of these values changes.
#[derive(Clone, Debug, PartialEq, Eq)]
struct ProjectionKey {
    document: DocumentId,
    generation: u64,
    name: String,
    wire_calls: u64,
}

impl DocumentProjection {
    pub(super) fn components(&self) -> &[(String, GuiOccurrencePath)] {
        &self.components
    }

    pub(super) fn browser_features(&self) -> &[oblikovati_gui::GuiBrowserFeature] {
        let browser = self.browser.as_ref();
        browser.map_or(&[], |browser| &browser.features)
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Read the active document again if it changed since the last frame.
    pub(super) fn refresh_document_projection(&mut self) {
        let key = self
            .workspace
            .active_document()
            .map(|document| ProjectionKey {
                document: document.id(),
                generation: document.generation(),
                name: document.display_name().to_owned(),
                wire_calls: self.frame.wire_calls,
            });
        if self.frame.projection.key == key {
            return;
        }
        let mut issues = Vec::new();
        let mut projection = key
            .as_ref()
            .map_or_else(DocumentProjection::default, |key| {
                self.read_projection(key, &mut issues)
            });
        projection.key = key;
        self.frame.projection = projection;
        if let Some(issue) = issues.first() {
            self.status_message = format!("Model browser is not complete: {issue}");
        }
    }

    fn read_projection(
        &mut self,
        key: &ProjectionKey,
        issues: &mut Vec<String>,
    ) -> DocumentProjection {
        let units = self.query(METHOD_DOCUMENTS_GET_UNITS, issues);
        let parameters: Option<ListParametersResult> = self.query(METHOD_PARAMETERS_LIST, issues);
        let properties: Option<ListPropertiesResult> =
            self.query(METHOD_DOCUMENTS_LIST_PROPERTIES, issues);
        let sketch_settings: Option<SketchSettingsResult> = self
            .is_active_part()
            .then(|| self.query(METHOD_DOCUMENT_GET_SKETCH_SETTINGS, issues))
            .flatten();
        let mut components = Vec::new();
        DocumentProjection {
            key: None,
            browser: self.read_browser(key, &mut components, issues),
            units,
            parameters: parameters.and_then(|r| r.parameters).unwrap_or_default(),
            properties: properties.and_then(|r| r.properties).unwrap_or_default(),
            sketch_settings: sketch_settings.map(|reply| reply.settings),
            history: self.query(METHOD_TRANSACTION_HISTORY, issues),
            components,
        }
    }

    fn read_browser(
        &mut self,
        key: &ProjectionKey,
        components: &mut Vec<(String, GuiOccurrencePath)>,
        issues: &mut Vec<String>,
    ) -> Option<GuiModelBrowser> {
        let document = self.workspace.active_document()?;
        let kind = document.kind();
        let mut browser = GuiModelBrowser {
            name: key.name.clone(),
            kind: browser_kind(kind),
            document_guid: Some(document.guid()),
            has_origin: matches!(kind, DocumentKind::Part | DocumentKind::Assembly),
            path: document
                .path()
                .map(|path| path.to_string_lossy().into_owned()),
            features: browser_rows::features(&self.frame.browser_rows),
            ..GuiModelBrowser::default()
        };
        match kind {
            DocumentKind::Part => self.read_part_rows(&mut browser, issues),
            DocumentKind::Assembly => {
                let placed: Option<OccurrencesResult> =
                    self.query(METHOD_ASSEMBLY_OCCURRENCES, issues);
                *components = browser_rows::component_items(key, placed.as_ref());
                browser.occurrences = browser_rows::occurrences(key, placed);
                browser.features.clear();
            }
            DocumentKind::Drawing | DocumentKind::Presentation => {}
        }
        Some(browser)
    }

    fn read_part_rows(&mut self, browser: &mut GuiModelBrowser, issues: &mut Vec<String>) {
        let sketches: Option<ListSketchesResult> = self.query(METHOD_SKETCH_LIST, issues);
        let sketches = sketches.and_then(|r| r.sketches).unwrap_or_default();
        browser.sketches = browser_rows::sketches(sketches, &browser.features);
        let bodies: Option<BodyListResult> = self.query(METHOD_BODY_LIST, issues);
        let bodies = bodies.and_then(|r| r.bodies).unwrap_or_default();
        browser_rows::sort_bodies(browser, bodies);
    }

    /// Read-only wire query; a failure is reported in `issues`, never hidden.
    fn query<T: DeserializeOwned>(&mut self, method: &str, issues: &mut Vec<String>) -> Option<T> {
        let mut no_capture = || Err(format!("{method}: a state query takes no picture"));
        let answer = self
            .call_display_host_checked(method, b"{}", &mut no_capture)
            .map_err(|cause| cause.0)
            .and_then(|reply| {
                serde_json::from_slice(&reply)
                    .map_err(|cause| format!("{method} reply: expected its API result: {cause}"))
            });
        answer.map_err(|issue| issues.push(issue)).ok()
    }

    /// The sketch settings of the active document, as the last frame showed them.
    pub(super) fn active_sketch_settings(&self) -> Option<SketchSettings> {
        self.frame.projection.sketch_settings.clone()
    }

    /// Copy the projection into the state of this frame.
    pub(super) fn apply_document_projection(&self, commands: &mut GuiCommandState) {
        let projection = &self.frame.projection;
        commands.browser = projection.browser.clone();
        commands.document_units = projection.units.clone();
        commands.parameters = projection.parameters.clone();
        commands.document_properties = projection.properties.clone();
        commands.document_sketch_settings = projection.sketch_settings.clone();
        commands.document_generation = projection.key.as_ref().map(|key| key.generation);
        commands.extrude_available = self.is_active_part();
        commands.sketch_pattern_available = self.is_active_part();
        if let Some(history) = &projection.history {
            apply_history(commands, history);
        }
    }

    pub(super) fn is_active_part(&self) -> bool {
        self.is_active_kind(DocumentKind::Part)
    }

    pub(super) fn is_active_kind(&self, kind: DocumentKind) -> bool {
        let document = self.workspace.active_document();
        document.is_some_and(|document| document.kind() == kind)
    }
}

fn apply_history(commands: &mut GuiCommandState, history: &TransactionHistory) {
    let entries = history.entries.as_deref().unwrap_or_default();
    let done = usize::try_from(history.position).unwrap_or(0);
    let done = done.min(entries.len());
    commands.undo_labels = entries[..done].iter().map(|e| e.label.clone()).collect();
    commands.undo_label = commands.undo_labels.last().cloned();
    commands.redo_label = entries.get(done).map(|entry| entry.label.clone());
    commands.histories = vec![history.clone()];
}

fn browser_kind(kind: DocumentKind) -> GuiBrowserKind {
    match kind {
        DocumentKind::Part => GuiBrowserKind::Part,
        DocumentKind::Assembly => GuiBrowserKind::Assembly,
        DocumentKind::Drawing => GuiBrowserKind::Drawing,
        DocumentKind::Presentation => GuiBrowserKind::Presentation,
    }
}
