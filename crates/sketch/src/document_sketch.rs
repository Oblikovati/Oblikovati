// SPDX-License-Identifier: GPL-2.0-only
//! Placed sketches owned by one document; allocation is a separate permanent owner.
use crate::sketch::{
    Sketch2D, SketchError, SketchPlane, SketchPlaneOptions, SketchPlaneRecipe, SketchRecipe,
};
use std::collections::{BTreeMap, BTreeSet};
mod block_color;
mod block_definitions;
mod block_grouping;
mod block_instances;
mod comparison;
mod construction;
mod curve_format;
mod diff;
mod dimension_placement;
mod dimension_settings;
mod drafting;
mod edited_distance;
mod entity_format;
mod entity_infos;
mod health;
mod helix_rows;
mod image_frame;
mod images;
mod measured_geometry;
mod open_notes;
mod path_text;
mod sharing;
mod spatial;
mod wire_index;
pub use block_definitions::{SketchBlockDefinition, SketchBlockDefinitionRecipe};
pub(crate) use block_grouping::BlockGrouping;
pub use block_instances::SketchBlockInstance;
pub use drafting::{SketchCustomLineType, SketchDrafting, SketchFillRegion};
pub use images::SketchImage;
pub use measured_geometry::SketchMeasureItem;
mod translation;
mod version;
mod visibility;

mod frame_edit;
mod frame_topology;
pub use frame_edit::{SketchFrameEditDefinition, SketchFrameOrigin};
pub use frame_topology::SketchFrameTopologyOrigin;
mod orientation;

pub use orientation::{SketchAxisReference, SketchAxisResolver, SketchOrientationDefinition};
mod placement;
pub use placement::{
    SketchPlacement, SketchPlaneLookupError, SketchPlaneResolver, WorkPlaneOrigin,
    WrappedCylinderPlacement,
};
mod placed;
mod point_projection;
mod text_profile;
pub use point_projection::{SketchPointProjection, SketchProjectionInputs};
mod geometry_projection;
pub(crate) mod projected_shape;
mod projection_moves;
mod projection_refresh;
pub(crate) mod solid_projection_refresh;
pub use geometry_projection::{SketchGeometryProjection, SketchProjectionSource};
mod outline_shape;
mod planar_curves;
mod readiness;
mod references;
mod silhouette_links;
mod source_failure;
pub use references::{DocumentSketchReferenceIndex, SketchReferenceTarget};
mod recompute;
pub use health::{PlacedSketchHealth, SketchEvaluation, SketchSolveDiagnostics};
pub use readiness::SketchReadinessError;

/// How a sketch's lines are drawn; a part left unset draws as the application's default.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchLineStyle {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<[u8; 3]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_type: Option<String>,
    /// In millimeters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale: Option<f32>,
    /// Its dimensions stay out of the view while the sketch itself shows.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub dimensions_hidden: bool,
}
/// Saved sketch identity, in a namespace distinct from entity and constraint IDs.
pub use oblikovati_foundation::DocumentSketchId;
/// Private glyph-visibility settings for one placed sketch.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct SketchGlyphDisplay {
    constraints_shown: bool,
    degrees_of_freedom_shown: bool,
    hidden_constraint_glyphs: std::collections::BTreeSet<crate::sketch::SketchConstraintId>,
}

