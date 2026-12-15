// SPDX-License-Identifier: GPL-2.0-only
//! Projects live `Workspace` state into the canonical `GuiCommandState` consumed by
//! `GuiFrameEngine::frame(&GuiFrameRequest)` across all 15 UI Capability Domains (`#4326`).

use super::DesktopRuntime;
use oblikovati_api::{
    client::Caller,
    types::{
        DOCUMENT_ASSEMBLY, DOCUMENT_DRAWING, DOCUMENT_PART, DOCUMENT_PRESENTATION, DocumentType,
    },
    wire::*,
};
use oblikovati_foundation::{DatumFeatureId, DocumentKind, DocumentSketchId};
use oblikovati_gui::{
    GuiAuthoringContext, GuiBrowserBody, GuiBrowserFeature, GuiBrowserKind, GuiBrowserSketch,
    GuiColorSchemeState, GuiCommandState, GuiDocumentStorage, GuiModelBrowser, GuiSketchLineStyle,
    GuiThemeState, GuiWindowChrome,
    declarative::view_models::drawing::{GuiDrawingDocument, GuiDrawingSheetRecipe},
};
use oblikovati_workspace::{DocumentFiles, OpenDocument, WorkspaceHost};
use serde::de::DeserializeOwned;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Build a complete [`GuiCommandState`] snapshot from the active [`Workspace`].
    pub(super) fn build_command_state(&mut self) -> GuiCommandState {
        let mut state = GuiCommandState {
            window_chrome: self.window_chrome,
            window_maximized: self.window_maximized,
            ..GuiCommandState::default()
        };
        let active_id = self.workspace.active_document_id();
        state.document = active_id.map(|id| id.raw());
        state.theme = Some(GuiThemeState::from_library(&self.theme_library));
        if let Ok(cs) = GuiColorSchemeState::from_registry_and_theme(
            &self.workspace.preferences().color_schemes,
            Some(self.theme_library.active().palette()),
        ) {
            state.color_scheme = Some(cs);
        }
        state.keymap = Some(self.workspace.preferences().keymap.clone());
        state.marking_menus = Some(self.workspace.preferences().marking_menus.clone());

        self.populate_documents(&mut state);
        if let Some(doc_id) = active_id.filter(|_| !self.show_home) {
            self.populate_active_document(doc_id, &mut state);
        } else {
            state.document = None;
            state.authoring = GuiAuthoringContext::NoDocument;
        }
        state
    }

    fn populate_documents(&self, state: &mut GuiCommandState) {
        let active_id = self.workspace.active_document_id();
        for (&id, doc) in self.workspace.documents() {
            state.documents.push(DocumentInfo {
                id: id.raw(),
                type_: api_doc_type_str(doc.kind()).to_owned(),
                name: doc.display_name().to_owned(),
                dirty: doc.is_dirty(),
                active: Some(id) == active_id,
                ..DocumentInfo::default()
            });
            state.document_storage.insert(
                id.raw(),
                GuiDocumentStorage {
                    path: doc.path().map(|p| p.to_string_lossy().into_owned()),
                    unsaved_edits: doc.is_dirty(),
                },
            );
            if doc.kind() == DocumentKind::Drawing {
                state
                    .drawing_documents
                    .insert(id.raw(), project_drawing_doc(doc));
            }
        }
    }

    fn populate_active_document(
        &mut self,
        doc_id: oblikovati_foundation::DocumentId,
        state: &mut GuiCommandState,
    ) {
        let Some(doc) = self.workspace.documents().get(&doc_id) else {
            return;
        };
        let kind = doc.kind();
        let name = doc.display_name().to_owned();
        let guid = doc.guid();
        state.document_type = Some(api_document_type(kind));
        state.transaction_open = doc.in_transaction();
        if doc.can_undo() {
            state.undo_label = Some("Edit".into());
        }
        if doc.can_redo() {
            state.redo_label = Some("Edit".into());
        }

        if let Some(units) = self.wire_query::<DocumentUnitsInfo>(METHOD_DOCUMENTS_GET_UNITS, b"{}")
        {
            state.document_units = Some(units);
        }
        if let Some(params) = self.wire_query::<ListParametersResult>(METHOD_PARAMETERS_LIST, b"{}")
        {
            state.parameters = params.parameters.unwrap_or_default();
        }
        if let Some(props) =
            self.wire_query::<ListPropertiesResult>(METHOD_DOCUMENTS_LIST_PROPERTIES, b"{}")
        {
            state.document_properties = props.properties.unwrap_or_default();
        }

        match kind {
            DocumentKind::Part => self.populate_part_state(name, guid, state),
            DocumentKind::Assembly => self.populate_assembly_state(name, guid, state),
            DocumentKind::Drawing => {
                state.authoring = GuiAuthoringContext::OtherDocument;
                state.browser = Some(GuiModelBrowser {
                    name,
                    kind: GuiBrowserKind::Drawing,
                    document_guid: Some(guid),
                    ..GuiModelBrowser::default()
                });
            }
            DocumentKind::Presentation => {
                state.authoring = GuiAuthoringContext::OtherDocument;
                state.browser = Some(GuiModelBrowser {
                    name,
                    kind: GuiBrowserKind::Presentation,
                    document_guid: Some(guid),
                    ..GuiModelBrowser::default()
                });
            }
        }
    }

    fn populate_part_state(
        &mut self,
        name: String,
        guid: oblikovati_foundation::DocumentGuid,
        state: &mut GuiCommandState,
    ) {
        state.extrude_available = true;
        state.sketch_pattern_available = true;
        let sketches = self
            .wire_query::<ListSketchesResult>(METHOD_SKETCH_LIST, b"{}")
            .and_then(|r| r.sketches)
            .unwrap_or_default();
        let browser_sketches: Vec<GuiBrowserSketch> = sketches
            .iter()
            .enumerate()
            .map(|(i, info)| GuiBrowserSketch {
                id: DocumentSketchId((i as u64) + 1),
                name: info.name.clone(),
                visible: info.visible,
                consumed_by: None,
                line_style: GuiSketchLineStyle::default(),
                dimensions_shown: true,
                inspection: Ok(info.clone()),
            })
            .collect();
        let editing_sketch = sketches
            .iter()
            .enumerate()
            .find(|(_, s)| s.editing)
            .map(|(i, _)| DocumentSketchId((i as u64) + 1))
            .or_else(|| {
                self.active_sketch
                    .and_then(|_| browser_sketches.last().map(|s| s.id))
            });
        state.active_sketch = editing_sketch;
        state.authoring = if editing_sketch.is_some() {
            GuiAuthoringContext::Sketch
        } else {
            GuiAuthoringContext::Part
        };
        if let Some(settings) = self.wire_query::<oblikovati_api::types::SketchSettings>(
            METHOD_DOCUMENT_GET_SKETCH_SETTINGS,
            b"{}",
        ) {
            state.document_sketch_settings = Some(settings);
        }

        let browser_features: Vec<GuiBrowserFeature> = self
            .browser_rows
            .iter()
            .map(|row| GuiBrowserFeature {
                id: DatumFeatureId(row.id.raw()),
                name: row.name.clone(),
                suppressed: row.suppressed,
                extended: None,
                kind: leak_feature_kind(&row.kind),
                perf_summary: None,
            })
            .collect();

        let bodies: Vec<GuiBrowserBody> = self
            .wire_query::<BodyListResult>(METHOD_BODY_LIST, b"{}")
            .and_then(|r| r.bodies)
            .unwrap_or_default()
            .into_iter()
            .map(|b| GuiBrowserBody {
                name: b.name,
                feature: DatumFeatureId(b.index.max(0) as u64 + 1),
                key: b.key,
                index: b.index,
                visible: b.visible,
                faces: b.faces.max(0) as usize,
                appearance: String::new(),
                physical: None,
            })
            .collect();

        state.browser = Some(GuiModelBrowser {
            name,
            kind: GuiBrowserKind::Part,
            document_guid: Some(guid),
            has_origin: true,
            sketches: browser_sketches,
            features: browser_features,
            bodies,
            ..GuiModelBrowser::default()
        });
    }

    fn populate_assembly_state(
        &mut self,
        name: String,
        guid: oblikovati_foundation::DocumentGuid,
        state: &mut GuiCommandState,
    ) {
        state.authoring = GuiAuthoringContext::OtherDocument;
        state.browser = Some(GuiModelBrowser {
            name,
            kind: GuiBrowserKind::Assembly,
            document_guid: Some(guid),
            has_origin: true,
            ..GuiModelBrowser::default()
        });
    }

    /// Execute a read-only wire query against [`WorkspaceHost`] and decode its JSON reply.
    pub(super) fn wire_query<T: DeserializeOwned>(
        &mut self,
        method: &str,
        req: &[u8],
    ) -> Option<T> {
        let host = WorkspaceHost::new(&mut self.workspace, &mut self.guids, &self.version);
        let bytes = host.call(method, req).ok()?;
        serde_json::from_slice(&bytes).ok()
    }
}

