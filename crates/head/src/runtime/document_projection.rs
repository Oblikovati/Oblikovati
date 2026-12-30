// SPDX-License-Identifier: GPL-2.0-only
//! Projection of the active document into the GUI: browser tree, parameters, properties, units,
//! and history (#4308). Every value comes from the same wire methods that add-ins read; the bodies
//! come from the same rows, without the keys of their faces and edges.

pub(super) mod asset_choices;
pub(super) mod browser_rows;
pub(super) mod dimension_visibility;
mod drawing_sheets;
mod representations;
mod work_features;

use super::{DesktopRuntime, relationships::browser_row};
use oblikovati_api::{
    types::{SUB_TYPE_SHEET_METAL_PART, SketchSettings},
    wire::{
        BodyInfo, DocumentUnitsInfo, ListAppearancesResult, ListMaterialsResult,
        ListParametersResult, ListPropertiesResult, ListSketches3DResult, ListSketchesResult,
        METHOD_APPEARANCES_LIST, METHOD_ASSEMBLY_OCCURRENCES, METHOD_DOCUMENT_GET_SKETCH_SETTINGS,
        METHOD_DOCUMENTS_GET_UNITS, METHOD_DOCUMENTS_LIST_PROPERTIES, METHOD_MATERIALS_LIST,
        METHOD_MODEL_STATES_LIST, METHOD_PARAMETERS_LIST, METHOD_PART_DESIGN_VIEWS_LIST,
        METHOD_SKETCH_LIST, METHOD_SKETCH3_D_LIST, METHOD_TRANSACTION_HISTORY, ModelStatesResult,
        OccurrencesResult, ParameterInfo, PartDesignViewsResult, PropertyInfo, SketchInfo,
        SketchSettingsResult, TransactionHistory,
    },
};
use oblikovati_foundation::{DocumentId, DocumentKind, DocumentSketchId};
use oblikovati_gui::declarative::view_models::drawing::GuiDrawingDocument;
use oblikovati_gui::{
    GuiBrowserFeature, GuiBrowserKind, GuiBrowserOccurrence, GuiBrowserSketch, GuiCommandState,
    GuiComponentPattern, GuiModelBrowser, GuiOccurrencePath, GuiPatternElement,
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

    fn read_assembly_rows(
        &mut self,
        key: &ProjectionKey,
        browser: &mut GuiModelBrowser,
        components: &mut Vec<(String, GuiOccurrencePath)>,
        issues: &mut Vec<String>,
    ) {
        let placed: Option<OccurrencesResult> = self.query(METHOD_ASSEMBLY_OCCURRENCES, issues);
        *components = browser_rows::component_items(key, placed.as_ref());
        let relationships = self.read_relationships();
        browser.component_patterns = self.read_patterns(components);
        browser.occurrences = browser_rows::occurrences(key, placed, &relationships);
        self.populate_assembly_browser_facts(browser, relationships, issues);
    }

    fn populate_assembly_browser_facts(
        &mut self,
        browser: &mut GuiModelBrowser,
        relationships: Vec<browser_rows::Relationship>,
        issues: &mut Vec<String>,
    ) {
        let structures = self.workspace.component_structures();
        let documents = self.workspace.component_documents();
        browser_rows::show_facts(&mut browser.occurrences, structures, documents);
        self.populate_occurrence_ucs(&mut browser.occurrences);
        self.show_component_problems(&mut browser.occurrences);
        browser.assembly_relationships = relationships.into_iter().map(|(row, _)| row).collect();
        browser.features = self.read_work_features(issues);
        browser.sketches = self.read_sketch_rows(&[], issues);
        browser.assembly_features = self
            .assembly_feature_rows()
            .map_err(|e| issues.push(e))
            .unwrap_or_default();
    }

    /// The row keeps the problem, and the status bar tells a new one (#4428).
    fn show_component_problems(&mut self, rows: &mut [GuiBrowserOccurrence]) {
        let problems = self.workspace.component_problems();
        for (row, problem) in rows.iter_mut().zip(&problems) {
            row.error = Some(problem.clone()).filter(|text| !text.is_empty());
        }
        let first = problems.iter().position(|text| !text.is_empty());
        if let Some(index) = first
            && problems != self.frame.component_problems
        {
            self.status_message = format!("{}: {}", rows[index].name, problems[index]);
        }
        self.frame.component_problems = problems;
    }

    /// The components that have a constraint or a joint with this one.
    pub(super) fn related_components(&mut self, component: u64) -> Vec<u64> {
        let rows = self.read_relationships().into_iter();
        let pairs = rows.filter(|(_, sides)| sides.contains(&component));
        let mut related: Vec<u64> = pairs.flat_map(|(_, sides)| sides).collect();
        related.sort_unstable();
        related.dedup();
        related.retain(|other| *other != component);
        related
    }

    /// The constraints and the joints, each with the two components that it holds.
    fn read_relationships(&self) -> Vec<browser_rows::Relationship> {
        let records = self.workspace.relationship_records();
        records.iter().map(browser_row).collect()
    }

    /// Each component pattern with the places of its components in the list of the assembly.
    fn read_patterns(&self, comps: &[(String, GuiOccurrencePath)]) -> Vec<GuiComponentPattern> {
        self.workspace
            .pattern_records()
            .into_iter()
            .map(|r| {
                let elements = r
                    .elements
                    .iter()
                    .filter_map(|e| {
                        let meta = (e.index, e.suppressed, e.independent);
                        pattern_element(comps, &e.occurrences, meta)
                    })
                    .collect();
                gui_pattern(r.id, r.name, r.lost, elements)
            })
            .collect()
    }

    fn read_part_rows(&mut self, browser: &mut GuiModelBrowser, issues: &mut Vec<String>) {
        browser.sketches = self.read_sketch_rows(&browser.features, issues);
        let spatial: Option<ListSketches3DResult> = self.query(METHOD_SKETCH3_D_LIST, issues);
        let spatial = spatial.and_then(|r| r.sketches).unwrap_or_default();
        let spatial = browser_rows::spatial_sketches(spatial, &self.spatial_sketches());
        browser.sketches.extend(spatial);
        // The rows have no use for the entity keys of `body.list`, and a mesh has very many (#4410).
        let bodies = self.active_body_rows();
        let bodies = bodies.map_err(|issue| issues.push(issue)).ok();
        browser_rows::sort_bodies(browser, bodies.unwrap_or_default());
        browser.scans = self.scan_rows(issues);
        self.read_part_assets(browser, issues);
        self.read_representations(browser, issues);
        let study_rows = self
            .frame
            .analysis_study
            .browser_rows(self.frame.in_shape_generator);
        browser.features.extend(study_rows);
    }

    /// The 2D sketches of a part or of an assembly, with placed block-instance child rows.
    fn read_sketch_rows(
        &mut self,
        features: &[GuiBrowserFeature],
        issues: &mut Vec<String>,
    ) -> Vec<GuiBrowserSketch> {
        let sketches: Option<ListSketchesResult> = self.query(METHOD_SKETCH_LIST, issues);
        let sketches = sketches.and_then(|r| r.sketches).unwrap_or_default();
        let identity = |info: SketchInfo| {
            let id = DocumentSketchId(self.workspace.sketch_at_wire_index(info.index)?);
            Some((id, info, self.block_rows_for_sketch(id)))
        };
        let sketches = sketches.into_iter().filter_map(identity).collect();
        let mut rows = browser_rows::sketches(sketches, features);
        self.mark_hidden_dimensions(&mut rows);
        rows
    }

    fn block_rows_for_sketch(
        &self,
        id: DocumentSketchId,
    ) -> Vec<browser_rows::BlockInstanceChildEntry> {
        let Some(placed) = self
            .workspace
            .active_document()
            .and_then(|doc| doc.as_part())
            .and_then(|part| part.document().sketches().get(id).ok())
        else {
            return Vec::new();
        };
        let items = placed
            .block_instances()
            .iter()
            .map(|inst| (inst.id().0, inst.definition(), inst.ordinal()));
        browser_rows::block_instance_entries(id, items)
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

    /// Copy the projection into the state of this frame.
    pub(super) fn apply_document_projection(&self, commands: &mut GuiCommandState) {
        let projection = &self.frame.projection;
        commands.browser = projection.browser.clone();
        if let Some(browser) = commands.browser.as_mut() {
            self.apply_body_measurement(browser);
        }
        commands.document_units = projection.units.clone();
        commands.parameters = projection.parameters.clone();
        commands.document_properties = projection.properties.clone();
        commands.document_sketch_settings = projection.sketch_settings.clone();
        commands.document_generation = projection.key.as_ref().map(|key| key.generation);
        commands.extrude_available = self.is_active_part();
        commands.sketch_pattern_available = self.is_active_part();
        if let Some((id, drawing)) = commands.document.zip(projection.drawing.clone()) {
            commands.drawing_documents.insert(id, drawing);
        }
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

fn gui_pattern(
    id: u64,
    name: String,
    lost: String,
    elements: Vec<GuiPatternElement>,
) -> GuiComponentPattern {
    GuiComponentPattern {
        id,
        elements,
        name,
        lost,
    }
}

fn pattern_element(
    components: &[(String, GuiOccurrencePath)],
    occurrences: &[u64],
    (index, suppressed, independent): (usize, bool, bool),
) -> Option<GuiPatternElement> {
    Some(GuiPatternElement {
        index,
        occurrences: pattern_element_places(components, occurrences)?,
        suppressed,
        independent,
    })
}

fn pattern_element_places(
    components: &[(String, GuiOccurrencePath)],
    occurrences: &[u64],
) -> Option<Vec<usize>> {
    occurrences
        .iter()
        .map(|id| {
            let item = format!("occurrence/{id}");
            components.iter().position(|(own, _)| *own == item)
        })
        .collect()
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