/// A placed planar sketch with private edit boundaries.
#[derive(Clone, Debug)]
pub struct PlacedSketch {
    id: DocumentSketchId,
    name: String,
    visible: bool,
    glyph_display: SketchGlyphDisplay,
    /// How its lines are drawn; a saved, undoable display change.
    line_style: SketchLineStyle,
    placement: SketchPlacement,
    orientation: Option<SketchOrientationDefinition>,
    frame_edit: Option<SketchFrameEditDefinition>,
    point_projections: Vec<SketchPointProjection>,
    geometry_projections: Vec<SketchGeometryProjection>,
    block_instances: Vec<SketchBlockInstance>,
    images: Vec<SketchImage>,
    drafting: SketchDrafting,
    geometry: Sketch2D,
    evaluation: Option<health::SketchEvaluationStamp>,
    source_failures: BTreeMap<&'static str, SketchEvaluation>,
}
/// Ordered document state; permanent ID allocators must remain outside this snapshot.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DocumentSketches {
    sketches: Vec<PlacedSketch>,
    block_definitions: Vec<SketchBlockDefinition>,
    spatial_sketches: Vec<crate::spatial_sketch::SpatialSketch>,
    hide_format_display: bool,
    shared: BTreeSet<DocumentSketchId>,
    open_notes: open_notes::OpenNotes,
}
/// One authored placed sketch, without solver or normal caches.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlacedSketchRecipe {
    pub id: DocumentSketchId,
    pub name: String,
    /// Version 5 overrides the legacy visible default; absent values preserve older encodings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visible: Option<bool>,
    /// Version 6: absent means the marks stay hidden, which every older file implies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub constraints_shown: Option<bool>,
    /// Version 17 stores individually hidden geometric relation marks.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hidden_constraint_glyphs: Vec<crate::sketch::SketchConstraintId>,
    /// Version 7: absent means every line draws as the application's default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_style: Option<SketchLineStyle>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plane: Option<SketchPlaneRecipe>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plane_options: Option<SketchPlaneOptions>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plane_feature: Option<crate::feature::FeatureId>,
    /// Version 13 stores the selected canonical origin plane by identity.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plane_origin: Option<crate::feature::work_plane::WorkPlaneOrigin>,
    /// Version 12 stores the stable face name rather than a derived plane.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plane_face: Option<crate::feature::work_plane::WorkPlaneFaceReference>,
    /// Version 21 stores a wrapped cylindrical face reference and explicit seam angle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wrapped_cylinder: Option<WrappedCylinderPlacement>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orientation: Option<SketchOrientationDefinition>,
    /// Version 15 stores frame edits independently of the creation orientation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frame_edit: Option<SketchFrameEditDefinition>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub point_projections: Vec<SketchPointProjection>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub geometry_projections: Vec<SketchGeometryProjection>,
    /// Version 11 stores each instance number; version 10 assigns numbers in document order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub block_instances: Vec<SketchBlockInstance>,
    /// Version 18 stores inserted raster images in authored order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub images: Vec<SketchImage>,
    /// Version 22 stores fill regions and the loaded line type, version 23 more line types.
    #[serde(default, skip_serializing_if = "SketchDrafting::is_empty")]
    pub drafting: SketchDrafting,
    pub geometry: SketchRecipe,
}
/// Collection schema and records; the enclosing document owns reservation marks.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentSketchRecipe {
    pub version: u32,
    pub sketches: Vec<PlacedSketchRecipe>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub block_definitions: Vec<SketchBlockDefinitionRecipe>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub spatial_sketches: Vec<crate::spatial_sketch::SpatialSketchRecipe>,
    /// Version 24 stores the sketches that stay at the top level of the browser.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shared: Vec<DocumentSketchId>,
}
impl DocumentSketches {
    /// Compare exact authored contents for dirty/history decisions; example: `baseline.same_recipe(&candidate)`.
    pub fn same_recipe(&self, other: &Self) -> bool {
        self.shared == other.shared
            && self.spatial_sketches.len() == other.spatial_sketches.len()
            && self
                .spatial_sketches
                .iter()
                .zip(&other.spatial_sketches)
                .all(|(l, r)| l.same_recipe(r))
            && self.same_block_recipes(other)
            && self.sketches.len() == other.sketches.len()
            && self
                .sketches
                .iter()
                .zip(&other.sketches)
                .all(|(a, b)| same_placed_recipe(a, b))
    }

    /// Compare recipes and retained verification for source consequences; example: `old.same_evaluated_state(&new)`.
    pub fn same_evaluated_state(&self, other: &Self) -> bool {
        self.same_recipe(other)
            && self
                .sketches
                .iter()
                .zip(&other.sketches)
                .all(|(first, second)| first.same_evaluation(second))
    }

