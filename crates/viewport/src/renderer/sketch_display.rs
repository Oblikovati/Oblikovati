// SPDX-License-Identifier: GPL-2.0-only
use super::sketch_structure::{self, SketchStructure};
use crate::{ViewportSketchDecline, ViewportSketchDisplay};
#[cfg(test)]
use martensite_tkservice::aspect::AspectTypeOfLine;
use martensite_tkv3d::v3d::V3dViewer;
use oblikovati_martensite::planar_curve::sketch::{
    SketchDisplayEntity, SketchDisplayPrimitive, SketchSamplingOptionsV1, sample_sketch_display,
};
use oblikovati_model::theme::Rgba;
#[path = "sketch_display/blocks.rs"]
pub(super) mod blocks;
#[path = "sketch_display/curvature.rs"]
mod curvature;
#[path = "sketch_display/entity_style.rs"]
mod entity_style;
#[path = "sketch_display/spline_handles.rs"]
mod spline_handles;
#[path = "sketch_display/spline_polygon.rs"]
mod spline_polygon;
pub(super) use entity_style::curve_role_line_style;
#[cfg(test)]
use entity_style::{entity_line_style, entity_line_width};
type SketchTextIdentity = (
    oblikovati_model::document_sketch::DocumentSketchId,
    oblikovati_model::sketch::SketchEntityId,
);

#[derive(Default)]
pub(super) struct SketchDisplayOverlay {
    pub(super) source: Option<(Vec<ViewportSketchDisplay>, f64)>,
    pub(super) declines: Vec<ViewportSketchDecline>,
    structures: Vec<SketchStructure>,
    text_structures:
        std::collections::BTreeMap<(u64, oblikovati_model::sketch::SketchEntityId), usize>,
    pub(super) replaced_text: Option<SketchTextIdentity>,
    palette: crate::ViewportSketchPalette,
    selected: crate::ViewportSketchSelection,
}
impl SketchDisplayOverlay {
    pub(super) fn is_empty(&self) -> bool {
        self.structures.is_empty()
    }

    pub(super) fn world_bounds(&self) -> Result<Option<[[f64; 3]; 2]>, String> {
        let hidden = self
            .replaced_text
            .and_then(|id| self.text_structure_index(id));
        sketch_structure::structures_world_bounds(&self.structures, hidden)
    }

