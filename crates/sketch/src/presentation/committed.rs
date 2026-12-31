// SPDX-License-Identifier: GPL-2.0-only
//! The committed 2D and 3D sketches of one document state, ready for a viewport (#4308).

use super::curvature::comb_requests;
use super::display::sample_display_batch;
use super::spatial::SpatialStrokes;
use super::types::{
    SketchOverlayPalette, SketchRenderBatch, SketchRenderDecline, ViewportSketchBlock,
    ViewportSketchDisplay, ViewportSketchSelection, WrappedCylinderFrame,
};
use crate::document_sketch::{DocumentSketchId, DocumentSketches, PlacedSketch};
use crate::sketch::{SketchEntityId, SketchPlane, SketchPoint2D};
use oblikovati_api::types::Rgba;
use oblikovati_command_core::{CurvatureCombLook, SketchOverlaySampler};
use oblikovati_parameters::ParameterSheet;
use std::{collections::BTreeSet, sync::Arc};

/// The frame of a sketch, its projected points, and the cylinder of a wrapped sketch.
pub(crate) type ResolvedFrame = (
    SketchPlane,
    Vec<SketchPoint2D>,
    Option<WrappedCylinderFrame>,
);

/// A copy of the geometry, so that a zoom change needs no document access.
#[derive(Debug, Default)]
struct CommittedSketches {
    planar: Vec<ViewportSketchDisplay>,
    spatial: Vec<SpatialStrokes>,
    declines: Vec<SketchRenderDecline>,
    /// Show Format is off: each curve has the look of a curve without a format.
    formats_hidden: bool,
}

impl SketchOverlaySampler for CommittedSketches {
    fn sample(
        &self,
        deflection: f64,
        palette: &SketchOverlayPalette,
    ) -> Result<SketchRenderBatch, String> {
        let shown = ViewportSketchSelection {
            formats_hidden: self.formats_hidden,
            ..Default::default()
        };
        self.sample_with(&shown, deflection, palette)
    }

    fn sample_without_handles(
        &self,
        deflection: f64,
        palette: &SketchOverlayPalette,
    ) -> Result<SketchRenderBatch, String> {
        let hidden = ViewportSketchSelection {
            spline_handles_hidden: true,
            formats_hidden: self.formats_hidden,
            ..Default::default()
        };
        self.sample_with(&hidden, deflection, palette)
    }
}

impl CommittedSketches {
    fn sample_with(
        &self,
        selection: &ViewportSketchSelection,
        deflection: f64,
        palette: &SketchOverlayPalette,
    ) -> Result<SketchRenderBatch, String> {
        let mut batch = sample_display_batch(&self.planar, deflection, palette, selection)?;
        for sketch in &self.spatial {
            sketch.append(deflection, palette, &mut batch);
        }
        batch.declines.extend(self.declines.iter().cloned());
        Ok(batch)
    }
}

impl DocumentSketches {
    /// Capture each visible sketch.
    ///
    /// `resolve` gives the frame of a planar sketch. A sketch without a frame is a decline of the
    /// sampled batch, and the other sketches stay visible. `combs` are the curves that show their
    /// curvature, and the look of their combs.
    pub fn overlay_sampler(
        &self,
        parameters: &ParameterSheet,
        file_name: &str,
        combs: (&BTreeSet<SketchEntityId>, CurvatureCombLook),
        resolve: impl Fn(&PlacedSketch) -> Result<ResolvedFrame, String>,
    ) -> Arc<dyn SketchOverlaySampler> {
        let mut result = CommittedSketches {
            formats_hidden: !self.show_format(),
            ..Default::default()
        };
        for sketch in self.sketches().iter().filter(|sketch| sketch.visible()) {
            self.push_planar_overlay(sketch, parameters, file_name, combs, &resolve, &mut result);
        }
        result.spatial = self.visible_spatial_strokes();
        Arc::new(result)
    }

    fn push_planar_overlay(
        &self,
        sketch: &PlacedSketch,
        parameters: &ParameterSheet,
        file_name: &str,
        combs: (&BTreeSet<SketchEntityId>, CurvatureCombLook),
        resolve: &impl Fn(&PlacedSketch) -> Result<ResolvedFrame, String>,
        result: &mut CommittedSketches,
    ) {
        match resolve(sketch) {
            Ok(frame) => {
                let blocks = self.overlay_blocks(sketch, parameters, file_name, result);
                let mut display = planar_display(sketch, frame, parameters, file_name, blocks);
                display.curvature = comb_requests(sketch.geometry(), combs);
                result.planar.push(display);
            }
            Err(cause) => result.declines.push(whole_sketch(sketch.id(), cause)),
        }
    }

    fn visible_spatial_strokes(&self) -> Vec<SpatialStrokes> {
        self.spatial_sketches()
            .iter()
            .filter(|sketch| sketch.visible())
            .map(SpatialStrokes::capture)
            .collect()
    }

    fn overlay_blocks(
        &self,
        sketch: &PlacedSketch,
        parameters: &ParameterSheet,
        file_name: &str,
        result: &mut CommittedSketches,
    ) -> Vec<ViewportSketchBlock> {
        let mut blocks = Vec::new();
        for instance in sketch.block_instances() {
            match self.build_overlay_block(instance, parameters, file_name) {
                Ok(block) => blocks.push(block),
                Err(cause) => result.declines.push(whole_sketch(sketch.id(), cause)),
            }
        }
        blocks
    }

