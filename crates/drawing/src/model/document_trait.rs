// SPDX-License-Identifier: GPL-2.0-only
//! `oblikovati_foundation::Document` aggregate contract and identity helpers for [`DrawingDocument`].

use super::{DrawingAnnotationDefinition, DrawingDocument, DrawingError};
use oblikovati_foundation::{
    Document, DocumentBase, DocumentId, DocumentKind, DomainError, ParameterId,
};

pub(super) fn default_drawing_base() -> DocumentBase {
    DocumentBase::new(
        DocumentId::new(1).expect("default drawing document id is non-zero"),
        "Drawing",
    )
}

impl PartialEq for DrawingDocument {
    fn eq(&self, other: &Self) -> bool {
        self.recipe() == other.recipe()
    }
}

impl DrawingDocument {
    /// Create a fresh [`DrawingDocument`] carrying an explicit typed [`DocumentId`] and name.
    pub fn with_id(id: DocumentId, display_name: impl Into<String>) -> Self {
        let mut doc = Self::new();
        doc.replace_base(DocumentBase::new(id, display_name));
        doc
    }

    pub(crate) fn from_restored(
        id: DocumentId,
        display_name: impl Into<String>,
        recipe: super::DrawingRecipe,
        preserved: Option<oblikovati_storage::RawDocumentPackage>,
    ) -> Result<Self, DrawingError> {
        let mut doc = Self::from_recipe(recipe)?;
        doc.replace_base(DocumentBase::new(id, display_name));
        doc.set_preserved_package(preserved);
        Ok(doc)
    }

    /// Append an authored annotation; example: `drawing.add_annotation_definition(0, annotation)?`.
    pub fn add_annotation_definition(
        &mut self,
        sheet: usize,
        annotation: DrawingAnnotationDefinition,
    ) -> Result<(), DrawingError> {
        annotation.validate()?;
        let target = if annotation.requires_model() {
            self.referenced_sheet(sheet)?
        } else {
            self.sheet_mut(sheet)?
        };
        ensure_unique_annotation(&target.annotations, sheet, annotation.name())?;
        target.annotations.push(annotation);
        Ok(())
    }

    /// Delete an annotation by name on the given sheet, e.g. `drawing.remove_annotation(0, "NOTE:1")?`.
    pub fn remove_annotation(&mut self, sheet: usize, name: &str) -> Result<(), DrawingError> {
        let target = self.sheet_mut(sheet)?;
        let index = target
            .annotations
            .iter()
            .position(|annotation| annotation.name() == name)
            .ok_or_else(|| {
                DrawingError(format!(
                    "annotation {name:?}: expected an existing annotation on sheet {sheet}"
                ))
            })?;
        target.annotations.remove(index);
        Ok(())
    }
}

fn ensure_unique_annotation(
    existing: &[DrawingAnnotationDefinition],
    sheet: usize,
    name: &str,
) -> Result<(), DrawingError> {
    if existing.iter().any(|item| item.name() == name) {
        return Err(DrawingError(format!(
            "annotation {name:?}: expected a unique name within sheet {sheet}"
        )));
    }
    Ok(())
}

impl Document for DrawingDocument {
    fn kind(&self) -> DocumentKind {
        DocumentKind::Drawing
    }

    fn base(&self) -> &DocumentBase {
        self.document_base()
    }

    fn base_mut(&mut self) -> &mut DocumentBase {
        self.document_base_mut()
    }

    fn on_parameters_changed(&mut self, changed: &[ParameterId]) -> Result<(), DomainError> {
        if !changed.is_empty() {
            self.document_base_mut().mark_dirty();
        }
        Ok(())
    }
}
