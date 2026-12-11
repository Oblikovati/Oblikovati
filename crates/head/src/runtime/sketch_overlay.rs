// SPDX-License-Identifier: GPL-2.0-only
//! Host adapter bridging `oblikovati-sketch` presentation sampling onto pure
//! `oblikovati-viewport` overlay traits (#4308).

use oblikovati_api::types::Rgba;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::{SketchEntityId, SketchPlane},
    sketch_presentation::{
        SketchLineStyle, SketchOverlayPalette, SketchPointStyle, SketchRenderPrimitive,
        hover_still_valid, sample_display_batch, sample_hover_primitives,
        sample_preview_primitives,
    },
};
use oblikovati_viewport::{
    Viewport, ViewportLineStyle, ViewportPlaneFrame, ViewportPointStyle, ViewportSketchOverlay,
    ViewportSketchOverlaySource, ViewportSketchPalette, ViewportSketchPreviewSource,
    ViewportSketchPrimitive, ViewportSketchRenderDecline, ViewportSketchRenderItem,
};

pub use oblikovati_model::sketch_presentation::{
    ViewportSketchBlock, ViewportSketchCurvature, ViewportSketchDecline, ViewportSketchDisplay,
    ViewportSketchFeedback, ViewportSketchHover, ViewportSketchPreview, ViewportSketchSelection,
    WrappedCylinderFrame,
};

/// Host-side controller owning committed sketch display, selection, hover, and preview state
/// and publishing pure sampler objects to `Viewport`.
#[derive(Default)]
pub struct HeadSketchOverlayController {
    sketches: Vec<ViewportSketchDisplay>,
    selection: ViewportSketchSelection,
    hover: Option<ViewportSketchFeedback>,
    preview: Option<ViewportSketchPreview>,
    overlay_revision: u64,
    preview_revision: u64,
}

impl HeadSketchOverlayController {
    /// Update committed sketch layers while validating and preserving active hover feedback.
    ///
    /// Example: `controller.set_display(&mut view, &sketches)?`
    pub fn set_display(
        &mut self,
        view: &mut Viewport,
        sketches: &[ViewportSketchDisplay],
    ) -> Result<bool, String> {
        let same = self.sketches == sketches;
        let next_hover = if same {
            self.hover.clone()
        } else {
            self.hover
                .as_ref()
                .filter(|hover| hover_still_valid(sketches, hover))
                .cloned()
        };
        let next_revision = if same {
            self.overlay_revision
        } else {
            self.overlay_revision.wrapping_add(1)
        };
        let source: Option<Box<dyn ViewportSketchOverlaySource>> =
            if sketches.is_empty() && next_hover.is_none() {
                None
            } else {
                Some(Box::new(OverlaySampler {
                    revision: next_revision,
                    sketches: sketches.to_vec(),
                    selection: self.selection.clone(),
                    hover: next_hover.clone(),
                }))
            };
        let changed = view.set_sketch_overlay_source(source)?;
        if !same {
            self.sketches = sketches.to_vec();
            self.hover = next_hover;
            self.overlay_revision = next_revision;
        }
        Ok(changed)
    }

    /// Update sketch selection highlights atomically; unchanged normalized selections are no-ops.
    ///
    /// Example: `controller.set_selection(&mut view, &selection)?`
    pub fn set_selection(
        &mut self,
        view: &mut Viewport,
        selected: &ViewportSketchSelection,
    ) -> Result<bool, String> {
        let _ = view.sketch_overlay_declines()?;
        let normalized = selected.normalized();
        if self.selection == normalized {
            return Ok(false);
        }
        let next_revision = self.overlay_revision.wrapping_add(1);
        let source = OverlaySampler {
            revision: next_revision,
            sketches: self.sketches.clone(),
            selection: normalized.clone(),
            hover: self.hover.clone(),
        };
        let changed = view.set_sketch_overlay_source(Some(Box::new(source)))?;
        self.selection = normalized;
        self.overlay_revision = next_revision;
        Ok(changed)
    }