    pub(super) fn submit(
        &mut self,
        viewer: &V3dViewer,
        source: &[ViewportSketchDisplay],
        deflection: f64,
        palette: &crate::ViewportSketchPalette,
        selected: &crate::ViewportSketchSelection,
    ) -> Result<bool, String> {
        if self.matches(source, deflection, palette, selected) {
            return Ok(false);
        }
        let mut replacement = Self::replacement(viewer, source, deflection, palette, selected)?;
        replacement.replaced_text = self.replaced_text;
        replacement.show();
        *self = replacement;
        Ok(true)
    }
    fn matches(
        &self,
        source: &[ViewportSketchDisplay],
        deflection: f64,
        palette: &crate::ViewportSketchPalette,
        selected: &crate::ViewportSketchSelection,
    ) -> bool {
        self.source.as_ref().is_some_and(|(previous, error)| {
            previous == source
                && *error == deflection
                && self.palette == *palette
                && self.selected == *selected
        })
    }
    pub(super) fn replacement(
        viewer: &V3dViewer,
        source: &[ViewportSketchDisplay],
        deflection: f64,
        palette: &crate::ViewportSketchPalette,
        selected: &crate::ViewportSketchSelection,
    ) -> Result<Self, String> {
        let mut result = Self {
            source: Some((source.to_vec(), deflection)),
            palette: palette.clone(),
            selected: selected.clone(),
            ..Self::default()
        };
        for sketch in source {
            result.append_sketch(viewer, sketch, deflection)?;
        }
        Ok(result)
    }
    pub(super) fn show(&self) {
        let hidden = self
            .replaced_text
            .and_then(|id| self.text_structure_index(id));
        for (index, structure) in self.structures.iter().enumerate() {
            if Some(index) != hidden {
                structure.0.display();
            }
        }
    }
    fn append_sketch(
        &mut self,
        viewer: &V3dViewer,
        sketch: &ViewportSketchDisplay,
        deflection: f64,
    ) -> Result<(), String> {
        self.declines.extend(
            sketch
                .text_declines
                .iter()
                .map(|decline| display_decline(sketch, decline.entity, decline.cause.clone())),
        );
        let report = sample_sketch_display(
            &sketch.geometry,
            SketchSamplingOptionsV1 {
                working_scale: sketch.working_scale,
                deflection,
                maximum_curve_points: 4096,
            },
        )?;
        self.declines.extend(
            report
                .declines
                .into_iter()
                .map(|decline| display_decline(sketch, decline.entity, decline.cause)),
        );
        let marked = report
            .center_markers
            .iter()
            .map(|point| point.id)
            .chain(report.entities.iter().map(|entity| entity.entity))
            .collect::<std::collections::BTreeSet<_>>();
        for point in sketch
            .geometry
            .points()
            .iter()
            .filter(|point| {
                !marked.contains(&point.id)
                    && self.selected.entities.contains(&(sketch.sketch, point.id))
            })
            .copied()
            .collect::<Vec<_>>()
        {
            self.append_marker(viewer, sketch, point);
        }
        for point in report.center_markers {
            self.append_marker(viewer, sketch, point);
        }
        for entity in report.entities {
            self.append_entity(viewer, sketch, &entity);
        }
        for block in &sketch.blocks {
            self.append_block(viewer, sketch, block, deflection);
        }
        self.append_spline_handles(viewer, sketch);
        self.append_spline_polygons(viewer, sketch);
        self.append_curvature(viewer, sketch);
        Ok(())
    }
    fn append_marker(
        &mut self,
        viewer: &V3dViewer,
        sketch: &ViewportSketchDisplay,
        point: oblikovati_model::sketch::SketchPoint2D,
    ) {
        let entity = SketchDisplayEntity {
            entity: point.id,
            construction: false,
            centerline: false,
            primitive: SketchDisplayPrimitive::Point(point.position),
        };
        self.append_entity(viewer, sketch, &entity);
    }
    fn append_entity(
        &mut self,
        viewer: &V3dViewer,
        sketch: &ViewportSketchDisplay,
        entity: &SketchDisplayEntity,
    ) {
        let text = matches!(entity.primitive, SketchDisplayPrimitive::GlyphEdges(_))
            .then_some((sketch.sketch, entity.entity));
        self.append_entity_for(viewer, sketch, entity, entity.entity, None, None, text);
    }
    #[allow(clippy::too_many_arguments)]
    fn append_entity_for(
        &mut self,
        viewer: &V3dViewer,
        sketch: &ViewportSketchDisplay,
        entity: &SketchDisplayEntity,
        identity: oblikovati_model::sketch::SketchEntityId,
        instance_color: Option<&oblikovati_api::types::Color>,
        block_override: Option<entity_style::BlockLineOverride<'_>>,
        text: Option<SketchTextIdentity>,
    ) {
        if matches!(&entity.primitive, SketchDisplayPrimitive::GlyphEdges(edges) if edges.is_empty())
        {
            return;
        }
        let selected = self.selected.sketches.contains(&sketch.sketch)
            || self.selected.entities.contains(&(sketch.sketch, identity))
            || self
                .selected
                .related_entities
                .contains(&(sketch.sketch, identity));
        let text_color = text
            .and_then(|_| sketch.geometry.text(entity.entity).ok())
            .map(|text| {
                if text.geometry_path.is_some() {
                    Ok(geometry_text_color(&text.style))
                } else {
                    sketch_text_color(&text.style)
                }
            })
            .transpose();
        let text_color = match text_color {
            Ok(color) => color.flatten(),
            Err(cause) => {
                self.declines.push(display_decline(sketch, identity, cause));
                return;
            }
        };
        let show_format = !self.selected.formats_hidden;
        let color = entity_style::entity_color_for(
            sketch,
            entity.entity,
            selected,
            text.is_some(),
            instance_color.or(text_color),
            &self.palette,
            show_format,
        );
        match build_entity_styled(
            viewer,
            sketch,
            entity,
            &color,
            show_format,
            block_override,
            false,
        ) {
            Ok(structure) => {
                if let Some((sketch_id, entity_id)) = text {
                    self.text_structures
                        .insert((sketch_id.0, entity_id), self.structures.len());
                }
                self.structures.push(structure);
            }
            Err(cause) => self.declines.push(display_decline(sketch, identity, cause)),
        }
    }
    fn text_structure_index(&self, (sketch, entity): SketchTextIdentity) -> Option<usize> {
        self.text_structures.get(&(sketch.0, entity)).copied()
    }

