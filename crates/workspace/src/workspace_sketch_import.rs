// SPDX-License-Identifier: GPL-2.0-only
//! Import the positions of a workbook or the curves of a drawing into the open sketch, each as one
//! step of Undo (#4430).

use crate::{
    point_workbook::read_point_rows, types::WorkspaceError, workspace::Workspace,
    workspace_sketch_commit::edited_sketch,
};
use oblikovati_foundation::{
    Dimension, DocumentId, DocumentSketchId, RecipeIdAllocator, convert_value,
};
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchError, SketchToolSlice};
use oblikovati_storage::DocumentFiles;
use std::path::Path;

type NextId<'a> = &'a mut dyn FnMut() -> Result<SketchEntityId, SketchError>;

/// What the positions of a workbook become in the sketch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PointImportForm {
    Points,
    /// One line from each position to the next one.
    Lines,
    /// One spline through all positions.
    Spline,
}

impl<F: DocumentFiles> Workspace<F> {
    /// Add one point for each position of a workbook to the open sketch, in the length unit of the
    /// document.
    ///
    /// # Errors
    /// Refuses a file that is not a workbook with two numbers in each row.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.import_sketch_points(std::path::Path::new("/none.xlsx")).is_err());
    /// ```
    pub fn import_sketch_points(&mut self, path: &Path) -> Result<(), WorkspaceError> {
        self.import_positions(path, PointImportForm::Points)
    }

    /// Add one line from each position of a workbook to the next one, as `import_sketch_points`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.import_sketch_point_lines(std::path::Path::new("/none.xlsx")).is_err());
    /// ```
    pub fn import_sketch_point_lines(&mut self, path: &Path) -> Result<(), WorkspaceError> {
        self.import_positions(path, PointImportForm::Lines)
    }

    /// Add one spline through all positions of a workbook, as `import_sketch_points`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.import_sketch_point_spline(std::path::Path::new("/none.xlsx")).is_err());
    /// ```
    pub fn import_sketch_point_spline(&mut self, path: &Path) -> Result<(), WorkspaceError> {
        self.import_positions(path, PointImportForm::Spline)
    }

    fn import_positions(
        &mut self,
        path: &Path,
        form: PointImportForm,
    ) -> Result<(), WorkspaceError> {
        let (_, bytes) = self.read_canonical(path)?;
        let rows = read_point_rows(&bytes).map_err(|cause| refused_file(path, &cause))?;
        let format = self.next_curve_format();
        self.import_into_sketch("Import Points", |sketch, unit, next| {
            let places: Vec<_> = rows.iter().map(|at| at.map(|value| value * unit)).collect();
            let known = sketch.entity_ids().iter().copied().collect();
            add_positions(sketch, &places, form, next)?;
            sketch.format_new_curves(&known, &format)
        })
    }