    /// Inspect records in creation order; example: `document.sketches()`.
    pub fn sketches(&self) -> &[PlacedSketch] {
        &self.sketches
    }
    /// Resolve a saved sketch ID; example: `document.get(DocumentSketchId(7))?`.
    pub fn get(&self, id: DocumentSketchId) -> Result<&PlacedSketch, SketchError> {
        self.sketches
            .iter()
            .find(|sketch| sketch.id == id)
            .ok_or_else(|| missing_sketch(id))
    }
    /// Add caller-reserved identities atomically; example: `document.add(id, "Sketch1", plane, geometry)?`.
    pub fn add(
        &mut self,
        id: DocumentSketchId,
        name: &str,
        plane: SketchPlane,
        geometry: Sketch2D,
    ) -> Result<(), SketchError> {
        self.insert_placed(id, name, SketchPlacement::Fixed(plane), geometry)
    }
    fn insert_placed(
        &mut self,
        id: DocumentSketchId,
        name: &str,
        placement: SketchPlacement,
        geometry: Sketch2D,
    ) -> Result<(), SketchError> {
        if id.0 == 0 || self.sketch_ids().contains(&id.0) {
            return Err(SketchError::Definition(format!(
                "document sketch ID {id:?}: expected a unique nonzero sketch identity"
            )));
        }
        self.require_unique_entities(None, &geometry)?;
        self.sketches
            .push(PlacedSketch::new(id, name, placement, geometry));
        Ok(())
    }
    /// Remove a sketch without changing other identities; example: `document.remove(id)?`.
    pub fn remove(&mut self, id: DocumentSketchId) -> Result<PlacedSketch, SketchError> {
        let index = self.index(id)?;
        self.shared.remove(&id);
        Ok(self.sketches.remove(index))
    }
    /// Rename without changing identity or geometry; example: `document.rename(id, "Mounting holes")?`.
    pub fn rename(&mut self, id: DocumentSketchId, name: &str) -> Result<(), SketchError> {
        let index = self.index(id)?;
        self.sketches[index].name = name.into();
        Ok(())
    }
    /// Publish edited or solved geometry after document identity checks; example: `document.replace_geometry(id, candidate)?`.
    pub fn replace_geometry(
        &mut self,
        id: DocumentSketchId,
        geometry: Sketch2D,
    ) -> Result<(), SketchError> {
        let index = self.index(id)?;
        self.require_unique_entities(Some(id), &geometry)?;
        point_projection::validate_bindings(&geometry, &self.sketches[index].point_projections)?;
        prune_hidden_glyphs(&mut self.sketches[index].glyph_display, &geometry);
        self.sketches[index].geometry = geometry;
        self.sketches[index].evaluation = None;
        Ok(())
    }
    /// Replace static placement without reauthoring 2D values; example: `document.replace_plane(id, SketchPlane::xz())?`.
    pub fn replace_plane(
        &mut self,
        id: DocumentSketchId,
        plane: SketchPlane,
    ) -> Result<(), SketchError> {
        let index = self.index(id)?;
        self.sketches[index].placement = SketchPlacement::Fixed(plane);
        Ok(())
    }
    /// Capture complete placed records in stable order; example: `document.recipe()`.
    pub fn recipe(&self) -> DocumentSketchRecipe {
        DocumentSketchRecipe {
            version: self.placement_recipe_version(),
            sketches: self.sketches.iter().map(PlacedSketch::recipe).collect(),
            block_definitions: self.block_definition_recipes(),
            spatial_sketches: self
                .spatial_sketches
                .iter()
                .map(|sketch| sketch.recipe())
                .collect(),
            shared: self.shared.iter().copied().collect(),
        }
    }
    /// Restore a complete collection before replacing a document owner; example: `DocumentSketches::from_recipe(&recipe)?`.
    pub fn from_recipe(recipe: &DocumentSketchRecipe) -> Result<Self, SketchError> {
        validate_document_recipe_version(recipe)?;
        let mut restored = Self::default();
        restored.restore_block_definitions(recipe)?;
        for sketch in &recipe.sketches {
            restored.restore_placed_sketch(sketch, recipe.version)?;
        }
        restored.restore_spatial_sketches(&recipe.spatial_sketches)?;
        restored.restore_shared(recipe)?;
        restored.check_helix_version(recipe.version)?;
        Ok(restored)
    }
    fn restore_placed_sketch(
        &mut self,
        sketch: &PlacedSketchRecipe,
        version: u32,
    ) -> Result<(), SketchError> {
        let placement = SketchPlacement::from_recipe(sketch, version)?;
        let geometry = Sketch2D::from_recipe(&sketch.geometry)?;
        self.insert_placed(sketch.id, &sketch.name, placement, geometry)?;
        orientation::restore_orientation(self, sketch, version)?;
        frame_edit::restore(self, sketch, version)?;
        point_projection::restore_bindings(self, sketch, version)?;
        self.restore_geometry_projections(sketch, version)?;
        restore_sketch_extras(self, sketch, version)
    }
    /// Inspect live sketch IDs for a separate reservation owner; example: `ids.restore(mark, &document.sketch_ids())`.
    pub fn sketch_ids(&self) -> Vec<u64> {
        self.sketches
            .iter()
            .map(|sketch| sketch.id.0)
            .chain(self.spatial_sketches.iter().map(|sketch| sketch.id().0))
            .collect()
    }
    /// Inspect globally unique entity IDs; constraint IDs stay local to their sketch.
    /// Example: `entity_ids.restore(mark, &document.entity_ids())`.
    pub fn entity_ids(&self) -> Vec<u64> {
        self.sketches
            .iter()
            .flat_map(placed_sketch_entity_ids)
            .chain(self.spatial_entity_ids())
            .collect()
    }
    fn index(&self, id: DocumentSketchId) -> Result<usize, SketchError> {
        self.sketches
            .iter()
            .position(|sketch| sketch.id == id)
            .ok_or_else(|| missing_sketch(id))
    }
    fn require_unique_entities(
        &self,
        replacing: Option<DocumentSketchId>,
        geometry: &Sketch2D,
    ) -> Result<(), SketchError> {
        let retained = self.retained_entity_ids(replacing);
        for id in geometry_ids(geometry) {
            if retained.contains(&id) {
                return Err(SketchError::Definition(format!(
                    "document sketch entity ID {id}: expected one owner across all document sketches"
                )));
            }
        }
        Ok(())
    }