    /// Update transient sketch pointer feedback without altering committed selection.
    ///
    /// Example: `controller.set_feedback(&mut view, None)?`
    pub fn set_feedback(
        &mut self,
        view: &mut Viewport,
        feedback: Option<&ViewportSketchFeedback>,
    ) -> Result<bool, String> {
        let _ = view.sketch_overlay_declines()?;
        if self.hover.as_ref() == feedback {
            return Ok(false);
        }
        let next_hover = feedback.cloned();
        let next_revision = self.overlay_revision.wrapping_add(1);
        let source = OverlaySampler {
            revision: next_revision,
            sketches: self.sketches.clone(),
            selection: self.selection.clone(),
            hover: next_hover.clone(),
        };
        let changed = view.set_sketch_overlay_source(Some(Box::new(source)))?;
        self.hover = next_hover;
        self.overlay_revision = next_revision;
        Ok(changed)
    }

    /// Convenience wrapper for entity-only hover feedback.
    ///
    /// Example: `controller.set_hover(&mut view, hover.as_ref())?`
    pub fn set_hover(
        &mut self,
        view: &mut Viewport,
        hover: Option<&ViewportSketchHover>,
    ) -> Result<bool, String> {
        let feedback = hover.cloned().map(ViewportSketchFeedback::Entities);
        self.set_feedback(view, feedback.as_ref())
    }

    /// Update or clear the transient authoring preview overlay atomically.
    ///
    /// Example: `controller.set_preview(&mut view, preview.as_ref())?`
    pub fn set_preview(
        &mut self,
        view: &mut Viewport,
        preview: Option<&ViewportSketchPreview>,
    ) -> Result<bool, String> {
        let same = self.preview.as_ref() == preview;
        let next_revision = if same {
            self.preview_revision
        } else {
            self.preview_revision.wrapping_add(1)
        };
        let source: Option<Box<dyn ViewportSketchPreviewSource>> = preview.map(|item| {
            Box::new(PreviewSampler {
                revision: next_revision,
                preview: item.clone(),
            }) as Box<dyn ViewportSketchPreviewSource>
        });
        let changed = view.set_sketch_preview_source(source)?;
        if !same {
            self.preview = preview.cloned();
            self.preview_revision = next_revision;
        }
        Ok(changed)
    }

    /// Read current local per-entity declines recorded by the viewport overlay.
    ///
    /// Example: `let declines = controller.declines(&view)?;`
    pub fn declines(&self, view: &Viewport) -> Result<Vec<ViewportSketchDecline>, String> {
        Ok(view
            .sketch_overlay_declines()?
            .iter()
            .map(|decline| ViewportSketchDecline {
                sketch: DocumentSketchId(decline.sketch),
                entity: SketchEntityId(decline.entity),
                cause: decline.cause.clone(),
            })
            .collect())
    }
}

struct OverlaySampler {
    revision: u64,
    sketches: Vec<ViewportSketchDisplay>,
    selection: ViewportSketchSelection,
    hover: Option<ViewportSketchFeedback>,
}

impl ViewportSketchOverlaySource for OverlaySampler {
    fn revision(&self) -> u64 {
        self.revision
    }

    fn sample_display(
        &self,
        deflection: f64,
        palette: &ViewportSketchPalette,
    ) -> Result<ViewportSketchOverlay, String> {
        let sketch_palette = to_sketch_palette(palette);
        let batch =
            sample_display_batch(&self.sketches, deflection, &sketch_palette, &self.selection)?;
        Ok(ViewportSketchOverlay {
            items: batch
                .items
                .into_iter()
                .map(|item| ViewportSketchRenderItem {
                    entity_key: item.entity_key,
                    is_text: item.is_text,
                    primitive: to_viewport_primitive(item.primitive),
                })
                .collect(),
            declines: batch
                .declines
                .into_iter()
                .map(|decline| ViewportSketchRenderDecline {
                    sketch: decline.sketch.0,
                    entity: decline.entity.0,
                    cause: decline.cause,
                })
                .collect(),
        })
    }