    /// The length unit that a drawing file has, or `None` for a file without one.
    ///
    /// # Errors
    /// Refuses a file that the application cannot read.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.drawing_file_unit(std::path::Path::new("/none.dxf")).is_err());
    /// ```
    pub fn drawing_file_unit(
        &mut self,
        path: &Path,
    ) -> Result<Option<&'static str>, WorkspaceError> {
        let (_, bytes) = self.read_canonical(path)?;
        if bytes.starts_with(b"AC10") {
            let cause = "the binary DWG form is not supported, expected an ASCII DXF file";
            return Err(refused_file(path, cause));
        }
        Ok(SketchToolSlice::drawing_unit(&bytes))
    }

    /// Add the curves of an ASCII DXF drawing to the open sketch. `unit` is the length unit of the
    /// drawing, and `None` takes the unit that the file has. The options are: join the curve ends
    /// at the same place, keep the right angles and the tangencies of joined curves, and import
    /// the parametric constraints of the file.
    ///
    /// # Errors
    /// Refuses a drawing without a curve, and parametric constraints in the drawing when the user
    /// wants them, because the application cannot read them.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let file = std::path::Path::new("/none.dxf");
    /// assert!(ws.import_sketch_drawing(file, Some("mm"), [false; 3]).is_err());
    /// ```
    pub fn import_sketch_drawing(
        &mut self,
        path: &Path,
        unit: Option<&str>,
        [joins_ends, relates_curves, parametric]: [bool; 3],
    ) -> Result<(), WorkspaceError> {
        let (_, bytes) = self.read_canonical(path)?;
        if parametric && SketchToolSlice::drawing_has_constraints(&bytes) {
            let cause = "the parametric constraints of a drawing are not supported; clear Import parametric constraints";
            return Err(refused_file(path, cause));
        }
        let unit = unit.or_else(|| SketchToolSlice::drawing_unit(&bytes));
        let scale = unit.map(centimeters).transpose()?;
        let options = [joins_ends, relates_curves];
        self.import_into_sketch("Import AutoCAD Drawing", |sketch, document_unit, next| {
            let source = (bytes.as_slice(), scale.unwrap_or(document_unit));
            SketchToolSlice::insert_drawing(sketch, source, options, next).map(drop)
        })
    }

    /// The open sketch and its document, with the centimeters of one length unit there.
    fn import_target(
        &self,
        step: &str,
    ) -> Result<(DocumentId, DocumentSketchId, f64), WorkspaceError> {
        let document = self.state.active_document_id();
        let document = document.ok_or_else(|| {
            WorkspaceError::Invalid(format!("{step}: expected an open document, found none"))
        })?;
        let sketch = edited_sketch(&self.state, document)?;
        let part = self.state.require_part(document)?.document();
        let units = part.parameters().units();
        let unit = units.from_preferred(1.0, Dimension::Length).value;
        Ok((document, sketch, unit))
    }

    /// Change the open sketch in one step. `add` also gets the centimeters of one length unit of
    /// the document.
    fn import_into_sketch(
        &mut self,
        step: &str,
        add: impl FnOnce(&mut Sketch2D, f64, NextId<'_>) -> Result<(), SketchError>,
    ) -> Result<(), WorkspaceError> {
        let (document, sketch, unit) = self.import_target(step)?;
        let edited = self.state.edit_part(document, step, |part| {
            part.edit_sketches_and_parameters(|sketches, _, ids, _| {
                let placed = sketches
                    .get(sketch)
                    .map_err(SketchError::into_domain_error)?;
                let mut geometry = placed.geometry().clone();
                add(&mut geometry, unit, &mut || next_entity(ids))
                    .and_then(|()| sketches.replace_geometry(sketch, geometry))
                    .map_err(SketchError::into_domain_error)
            })
        });
        edited.map(drop)
    }
}

fn next_entity(ids: &mut RecipeIdAllocator) -> Result<SketchEntityId, SketchError> {
    let id = ids.allocate().map(SketchEntityId);
    id.map_err(|cause| SketchError::Definition(cause.to_string()))
}

pub(crate) fn refused_file(path: &Path, cause: &str) -> WorkspaceError {
    WorkspaceError::Invalid(format!("{}: {cause}", path.display()))
}

/// The centimeters of one length unit.
pub(crate) fn centimeters(unit: &str) -> Result<f64, WorkspaceError> {
    convert_value(1.0, unit, "cm")
        .map_err(|cause| WorkspaceError::Invalid(format!("drawing unit {unit:?}: {cause}")))
}

fn add_positions(
    sketch: &mut Sketch2D,
    places: &[[f64; 2]],
    form: PointImportForm,
    next: NextId<'_>,
) -> Result<(), SketchError> {
    match form {
        PointImportForm::Points => places
            .iter()
            .try_for_each(|at| sketch.add_point(next()?, *at)),
        PointImportForm::Lines => sketch.insert_polyline(places, false, false, next).map(drop),
        PointImportForm::Spline => add_spline(sketch, places, next),
    }
}

fn add_spline(
    sketch: &mut Sketch2D,
    places: &[[f64; 2]],
    next: NextId<'_>,
) -> Result<(), SketchError> {
    let mut fit = Vec::with_capacity(places.len());
    for at in places {
        let id = next()?;
        sketch.add_defining_point(id, *at)?;
        fit.push(id);
    }
    sketch.add_interpolation_spline(next()?.0, fit, false, "")
}

#[cfg(test)]
#[path = "workspace_sketch_import_tests.rs"]
mod tests;
