// SPDX-License-Identifier: GPL-2.0-only
//! Projection of the active document into the GUI: browser tree, parameters, properties, units,
//! and history (#4308). Every value comes from the same wire methods that add-ins read; the bodies
//! come from the same rows, without the keys of their faces and edges.

pub(super) mod asset_choices;
pub(super) mod browser_rows;
mod component_rows;
pub(super) mod dimension_visibility;
mod drawing_sheets;
pub(super) mod hidden_datums;
mod layers;
mod representations;
mod work_features;

use super::DesktopRuntime;
use oblikovati_api::{
    types::{SUB_TYPE_SHEET_METAL_PART, SketchSettings},
    wire::{
        BodyInfo, DocumentUnitsInfo, ListAppearancesResult, ListMaterialsResult,
        ListParametersResult, ListPropertiesResult, ListSketches3DResult, ListSketchesResult,
        METHOD_APPEARANCES_LIST, METHOD_DOCUMENT_GET_SKETCH_SETTINGS, METHOD_DOCUMENTS_GET_UNITS,
        METHOD_DOCUMENTS_LIST_PROPERTIES, METHOD_MATERIALS_LIST, METHOD_MODEL_SELECTION,
        METHOD_MODEL_STATES_LIST, METHOD_PARAMETERS_LIST, METHOD_PART_DESIGN_VIEWS_LIST,
        METHOD_SKETCH_LIST, METHOD_SKETCH3_D_LIST, METHOD_TRANSACTION_HISTORY, ModelStatesResult,
        ParameterInfo, PartDesignViewsResult, PropertyInfo, SketchInfo, SketchSettingsResult,
        TransactionHistory,
    },
};
use oblikovati_foundation::{DocumentId, DocumentKind, DocumentSketchId};
use oblikovati_gui::declarative::view_models::drawing::GuiDrawingDocument;
use oblikovati_gui::{
    GuiBrowserKind, GuiBrowserSketch, GuiCommandState, GuiModelBrowser, GuiOccurrencePath,
};
use oblikovati_workspace::{DocumentFiles, OpenDocument};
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
    drawing: Option<GuiDrawingDocument>,
}

/// The projection is read again when one of these values changes.
#[derive(Clone, Debug, PartialEq, Eq)]
struct ProjectionKey {
    document: DocumentId,
    generation: u64,
    name: String,
    wire_calls: u64,
    study_revision: u64,
    in_shape_generator: bool,
}

impl DocumentProjection {
    pub(super) fn components(&self) -> &[(String, GuiOccurrencePath)] {
        &self.components
    }

    pub(super) fn browser(&self) -> Option<&GuiModelBrowser> {
        self.browser.as_ref()
    }

    pub(super) fn drawing(&self) -> Option<&GuiDrawingDocument> {
        self.drawing.as_ref()
    }