    pub(super) fn replace_text(&mut self, target: Option<SketchTextIdentity>) -> bool {
        if target == self.replaced_text {
            return false;
        }
        if let Some(index) = target.and_then(|text| self.text_structure_index(text)) {
            self.structures[index].0.erase();
        }
        if let Some(index) = self
            .replaced_text
            .and_then(|text| self.text_structure_index(text))
        {
            self.structures[index].0.display();
        }
        self.replaced_text = target;
        true
    }

    pub(super) fn clear(&mut self) {
        self.structures.clear();
        self.text_structures.clear();
        self.declines.clear();
        self.source = None;
    }
}
#[cfg(test)]
fn entity_color(
    sketch: &ViewportSketchDisplay,
    entity: oblikovati_model::sketch::SketchEntityId,
    selected: bool,
    is_text: bool,
    instance_color: Option<&oblikovati_api::types::Color>,
    palette: &crate::ViewportSketchPalette,
) -> Rgba {
    entity_style::entity_color_for(
        sketch,
        entity,
        selected,
        is_text,
        instance_color,
        palette,
        true,
    )
}
pub(super) fn sketch_text_color(
    style: &oblikovati_api::types::SketchTextStyle,
) -> Result<Option<&oblikovati_api::types::Color>, String> {
    let runs = style.formatting_runs.as_deref().unwrap_or_default();
    oblikovati_model::sketch::uniform_sketch_text_color(&style.content, runs)
        .ok_or_else(|| "sketch text color: expected one color until per-run glyph layout is available (Martensite #576)".into())
}

fn geometry_text_color(
    style: &oblikovati_api::types::SketchTextStyle,
) -> Option<&oblikovati_api::types::Color> {
    let runs = style.formatting_runs.as_deref().unwrap_or_default();
    oblikovati_model::sketch::uniform_sketch_text_color(&style.content, runs)
        .unwrap_or_else(|| runs.iter().find_map(|run| run.color.as_deref()))
}