    fn sample_hover(
        &self,
        deflection: f64,
        palette: &ViewportSketchPalette,
    ) -> Result<Vec<ViewportSketchPrimitive>, String> {
        let sketch_palette = to_sketch_palette(palette);
        let primitives = sample_hover_primitives(
            &self.sketches,
            self.hover.as_ref(),
            deflection,
            &sketch_palette,
        )?;
        Ok(primitives.into_iter().map(to_viewport_primitive).collect())
    }
}

struct PreviewSampler {
    revision: u64,
    preview: ViewportSketchPreview,
}

impl ViewportSketchPreviewSource for PreviewSampler {
    fn revision(&self) -> u64 {
        self.revision
    }

    fn sample_preview(
        &self,
        deflection: f64,
        color: &Rgba,
    ) -> Result<Vec<ViewportSketchPrimitive>, String> {
        let primitives = sample_preview_primitives(&self.preview, deflection, color)?;
        Ok(primitives.into_iter().map(to_viewport_primitive).collect())
    }

    fn replaced_text(&self) -> Option<(u64, u64)> {
        self.preview
            .replaced_text()
            .map(|(sketch, entity)| (sketch.0, entity.0))
    }
}

fn to_sketch_palette(palette: &ViewportSketchPalette) -> SketchOverlayPalette {
    SketchOverlayPalette {
        geometry: palette.geometry().clone(),
        fully_constrained: palette.fully_constrained().clone(),
        over_constrained: palette.over_constrained().clone(),
        construction: palette.construction().clone(),
        projected: palette.projected().clone(),
        preview: palette.preview().clone(),
        selected: palette.selected().clone(),
        candidate: palette.candidate().clone(),
        curvature: palette.curvature().clone(),
    }
}

fn to_plane_frame(plane: SketchPlane) -> ViewportPlaneFrame {
    let recipe = plane.recipe();
    ViewportPlaneFrame::from_axes(recipe.origin, recipe.x_axis, recipe.y_axis, plane.normal())
}

fn to_line_style(style: SketchLineStyle) -> ViewportLineStyle {
    match style {
        SketchLineStyle::Solid => ViewportLineStyle::Solid,
        SketchLineStyle::Dash => ViewportLineStyle::Dash,
        SketchLineStyle::Dot => ViewportLineStyle::Dot,
        SketchLineStyle::DotDash => ViewportLineStyle::DotDash,
    }
}

fn to_point_style(style: SketchPointStyle) -> ViewportPointStyle {
    match style {
        SketchPointStyle::Dot => ViewportPointStyle::Dot,
        SketchPointStyle::Cross => ViewportPointStyle::Cross,
    }
}

fn to_viewport_primitive(primitive: SketchRenderPrimitive) -> ViewportSketchPrimitive {
    match primitive {
        SketchRenderPrimitive::Point2D {
            plane,
            position,
            style,
            color,
            transient,
        } => ViewportSketchPrimitive::Point2D {
            plane: to_plane_frame(plane),
            position,
            style: to_point_style(style),
            color,
            transient,
        },
        SketchRenderPrimitive::Point3D {
            position,
            style,
            color,
            transient,
        } => ViewportSketchPrimitive::Point3D {
            position,
            style: to_point_style(style),
            color,
            transient,
        },
        SketchRenderPrimitive::Paths2D {
            plane,
            paths,
            color,
            line_style,
            width,
            transient,
        } => ViewportSketchPrimitive::Paths2D {
            plane: to_plane_frame(plane),
            paths,
            color,
            line_style: to_line_style(line_style),
            width,
            transient,
        },
        SketchRenderPrimitive::Paths3D {
            paths,
            color,
            line_style,
            width,
            transient,
        } => ViewportSketchPrimitive::Paths3D {
            paths,
            color,
            line_style: to_line_style(line_style),
            width,
            transient,
        },
    }
}