    pub(super) fn browser_features(&self) -> &[oblikovati_gui::GuiBrowserFeature] {
        let browser = self.browser.as_ref();
        browser.map_or(&[], |browser| &browser.features)
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Read the active document again if it changed since the last frame.
    pub(super) fn refresh_document_projection(&mut self) {
        self.drop_hidden_dimensions();
        self.follow_document_state();
        self.refresh_construction_plane();
        self.follow_feature_dimensions();
    }

    fn follow_document_state(&mut self) {
        let key = self.current_projection_key();
        if self.frame.projection.key == key {
            return;
        }
        let mut issues = Vec::new();
        let mut projection = key.as_ref().map_or_else(DocumentProjection::default, |k| {
            self.read_projection(k, &mut issues)
        });
        projection.key = key;
        self.frame.projection = projection;
        let selected = self.query(METHOD_MODEL_SELECTION, &mut issues);
        self.follow_api_selection(selected.unwrap_or_default());
        self.refresh_component_properties();
        self.refresh_dimension_properties();
        self.follow_document_items();
        if let Some(issue) = issues.first() {
            self.status_message = format!("Model browser is not complete: {issue}");
        }
    }

    fn current_projection_key(&self) -> Option<ProjectionKey> {
        self.workspace
            .active_document()
            .map(|document| ProjectionKey {
                document: document.id(),
                generation: document.generation(),
                name: document.display_name().to_owned(),
                wire_calls: self.frame.wire_calls,
                study_revision: self.frame.analysis_study.revision,
                in_shape_generator: self.frame.in_shape_generator,
            })
    }

    fn read_projection(
        &mut self,
        key: &ProjectionKey,
        issues: &mut Vec<String>,
    ) -> DocumentProjection {
        let mut components = Vec::new();
        let browser = self.read_browser(key, &mut components, issues);
        DocumentProjection {
            key: None,
            browser,
            units: self.query(METHOD_DOCUMENTS_GET_UNITS, issues),
            parameters: self.read_parameters(issues),
            properties: self.read_properties(issues),
            sketch_settings: self.read_part_sketch_settings(issues),
            history: self.query(METHOD_TRANSACTION_HISTORY, issues),
            components,
            drawing: self.read_drawing(issues),
        }
    }

    fn read_parameters(
        &mut self,
        issues: &mut Vec<String>,
    ) -> Vec<oblikovati_api::wire::ParameterInfo> {
        self.query::<ListParametersResult>(METHOD_PARAMETERS_LIST, issues)
            .and_then(|r| r.parameters)
            .unwrap_or_default()
    }

    fn read_properties(
        &mut self,
        issues: &mut Vec<String>,
    ) -> Vec<oblikovati_api::wire::PropertyInfo> {
        self.query::<ListPropertiesResult>(METHOD_DOCUMENTS_LIST_PROPERTIES, issues)
            .and_then(|r| r.properties)
            .unwrap_or_default()
    }

    fn read_part_sketch_settings(&mut self, issues: &mut Vec<String>) -> Option<SketchSettings> {
        let reply: Option<SketchSettingsResult> = self
            .is_active_part()
            .then(|| self.query(METHOD_DOCUMENT_GET_SKETCH_SETTINGS, issues))
            .flatten();
        reply.map(|r| r.settings)
    }

    fn read_browser(
        &mut self,
        key: &ProjectionKey,
        components: &mut Vec<(String, GuiOccurrencePath)>,
        issues: &mut Vec<String>,
    ) -> Option<GuiModelBrowser> {
        let document = self.workspace.active_document()?;
        let kind = document.kind();
        let mut browser = self.base_model_browser(key, document);
        match kind {
            DocumentKind::Part => self.read_part_rows(&mut browser, issues),
            DocumentKind::Assembly => {
                self.read_assembly_rows(key, &mut browser, components, issues)
            }
            DocumentKind::Drawing | DocumentKind::Presentation => {}
        }
        self.read_hidden_datums(&mut browser);
        self.read_plane_settings(&mut browser);
        Some(browser)
    }

    fn base_model_browser(&self, key: &ProjectionKey, document: &OpenDocument) -> GuiModelBrowser {
        let kind = document.kind();
        GuiModelBrowser {
            name: key.name.clone(),
            edited_in: self.edited_levels(),
            kind: browser_kind(kind, is_sheet_metal(document)),
            document_guid: Some(document.guid()),
            has_origin: matches!(kind, DocumentKind::Part | DocumentKind::Assembly),
            path: document.path().map(|p| p.to_string_lossy().into_owned()),
            features: browser_rows::features(&self.frame.browser_rows),
            ..GuiModelBrowser::default()
        }
    }

    fn read_part_rows(&mut self, browser: &mut GuiModelBrowser, issues: &mut Vec<String>) {
        let consumers = self.sketch_consumers(&browser.features);
        browser.sketches = self.read_sketch_rows(&consumers, issues);
        self.read_block_rows(browser);
        self.read_image_rows(browser);
        self.read_pattern_rows(browser);
        self.read_equation_rows(browser);
        let spatial: Option<ListSketches3DResult> = self.query(METHOD_SKETCH3_D_LIST, issues);
        let spatial = spatial.and_then(|r| r.sketches).unwrap_or_default();
        let spatial = browser_rows::spatial_sketches(spatial, &self.spatial_sketches(), &consumers);
        browser.sketches.extend(spatial);
        self.read_face_curve_rows(browser);
        // The rows have no use for the entity keys of `body.list`, and a mesh has very many (#4410).
        let bodies = self.active_body_rows();
        let bodies = bodies.map_err(|issue| issues.push(issue)).ok();
        browser_rows::sort_bodies(browser, bodies.unwrap_or_default());
        self.read_part_extras(browser, issues);
    }

    /// The rows of a part that are not sketches, features or bodies.
    fn read_part_extras(&mut self, browser: &mut GuiModelBrowser, issues: &mut Vec<String>) {
        if let Err(issue) = self.nest_group_rows(browser) {
            issues.push(issue);
        }
        browser.scans = self.scan_rows(issues);
        match self.layer_rows(browser) {
            Ok(rows) => browser.layers = rows,
            Err(issue) => issues.push(issue),
        }
        self.read_part_assets(browser, issues);
        self.read_representations(browser, issues);
        let study_rows = self
            .frame
            .analysis_study
            .browser_rows(self.frame.in_shape_generator);
        browser.features.extend(study_rows);
    }

    /// The 2D sketches of a part or of an assembly.
    fn read_sketch_rows(
        &mut self,
        consumers: &browser_rows::SketchConsumers,
        issues: &mut Vec<String>,
    ) -> Vec<GuiBrowserSketch> {
        let sketches: Option<ListSketchesResult> = self.query(METHOD_SKETCH_LIST, issues);
        let sketches = sketches.and_then(|r| r.sketches).unwrap_or_default();
        let identity = |info: SketchInfo| {
            let id = DocumentSketchId(self.workspace.sketch_at_wire_index(info.index)?);
            Some((id, info))
        };
        let sketches = sketches.into_iter().filter_map(identity).collect();
        let mut rows = browser_rows::sketches(sketches, consumers);
        self.mark_hidden_dimensions(&mut rows);
        rows
    }

    /// The bodies of the active part, in the order of `body.list`.
    pub(super) fn active_body_rows(&mut self) -> Result<Vec<BodyInfo>, String> {
        let document = self.workspace.active_document_id();
        let document = document.ok_or("body rows: expected an active part")?;
        let rows = self.workspace.part_body_rows(document);
        rows.map_err(|cause| format!("body rows: {cause}"))
    }

    fn read_representations(&mut self, browser: &mut GuiModelBrowser, issues: &mut Vec<String>) {
        let states: Option<ModelStatesResult> = self.query(METHOD_MODEL_STATES_LIST, issues);
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        browser.model_states = states.zip(part).and_then(|(states, part)| {
            let changes = part.document().model_states().suppression_table();
            representations::model_states(states, changes)
        });
        browser.ipart_members = part
            .map(|part| part.document().ipart_members())
            .unwrap_or_default();
        let views: Option<PartDesignViewsResult> =
            self.query(METHOD_PART_DESIGN_VIEWS_LIST, issues);
        browser.part_design_views = views
            .and_then(|reply| reply.views)
            .map(representations::design_views);
    }

    fn read_part_assets(&mut self, browser: &mut GuiModelBrowser, issues: &mut Vec<String>) {
        let materials: Option<ListMaterialsResult> = self.query(METHOD_MATERIALS_LIST, issues);
        let materials = materials.and_then(|r| r.materials).unwrap_or_default();
        let looks: Option<ListAppearancesResult> = self.query(METHOD_APPEARANCES_LIST, issues);
        let looks = looks.and_then(|r| r.appearances).unwrap_or_default();
        let swatches = asset_choices::swatches(&looks);
        browser.materials = asset_choices::materials(materials, &swatches, &self.workspace);
        browser.appearances = asset_choices::appearances(looks, &swatches, &self.workspace);
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        if let Some(part) = part {
            let assigned = &part.document().assets().assignments;
            browser.part_material = assigned.part_material_id().map(str::to_owned);
            browser.part_appearance = assigned.part_appearance_id().map(str::to_owned);
            let bodies = assigned.body_appearances();
            let bodies = bodies.map(|(body, id)| (body.reference_key(), id));
            asset_choices::show_body_appearances(browser, bodies);
        }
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

    /// The sketch settings of the active document now, also before the next frame.
    pub(super) fn read_active_sketch_settings(&mut self) -> Result<Option<SketchSettings>, String> {
        let mut issues = Vec::new();
        let settings = self.read_part_sketch_settings(&mut issues);
        match issues.pop() {
            Some(issue) => Err(issue),
            None => Ok(settings),
        }
    }

    /// The units of the active document, as the last frame showed them.
    pub(super) fn active_document_units(&self) -> Option<DocumentUnitsInfo> {
        self.frame.projection.units.clone()
    }

    /// Copy the projection into the state of this frame.
    pub(super) fn apply_document_projection(&self, commands: &mut GuiCommandState) {
        let projection = &self.frame.projection;
        commands.browser = self.browser_of_frame();
        commands.document_units = projection.units.clone();
        commands.parameters = projection.parameters.clone();
        commands.document_properties = projection.properties.clone();
        commands.document_sketch_settings = projection.sketch_settings.clone();
        commands.document_generation = projection.key.as_ref().map(|key| key.generation);
        commands.extrude_available = self.is_active_part();
        commands.sketch_pattern_available = self.is_active_part();
        commands.last_circle_tool = self.frame.sketch_input.circle_tool;
        if let Some((id, drawing)) = commands.document.zip(projection.drawing.clone()) {
            commands.drawing_documents.insert(id, drawing);
        }
        if let Some(history) = &projection.history {
            apply_history(commands, history);
        }
    }

    /// The browser rows, with the measured bodies and the selection of this frame.
    fn browser_of_frame(&self) -> Option<GuiModelBrowser> {
        let mut browser = self.frame.projection.browser.clone()?;
        self.apply_body_measurement(&mut browser);
        browser.selected_block_instances = self.selected_block_rows();
        self.mark_found_row(&mut browser);
        Some(browser)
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

fn is_sheet_metal(document: &OpenDocument) -> bool {
    document.metadata().sub_type == SUB_TYPE_SHEET_METAL_PART.0
}

fn browser_kind(kind: DocumentKind, sheet_metal: bool) -> GuiBrowserKind {
    match kind {
        DocumentKind::Part if sheet_metal => GuiBrowserKind::SheetMetal,
        DocumentKind::Part => GuiBrowserKind::Part,
        DocumentKind::Assembly => GuiBrowserKind::Assembly,
        DocumentKind::Drawing => GuiBrowserKind::Drawing,
        DocumentKind::Presentation => GuiBrowserKind::Presentation,
    }
}