    fn build_overlay_block(
        &self,
        instance: &crate::document_sketch::SketchBlockInstance,
        parameters: &ParameterSheet,
        file_name: &str,
    ) -> Result<ViewportSketchBlock, String> {
        let definition = self.find_block_definition(instance)?;
        let (geometry, text_declines) = definition
            .geometry()
            .text_display_geometry(parameters, file_name);
        Ok(ViewportSketchBlock {
            instance: instance.clone(),
            geometry,
            text_declines,
            definition_color: definition.color().cloned(),
            definition_line_type: definition.line_type().map(str::to_owned),
            definition_line_weight: definition.line_weight(),
        })
    }

    fn find_block_definition(
        &self,
        instance: &crate::document_sketch::SketchBlockInstance,
    ) -> Result<&crate::document_sketch::SketchBlockDefinition, String> {
        self.block_definitions()
            .iter()
            .find(|item| item.name() == instance.definition())
            .ok_or_else(|| {
                format!(
                    "block instance {}: missing definition {:?}",
                    instance.id().0,
                    instance.definition()
                )
            })
    }
}

fn planar_display(
    sketch: &PlacedSketch,
    frame: ResolvedFrame,
    parameters: &ParameterSheet,
    file_name: &str,
    blocks: Vec<ViewportSketchBlock>,
) -> ViewportSketchDisplay {
    let (plane, projected, wrapped_cylinder) = frame;
    let mut display_data =
        planar_display_geometry(sketch.geometry(), parameters, file_name, &projected);
    mark_projections(sketch, &mut display_data.2);
    assemble_planar_display(
        sketch,
        plane,
        wrapped_cylinder,
        parameters.units().working_scale(),
        blocks,
        display_data,
    )
}

/// A projection is always fully constrained, thus its link is what the color must tell. A conflict
/// stays visible (#4430).
fn mark_projections(
    sketch: &PlacedSketch,
    states: &mut std::collections::BTreeMap<
        SketchEntityId,
        crate::sketch::SketchEntityConstraintState,
    >,
) {
    use crate::sketch::SketchEntityConstraintState as State;
    let links = sketch.geometry_projections().iter();
    for id in links.flat_map(|link| link.points.iter().chain([&link.entity])) {
        if states.get(id) != Some(&State::OverConstrained) {
            states.insert(*id, State::Projected);
        }
    }
}

fn assemble_planar_display(
    sketch: &PlacedSketch,
    plane: SketchPlane,
    wrapped_cylinder: Option<WrappedCylinderFrame>,
    working_scale: f64,
    blocks: Vec<ViewportSketchBlock>,
    display: PlanarDisplayGeometry,
) -> ViewportSketchDisplay {
    build_planar_display(
        sketch,
        (plane, wrapped_cylinder, working_scale),
        blocks,
        display,
    )
}

fn build_planar_display(
    sketch: &PlacedSketch,
    (plane, wrapped_cylinder, working_scale): (SketchPlane, Option<WrappedCylinderFrame>, f64),
    blocks: Vec<ViewportSketchBlock>,
    (geometry, text_declines, entity_states): PlanarDisplayGeometry,
) -> ViewportSketchDisplay {
    ViewportSketchDisplay {
        working_scale,
        sketch: sketch.id(),
        plane,
        geometry,
        text_declines,
        blocks,
        line_color: sketch.line_style().color.map(opaque_color),
        curvature: Vec::new(),
        entity_states,
        wrapped_cylinder,
    }
}

type PlanarDisplayGeometry = (
    crate::sketch::Sketch2D,
    Vec<crate::sketch::SketchTextDisplayDecline>,
    std::collections::BTreeMap<SketchEntityId, crate::sketch::SketchEntityConstraintState>,
);

fn planar_display_geometry(
    source: &crate::sketch::Sketch2D,
    parameters: &ParameterSheet,
    file_name: &str,
    projected: &[crate::sketch::SketchPoint2D],
) -> PlanarDisplayGeometry {
    let (geometry, text_declines) = source.text_display_geometry(parameters, file_name);
    let entity_states = solve_entity_states(source, parameters, projected);
    (geometry, text_declines, entity_states)
}

fn solve_entity_states(
    source: &crate::sketch::Sketch2D,
    parameters: &ParameterSheet,
    projected: &[crate::sketch::SketchPoint2D],
) -> std::collections::BTreeMap<SketchEntityId, crate::sketch::SketchEntityConstraintState> {
    // The states select colours only. A sketch that cannot be solved shows its error elsewhere and
    // keeps the plain geometry colour here.
    source
        .entity_constraint_states(parameters, projected, Default::default())
        .unwrap_or_default()
}

fn whole_sketch(id: DocumentSketchId, cause: String) -> SketchRenderDecline {
    SketchRenderDecline {
        sketch: id.0,
        entity: 0,
        cause,
    }
}

fn opaque_color(channels: [u8; 3]) -> Rgba {
    let [r, g, b] = channels.map(|channel| f32::from(channel) / 255.0);
    Rgba { r, g, b, a: 1.0 }
}