fn api_document_type(kind: DocumentKind) -> DocumentType {
    match kind {
        DocumentKind::Part => DOCUMENT_PART,
        DocumentKind::Assembly => DOCUMENT_ASSEMBLY,
        DocumentKind::Drawing => DOCUMENT_DRAWING,
        DocumentKind::Presentation => DOCUMENT_PRESENTATION,
    }
}

fn api_doc_type_str(kind: DocumentKind) -> &'static str {
    match kind {
        DocumentKind::Part => "part",
        DocumentKind::Assembly => "assembly",
        DocumentKind::Drawing => "drawing",
        DocumentKind::Presentation => "presentation",
    }
}

fn project_drawing_doc(doc: &OpenDocument) -> GuiDrawingDocument {
    let Some(session) = doc.as_drawing() else {
        return GuiDrawingDocument::new();
    };
    let drw = session.document();
    let sheets: Vec<GuiDrawingSheetRecipe> = drw
        .sheets()
        .iter()
        .map(|s| GuiDrawingSheetRecipe::a3_landscape(&s.name))
        .collect();
    GuiDrawingDocument {
        model_reference: drw.model_reference().to_owned(),
        sheets: if sheets.is_empty() {
            vec![GuiDrawingSheetRecipe::a3_landscape("Sheet:1")]
        } else {
            sheets
        },
        active_sheet: drw.active_sheet(),
        ..GuiDrawingDocument::new()
    }
}

fn leak_feature_kind(kind: &str) -> &'static str {
    match kind.to_ascii_lowercase().as_str() {
        "extrude" | "extrusion" => "Extrusion",
        "revolve" | "revolution" => "Revolution",
        "fillet" => "Fillet",
        "chamfer" => "Chamfer",
        "hole" => "Hole",
        "shell" => "Shell",
        "sweep" => "Sweep",
        "loft" => "Loft",
        "mirror" => "Mirror",
        "pattern" | "rectangularpattern" | "circularpattern" => "Pattern",
        "workplane" => "WorkPlane",
        "workaxis" => "WorkAxis",
        "workpoint" => "WorkPoint",
        _ => "Feature",
    }
}

/// Default `GuiWindowChrome` for native desktop windows.
pub(super) fn desktop_window_chrome() -> GuiWindowChrome {
    GuiWindowChrome::Application
}