    fn retained_entity_ids(&self, replacing: Option<DocumentSketchId>) -> BTreeSet<u64> {
        self.sketches
            .iter()
            .filter(|sketch| Some(sketch.id) != replacing)
            .flat_map(|sketch| geometry_ids(&sketch.geometry))
            .chain(
                self.sketches
                    .iter()
                    .flat_map(|sketch| sketch.block_instances.iter().map(|inst| inst.id().0)),
            )
            .chain(self.spatial_entity_ids())
            .collect()
    }
}

fn placed_sketch_entity_ids(sketch: &PlacedSketch) -> Vec<u64> {
    let mut ids = geometry_ids(&sketch.geometry);
    ids.extend(sketch.block_instances.iter().map(|inst| inst.id().0));
    ids.extend(sketch.images.iter().map(|image| image.id.0));
    ids.extend(sketch.drafting.fill_regions.iter().map(|r| r.id.0));
    ids
}
fn geometry_ids(geometry: &Sketch2D) -> Vec<u64> {
    geometry
        .owned_entity_ids()
        .into_iter()
        .map(|entity| entity.0)
        .chain(
            geometry
                .rectangular_patterns()
                .iter()
                .map(|pattern| pattern.id.0),
        )
        .chain(
            geometry
                .circular_patterns()
                .iter()
                .map(|pattern| pattern.id.0),
        )
        .collect()
}
fn validate_document_recipe_version(recipe: &DocumentSketchRecipe) -> Result<(), SketchError> {
    if !matches!(recipe.version, 1..=helix_rows::HELIX_ROWS_RECIPE_VERSION) {
        return Err(SketchError::Definition(format!(
            "document sketch recipe version {}: expected 1 through 25",
            recipe.version
        )));
    }
    if recipe.version < 14 && !recipe.spatial_sketches.is_empty() {
        return Err(SketchError::Definition(format!(
            "spatial sketches in recipe version {}: expected version 14",
            recipe.version
        )));
    }
    Ok(())
}

fn restore_sketch_extras(
    restored: &mut DocumentSketches,
    sketch: &PlacedSketchRecipe,
    version: u32,
) -> Result<(), SketchError> {
    visibility::restore_visibility(restored, sketch, version)?;
    visibility::restore_constraints_shown(restored, sketch, version)?;
    visibility::restore_hidden_glyphs(restored, sketch, version)?;
    visibility::restore_line_style(restored, sketch, version)?;
    restored.restore_block_instances(sketch, version)?;
    restored.restore_images(sketch, version)?;
    restored.restore_drafting(sketch, version)
}

fn prune_hidden_glyphs(glyphs: &mut SketchGlyphDisplay, geometry: &Sketch2D) {
    if glyphs.hidden_constraint_glyphs.is_empty() {
        return;
    }
    let current: std::collections::BTreeSet<_> = geometry.geometric_relation_ids().collect();
    glyphs
        .hidden_constraint_glyphs
        .retain(|id| current.contains(id));
}

fn same_placed_recipe(first: &PlacedSketch, second: &PlacedSketch) -> bool {
    first.id == second.id
        && first.name == second.name
        && first.visible == second.visible
        && first.glyph_display == second.glyph_display
        && first.line_style == second.line_style
        && same_placed_geometry(first, second)
}

fn same_placed_geometry(first: &PlacedSketch, second: &PlacedSketch) -> bool {
    first.placement.same_recipe(&second.placement)
        && orientation::same_orientation(first.orientation, second.orientation)
        && frame_edit::same(first.frame_edit.as_ref(), second.frame_edit.as_ref())
        && first.point_projections == second.point_projections
        && first.geometry_projections == second.geometry_projections
        && block_instances::same_instances(&first.block_instances, &second.block_instances)
        && first.images == second.images
        && first.drafting == second.drafting
        && first.geometry.same_recipe(&second.geometry)
}

fn missing_sketch(id: DocumentSketchId) -> SketchError {
    SketchError::Definition(format!(
        "document sketch ID {id:?}: expected an existing sketch"
    ))
}

// Names that only the tests use.
#[cfg(test)]
pub(crate) use images::SketchImageOrientation;
#[cfg(test)]
pub(crate) use readiness::SketchReadinessCause;
#[cfg(test)]
pub(crate) use recompute::DocumentSketchSolveOutcome;
