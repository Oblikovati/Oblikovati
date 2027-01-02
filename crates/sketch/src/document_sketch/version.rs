// SPDX-License-Identifier: GPL-2.0-only
//! Keep persisted sketch recipe versions tied to authored data.
use super::*;

fn apply_placement_recipe(placement: &SketchPlacement, recipe: &mut PlacedSketchRecipe) {
    match placement {
        SketchPlacement::Fixed(frame) => {
            recipe.plane = Some(frame.recipe());
            recipe.plane_options = Some(frame.options());
        }
        SketchPlacement::WorkPlane(id) => recipe.plane_feature = Some(*id),
        SketchPlacement::Face(reference) => recipe.plane_face = Some(reference.clone()),
        SketchPlacement::OriginPlane(origin) => recipe.plane_origin = Some(*origin),
        SketchPlacement::WrappedCylinder(w) => recipe.wrapped_cylinder = Some(w.clone()),
    }
}

impl PlacedSketch {
    pub(super) fn recipe(&self) -> PlacedSketchRecipe {
        let glyphs = &self.glyph_display;
        let line_style =
            (self.line_style != SketchLineStyle::default()).then(|| self.line_style.clone());
        let mut recipe = PlacedSketchRecipe {
            id: self.id,
            name: self.name.clone(),
            visible: (!self.visible).then_some(false),
            constraints_shown: glyphs.constraints_shown.then_some(true),
            hidden_constraint_glyphs: glyphs.hidden_constraint_glyphs.iter().copied().collect(),
            line_style,
            orientation: self.orientation,
            frame_edit: self.frame_edit.clone(),
            geometry: self.geometry.recipe(),
            ..PlacedSketchRecipe::default()
        };
        apply_placement_recipe(&self.placement, &mut recipe);
        self.copy_recipe_collections(&mut recipe);
        recipe
    }

    fn copy_recipe_collections(&self, recipe: &mut PlacedSketchRecipe) {
        recipe.point_projections = self.point_projections.clone();
        recipe.geometry_projections = self.geometry_projections.clone();
        recipe.block_instances = self.block_instances.clone();
        recipe.images = self.images.clone();
        recipe.drafting = self.drafting.clone();
    }

    pub(super) fn recipe_version(&self) -> u32 {
        self.drafting
            .version()
            .or_else(|| self.high_recipe_version())
            .or_else(|| self.low_recipe_version())
            .unwrap_or(1)
    }

    fn high_recipe_version(&self) -> Option<u32> {
        let rules = [
            (
                matches!(self.placement, SketchPlacement::WrappedCylinder(_)),
                21,
            ),
            (!self.geometry_projections.is_empty(), 19),
            (!self.images.is_empty(), 18),
            (!self.glyph_display.hidden_constraint_glyphs.is_empty(), 17),
            (self.frame_edit.is_some(), 15),
            (
                matches!(self.placement, SketchPlacement::OriginPlane(_)),
                13,
            ),
            (matches!(self.placement, SketchPlacement::Face(_)), 12),
        ];
        rules.into_iter().find_map(|(hit, v)| hit.then_some(v))
    }

    fn low_recipe_version(&self) -> Option<u32> {
        let rules = [
            (!self.block_instances.is_empty(), 11),
            (self.line_style != SketchLineStyle::default(), 7),
            (self.glyph_display.constraints_shown, 6),
            (!self.visible, 5),
            (!self.point_projections.is_empty(), 4),
            (self.orientation.is_some(), 3),
            (matches!(self.placement, SketchPlacement::WorkPlane(_)), 2),
        ];
        rules.into_iter().find_map(|(hit, v)| hit.then_some(v))
    }
}

impl DocumentSketches {
    pub(super) fn placement_recipe_version(&self) -> u32 {
        self.newest_version()
            .or_else(|| {
                self.sketches
                    .iter()
                    .filter_map(|s| s.drafting.version())
                    .max()
            })
            .or_else(|| self.high_collection_version())
            .or_else(|| self.low_collection_version())
            .unwrap_or_else(|| {
                self.sketches
                    .iter()
                    .map(PlacedSketch::recipe_version)
                    .max()
                    .unwrap_or(1)
            })
    }

    fn newest_version(&self) -> Option<u32> {
        if self.has_varied_helix() {
            return Some(helix_rows::HELIX_ROWS_RECIPE_VERSION);
        }
        (!self.shared.is_empty()).then_some(sharing::SHARING_RECIPE_VERSION)
    }

    fn high_collection_version(&self) -> Option<u32> {
        let any = |f: fn(&PlacedSketch) -> bool| self.sketches.iter().any(f);
        let rules = [
            (
                any(|s| matches!(s.placement, SketchPlacement::WrappedCylinder(_))),
                21,
            ),
            (self.has_block_line_properties(), 20),
            (any(|s| !s.geometry_projections.is_empty()), 19),
            (any(|s| !s.images.is_empty()), 18),
            (
                any(|s| !s.glyph_display.hidden_constraint_glyphs.is_empty()),
                17,
            ),
            (self.has_block_colors(), 16),
            (any(|s| s.frame_edit.is_some()), 15),
        ];
        rules.into_iter().find_map(|(hit, v)| hit.then_some(v))
    }

    fn low_collection_version(&self) -> Option<u32> {
        let any = |f: fn(&PlacedSketch) -> bool| self.sketches.iter().any(f);
        let has_def_geom = self
            .block_definitions
            .iter()
            .any(|b| !b.geometry().owned_entity_ids().is_empty());
        let rules = [
            (!self.spatial_sketches.is_empty(), 14),
            (
                any(|s| matches!(s.placement, SketchPlacement::OriginPlane(_))),
                13,
            ),
            (any(|s| matches!(s.placement, SketchPlacement::Face(_))), 12),
            (any(|s| !s.block_instances.is_empty()), 11),
            (has_def_geom, 9),
            (!self.block_definitions.is_empty(), 8),
        ];
        rules.into_iter().find_map(|(hit, v)| hit.then_some(v))
    }

    fn has_block_line_properties(&self) -> bool {
        let def_has = self.block_definitions.iter().any(|b| {
            b.line_type().is_some() || b.line_weight().is_some() || b.line_scale().is_some()
        });
        let inst_has = self
            .sketches
            .iter()
            .flat_map(PlacedSketch::block_instances)
            .any(|i| {
                i.line_type().is_some() || i.line_weight().is_some() || i.line_scale().is_some()
            });
        def_has || inst_has
    }

    fn has_block_colors(&self) -> bool {
        self.block_definitions.iter().any(|b| b.color().is_some())
            || self
                .sketches
                .iter()
                .flat_map(PlacedSketch::block_instances)
                .any(|i| i.color().is_some())
    }
}