pub(super) fn api_color(color: &oblikovati_api::types::Color) -> Rgba {
    Rgba {
        r: f32::from(color.r) / 255.0,
        g: f32::from(color.g) / 255.0,
        b: f32::from(color.b) / 255.0,
        a: color.opacity as f32,
    }
}
pub(super) fn build_entity(
    viewer: &V3dViewer,
    sketch: &ViewportSketchDisplay,
    entity: &SketchDisplayEntity,
    color: &Rgba,
    transient: bool,
) -> Result<SketchStructure, String> {
    build_entity_styled(viewer, sketch, entity, color, true, None, transient)
}
fn build_entity_styled(
    viewer: &V3dViewer,
    sketch: &ViewportSketchDisplay,
    entity: &SketchDisplayEntity,
    color: &Rgba,
    show_format: bool,
    block_override: Option<entity_style::BlockLineOverride<'_>>,
    transient: bool,
) -> Result<SketchStructure, String> {
    let kind =
        entity_style::entity_line_style_with_override(sketch, entity, show_format, block_override);
    let width =
        entity_style::entity_line_width_with_override(sketch, entity, show_format, block_override);
    match &entity.primitive {
        SketchDisplayPrimitive::Point(point) => {
            // Circle and arc centers read as center points whether or not a role was saved.
            let cross = sketch.geometry.is_center_point(entity.entity)
                || sketch.geometry.is_implicit_circular_center(entity.entity);
            let glyph = super::sketch_marker::SketchPointGlyph::from_center_role(cross);
            if let Some(cyl) = sketch.wrapped_cylinder {
                sketch_structure::point_3d(
                    viewer,
                    super::sketch_vertices::wrapped_display_point(cyl, *point),
                    glyph,
                    color,
                    transient,
                )
            } else {
                sketch_structure::point(viewer, sketch.plane, *point, glyph, color, transient)
            }
        }
        SketchDisplayPrimitive::Curve(points) => {
            if let Some(cyl) = sketch.wrapped_cylinder {
                let wrapped = super::sketch_vertices::wrapped_display_polyline(cyl, points);
                sketch_structure::curve_paths_3d_styled(
                    viewer,
                    &[wrapped],
                    color,
                    kind,
                    width,
                    transient,
                )
            } else {
                sketch_structure::curve_styled(
                    viewer,
                    sketch.plane,
                    points,
                    color,
                    kind,
                    width,
                    transient,
                )
            }
        }
        SketchDisplayPrimitive::GlyphEdges(edges) => {
            if let Some(cyl) = sketch.wrapped_cylinder {
                let wrapped: Vec<Vec<[f64; 3]>> = edges
                    .iter()
                    .map(|edge| super::sketch_vertices::wrapped_display_polyline(cyl, edge))
                    .collect();
                sketch_structure::curve_paths_3d_styled(
                    viewer, &wrapped, color, kind, width, transient,
                )
            } else {
                sketch_structure::curve_paths_styled(
                    viewer,
                    sketch.plane,
                    edges,
                    color,
                    kind,
                    width,
                    transient,
                )
            }
        }
    }
}
impl super::RenderView {
    pub(crate) fn sketch_display(
        &mut self,
        source: &[ViewportSketchDisplay],
    ) -> Result<bool, String> {
        let deflection = self.sketch_deflection()?;
        if self.sketches.matches(
            source,
            deflection,
            &self.sketch_palette,
            &self.sketch_selection,
        ) {
            return Ok(false);
        }
        let hover = self.sketch_hover_for_source(source)?;
        let changed = self.sketches.submit(
            &self.viewer,
            source,
            deflection,
            &self.sketch_palette,
            &self.sketch_selection,
        )?;
        self.replace_sketch_hover(hover);
        Ok(changed)
    }
    pub(crate) fn refresh_sketch_display(&mut self) -> Result<bool, String> {
        let deflection = self.sketch_deflection()?;
        let Some((source, previous)) = self.sketches.source.as_ref() else {
            return Ok(false);
        };
        if *previous == deflection {
            return Ok(false);
        }
        let source = source.clone();
        self.sketches.submit(
            &self.viewer,
            &source,
            deflection,
            &self.sketch_palette,
            &self.sketch_selection,
        )
    }
    pub(crate) fn sketch_declines(&self) -> &[ViewportSketchDecline] {
        &self.sketches.declines
    }
}

use martensite_tkservice::graphic3d::Graphic3dStructureSource;

fn display_decline(
    sketch: &ViewportSketchDisplay,
    entity: oblikovati_model::sketch::SketchEntityId,
    cause: String,
) -> ViewportSketchDecline {
    ViewportSketchDecline {
        sketch: sketch.sketch,
        entity,
        cause,
    }
}

#[cfg(test)]
#[path = "sketch_display/role_style_tests.rs"]
mod role_style_tests;
