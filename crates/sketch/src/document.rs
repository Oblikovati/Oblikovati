// SPDX-License-Identifier: GPL-2.0-only
//! Document-owned sketch collection managing 2D sketches, 3D sketches, and authoring settings.

use crate::{
    error::SketchError,
    plane::SketchPlane,
    settings::{SketchSettings, SketchSettingsService},
    sketch2d::{Sketch2D, SketchId},
    sketch3d::Sketch3D,
};
use serde::{Deserialize, Serialize};

/// Aggregate container for all 2D sketches, 3D sketches, and sketch settings in a document.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DocumentSketches {
    next_sketch_id: u64,
    sketches_2d: Vec<Sketch2D>,
    sketches_3d: Vec<Sketch3D>,
    settings: Option<SketchSettings>,
}

impl Default for DocumentSketches {
    fn default() -> Self {
        Self {
            next_sketch_id: 1,
            sketches_2d: Vec::new(),
            sketches_3d: Vec::new(),
            settings: None,
        }
    }
}

impl DocumentSketches {
    /// Allocate and register a new 2D sketch on `plane`.
    pub fn create_2d(
        &mut self,
        name: impl Into<String>,
        plane: SketchPlane,
    ) -> Result<SketchId, SketchError> {
        let name = validate_name(name.into())?;
        let id = self.allocate_sketch_id();
        self.sketches_2d.push(Sketch2D::new(id, name, plane));
        Ok(id)
    }

    /// Allocate and register a new 3D sketch.
    pub fn create_3d(&mut self, name: impl Into<String>) -> Result<SketchId, SketchError> {
        let name = validate_name(name.into())?;
        let id = self.allocate_sketch_id();
        self.sketches_3d.push(Sketch3D::new(id, name));
        Ok(id)
    }

    /// Borrow all 2D sketches in creation order.
    pub fn sketches_2d(&self) -> &[Sketch2D] {
        &self.sketches_2d
    }

    /// Borrow all 3D sketches in creation order.
    pub fn sketches_3d(&self) -> &[Sketch3D] {
        &self.sketches_3d
    }

    /// Look up a 2D sketch by [`SketchId`].
    pub fn get_2d(&self, id: SketchId) -> Option<&Sketch2D> {
        self.sketches_2d.iter().find(|s| s.id() == id)
    }

    /// Look up a mutable 2D sketch by [`SketchId`].
    pub fn get_2d_mut(&mut self, id: SketchId) -> Option<&mut Sketch2D> {
        self.sketches_2d.iter_mut().find(|s| s.id() == id)
    }

    /// Look up a 3D sketch by [`SketchId`].
    pub fn get_3d(&self, id: SketchId) -> Option<&Sketch3D> {
        self.sketches_3d.iter().find(|s| s.id() == id)
    }

    /// Look up a mutable 3D sketch by [`SketchId`].
    pub fn get_3d_mut(&mut self, id: SketchId) -> Option<&mut Sketch3D> {
        self.sketches_3d.iter_mut().find(|s| s.id() == id)
    }

    /// Return explicit settings when authored, or `None` when inheriting document defaults.
    pub fn explicit_settings(&self) -> Option<&SketchSettings> {
        self.settings.as_ref()
    }

    /// Return effective sketch settings (explicit or canonical defaults).
    pub fn effective_settings(&self) -> SketchSettings {
        SketchSettingsService::effective_settings(self.settings.as_ref())
    }

    /// Replace explicit sketch settings.
    pub fn set_settings(&mut self, settings: Option<SketchSettings>) {
        self.settings = settings;
    }

    fn allocate_sketch_id(&mut self) -> SketchId {
        let id = SketchId(self.next_sketch_id);
        self.next_sketch_id += 1;
        id
    }
}

fn validate_name(name: String) -> Result<String, SketchError> {
    if name.trim().is_empty() {
        return Err(SketchError::Definition(
            "sketch name cannot be empty".into(),
        ));
    }
    Ok(name)
}
