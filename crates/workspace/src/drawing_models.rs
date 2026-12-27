// SPDX-License-Identifier: GPL-2.0-only
//! The models of a drawing: which documents it needs, and their results as they are now (#4434).

use crate::{
    OpenDocument, WorkspaceError, host::evaluated_source_part, workspace_state::WorkspaceState,
};
use oblikovati_assembly::EvaluatedAssembly;
use oblikovati_drawing::{DrawingDocument, DrawingModel, DrawingModels, ProjectedDrawingView};
use oblikovati_foundation::DocumentId;
use oblikovati_part::EvaluatedPart;
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
    sync::Arc,
};

/// The result of a model. It stays valid while the workspace changes.
enum Snapshot {
    Part(Arc<EvaluatedPart>),
    Assembly(Arc<EvaluatedAssembly>),
}

impl Snapshot {
    fn model(&self) -> DrawingModel<'_> {
        match self {
            Self::Part(part) => DrawingModel::Part(part),
            Self::Assembly(assembly) => DrawingModel::Assembly(assembly),
        }
    }

    fn generation(&self) -> u64 {
        match self {
            Self::Part(part) => part.generation(),
            Self::Assembly(assembly) => assembly.generation(),
        }
    }
}

/// The models of a drawing that are open.
#[derive(Default)]
pub(crate) struct OpenModels {
    own: Option<Snapshot>,
    named: Vec<(String, Snapshot)>,
}

impl OpenModels {
    pub(crate) fn models(&self) -> DrawingModels<'_> {
        let mut models = DrawingModels::new(self.own.as_ref().map(Snapshot::model));
        for (name, snapshot) in &self.named {
            models.add(name.as_str(), snapshot.model());
        }
        models
    }

    /// The version of the own model; a drawing without an open model has zero.
    pub(crate) fn own_generation(&self) -> u64 {
        self.own.as_ref().map_or(0, Snapshot::generation)
    }
}

/// The names of all the models that the drawing shows, its own model first.
pub(crate) fn model_references(drawing: &DrawingDocument) -> Vec<String> {
    let own = drawing.model_reference().trim();
    let mut found = Vec::from_iter((!own.is_empty()).then(|| own.to_owned()));
    found.extend(
        named_by_views(drawing)
            .into_iter()
            .filter(|name| name != own),
    );
    found
}

fn named_by_views(drawing: &DrawingDocument) -> BTreeSet<String> {
    let views = drawing.sheets().iter().flat_map(|sheet| &sheet.views);
    let names = views.flat_map(|view| [&view.model_reference, &view.source_model]);
    let names = names.flatten().filter(|name| !name.trim().is_empty());
    names.cloned().collect()
}

impl WorkspaceState {
    /// Evaluate the open models of `drawing`, which is the document `id` or a changed copy of it.
    pub(crate) fn drawing_models(
        &mut self,
        id: DocumentId,
        drawing: &DrawingDocument,
    ) -> Result<OpenModels, WorkspaceError> {
        let own = self.own_model_of(id, drawing);
        let mut open = OpenModels {
            own: self.current_model(own)?,
            named: Vec::new(),
        };
        for name in named_by_views(drawing) {
            let source = self.model_document(id, &name);
            let model = self.current_model(source)?;
            open.named.extend(model.map(|model| (name, model)));
        }
        Ok(open)
    }

    /// The open document that is the own model of `drawing`.
    pub(crate) fn own_model_of(
        &self,
        id: DocumentId,
        drawing: &DrawingDocument,
    ) -> Option<DocumentId> {
        match drawing.model_reference().trim() {
            "" => self.dependencies().primary_source_of(id),
            name => self.model_document(id, name),
        }
    }

    /// The open document that a drawing means with the name `reference`.
    fn model_document(&self, drawing: DocumentId, reference: &str) -> Option<DocumentId> {
        let links = self.dependencies().edges().into_iter();
        let mut links = links.filter(|link| link.consumer == drawing);
        let linked = links.find(|link| link.reference == reference);
        let folder = self.folder_of(drawing);
        linked
            .map(|link| link.source)
            .or_else(|| self.find_open_by_reference(reference, folder.as_deref()))
    }

    pub(crate) fn folder_of(&self, id: DocumentId) -> Option<PathBuf> {
        let path = self.document(id).and_then(OpenDocument::path);
        path.and_then(Path::parent).map(Path::to_path_buf)
    }

    /// Evaluate a model before its first projection, and a part also after each change.
    fn current_model(
        &mut self,
        source: Option<DocumentId>,
    ) -> Result<Option<Snapshot>, WorkspaceError> {
        let Some(source) = source else {
            return Ok(None);
        };
        if let Some(part) = evaluated_source_part(self, source)
            .map_err(|cause| WorkspaceError::Invalid(cause.to_string()))?
        {
            return Ok(Some(Snapshot::Part(part)));
        }
        self.current_assembly_model(source)
    }

    fn current_assembly_model(
        &mut self,
        source: DocumentId,
    ) -> Result<Option<Snapshot>, WorkspaceError> {
        let is_assembly = self
            .document(source)
            .is_some_and(|d| d.as_assembly().is_some());
        if is_assembly && self.dependencies().assembly_snapshot(source).is_none() {
            self.evaluate_assembly(source)?;
        }
        Ok(self
            .dependencies()
            .assembly_snapshot(source)
            .cloned()
            .map(Snapshot::Assembly))
    }

    /// Show the views of the active sheet of the drawing `id`, and keep them for its readers.
    pub(crate) fn project_drawing(
        &mut self,
        id: DocumentId,
    ) -> Result<Vec<ProjectedDrawingView>, WorkspaceError> {
        let drawing = self.require_drawing(id)?.document().clone();
        let open = self.drawing_models(id, &drawing)?;
        let views = &drawing.sheets()[drawing.active_sheet()].views;
        let models = open.models();
        let shown = views.iter().map(|view| models.project(views, view));
        let shown: Vec<_> = shown.collect::<Result<_, _>>()?;
        let shown: Vec<_> = shown.into_iter().flatten().collect();
        let generation = open.own_generation();
        self.dependencies
            .keep_drawing_views(id, shown.clone(), generation);
        if let Some(OpenDocument::Drawing(session)) = self.documents.get_mut(&id) {
            session.mark_evaluated();
        }
        Ok(shown)
    }
}
