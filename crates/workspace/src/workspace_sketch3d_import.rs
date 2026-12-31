// SPDX-License-Identifier: GPL-2.0-only
//! Import the positions of a workbook or the curves of a drawing into the open 3D sketch, each as
//! one step of Undo (#4430).

use crate::{
    point_workbook::read_spatial_point_rows,
    types::WorkspaceError,
    workspace::Workspace,
    workspace_sketch_commit::sketch_error,
    workspace_sketch_import::{centimeters, refused_file},
};
use oblikovati_foundation::{Dimension, RecipeIdAllocator};
use oblikovati_sketch::{DocumentSketches, Sketch2D, SketchEntityId, SketchError, SketchToolSlice};
use oblikovati_storage::DocumentFiles;
use std::path::Path;

type AddPlaces =
    fn(&mut DocumentSketches, &[[f64; 3]], &mut RecipeIdAllocator) -> Result<(), SketchError>;

impl<F: DocumentFiles> Workspace<F> {
    /// Add one point for each position of a workbook to the open 3D sketch, in the length unit of
    /// the document.
    ///
    /// # Errors
    /// Refuses a file that is not a workbook with three numbers in each row.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.import_spatial_points(std::path::Path::new("/none.xlsx")).is_err());
    /// ```
    pub fn import_spatial_points(&mut self, path: &Path) -> Result<(), WorkspaceError> {
        self.import_places(path, DocumentSketches::add_spatial_points)
    }

    /// Add one line from each position of a workbook to the next one, as `import_spatial_points`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.import_spatial_lines(std::path::Path::new("/none.xlsx")).is_err());
    /// ```
    pub fn import_spatial_lines(&mut self, path: &Path) -> Result<(), WorkspaceError> {
        self.import_places(path, DocumentSketches::add_spatial_polyline)
    }

    /// Add one spline through all positions of a workbook, as `import_spatial_points`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.import_spatial_spline(std::path::Path::new("/none.xlsx")).is_err());
    /// ```
    pub fn import_spatial_spline(&mut self, path: &Path) -> Result<(), WorkspaceError> {
        self.import_places(path, DocumentSketches::add_spatial_spline)
    }

    /// Add the curves of an ASCII DXF drawing to the open 3D sketch, on its XY plane. `unit` is
    /// the length unit of the drawing, and `None` takes the unit that the file has. The options
    /// are the same as those of `import_sketch_drawing`.
    ///
    /// # Errors
    /// Refuses a drawing without a curve, and the two options that make constraints, because a
    /// 3D sketch does not get constraints from a drawing.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let file = std::path::Path::new("/none.dxf");
    /// assert!(ws.import_spatial_drawing(file, Some("mm"), [false; 3]).is_err());
    /// ```
    pub fn import_spatial_drawing(
        &mut self,
        path: &Path,
        unit: Option<&str>,
        [joins_ends, relates_curves, parametric]: [bool; 3],
    ) -> Result<(), WorkspaceError> {
        let (_, bytes) = self.read_canonical(path)?;
        if relates_curves || parametric {
            let cause = "a 3D sketch gets no constraints from a drawing; clear Apply geometric constraints and Import parametric constraints";
            return Err(refused_file(path, cause));
        }
        let unit = unit.or_else(|| SketchToolSlice::drawing_unit(&bytes));
        let scale = unit.map_or_else(|| self.length_unit(), centimeters)?;
        let flat = flat_drawing(&bytes, scale, joins_ends)?;
        self.import_into_spatial("Import AutoCAD Drawing", |sketches, ids| {
            sketches.add_flat_curves(&flat, ids)
        })
    }

    fn import_places(&mut self, path: &Path, add: AddPlaces) -> Result<(), WorkspaceError> {
        let (_, bytes) = self.read_canonical(path)?;
        let rows = read_spatial_point_rows(&bytes).map_err(|cause| refused_file(path, &cause))?;
        let unit = self.length_unit()?;
        let places: Vec<_> = rows.iter().map(|at| at.map(|value| value * unit)).collect();
        self.import_into_spatial("Import Points", |sketches, ids| add(sketches, &places, ids))
    }

    /// The centimeters of one length unit of the open part.
    fn length_unit(&self) -> Result<f64, WorkspaceError> {
        let part = self.state.require_part(self.picked_part()?)?.document();
        let units = part.parameters().units();
        Ok(units.from_preferred(1.0, Dimension::Length).value)
    }

    fn import_into_spatial(
        &mut self,
        step: &str,
        add: impl FnOnce(&mut DocumentSketches, &mut RecipeIdAllocator) -> Result<(), SketchError>,
    ) -> Result<(), WorkspaceError> {
        let document = self.picked_part()?;
        let edited = self.state.edit_part(document, step, |part| {
            part.edit_sketches(|sketches, ids, _| add(sketches, ids).map_err(sketch_error))
        });
        edited.map(drop)
    }
}

/// The drawing as a sketch of its own. Its identities have a meaning only there.
fn flat_drawing(bytes: &[u8], scale: f64, joins_ends: bool) -> Result<Sketch2D, WorkspaceError> {
    let mut flat = Sketch2D::default();
    let mut last = 0;
    let mut next = || {
        last += 1;
        Ok(SketchEntityId(last))
    };
    let options = [joins_ends, false];
    SketchToolSlice::insert_drawing(&mut flat, (bytes, scale), options, &mut next)
        .map_err(sketch_error)?;
    Ok(flat)
}

#[cfg(test)]
#[path = "workspace_sketch3d_import_tests.rs"]
mod tests;
