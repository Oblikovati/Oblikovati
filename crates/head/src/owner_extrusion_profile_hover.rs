// SPDX-License-Identifier: GPL-2.0-only
//! Transient hover prehighlight and region/loop picking for Extrude profile selection.
use super::super::*;
use oblikovati_automation::PartUpdateAccess;
use oblikovati_gui::{GuiExtrudeProfileHit, GuiExtrudeProfileHover, GuiExtrudeProfilePick};
use oblikovati_martensite::SketchProfilePickTarget;
use oblikovati_viewport::{
    ViewportScene, ViewportSketchFeedback, ViewportSketchHover, ViewportTriangle,
};

/// Translucent green prehighlight fill for hovered sketch profile regions.
pub(crate) const PROFILE_HOVER_PREHIGHLIGHT: [f32; 4] = [34. / 255., 197. / 255., 94. / 255., 0.35];

pub(in crate::owner) struct ExtrusionProfileHover {
    pub(in crate::owner) document: u64,
    pub(in crate::owner) generation: u64,
    pub(in crate::owner) sketch: oblikovati_model::document_sketch::DocumentSketchId,
    pub(in crate::owner) pixel: [i32; 2],
    pub(in crate::owner) regions: Vec<i32>,
    pub(in crate::owner) loop_curves: Vec<oblikovati_model::sketch::SketchEntityId>,
    pub(in crate::owner) scene: ViewportScene,
}

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn select_extrude_profile(
        &mut self,
        pick: GuiExtrudeProfilePick,
        line: [[f64; 3]; 2],
        perimeter_tolerance: f64,
        toggle: bool,
    ) -> Result<bool, String> {
        self.extrusion_profile_pick = None;
        self.clear_extrude_profile_hover();
        if self.files.workspace().active_document() != Some(pick.document) {
            return Ok(false);
        }
        let Some(backend) = &self.extrusion_access else {
            return Ok(false);
        };
        let datums = self
            .part_scenes
            .datum_evaluation(&mut self.files, pick.document)?;
        let session = self
            .files
            .workspace()
            .session(pick.document)
            .map_err(|cause| cause.to_string())?;
        if session.generation() != pick.generation || session.in_transaction() {
            return Ok(false);
        }
        let source = session
            .snapshot()
            .require_converged_resolved_sketch_with_datums(pick.sketch, &datums)
            .map_err(|cause| cause.to_string())?;
        if !source.sketch.visible() || source.sketch.geometry().profile_curve_ids().is_empty() {
            return Ok(false);
        }
        let Some(target) = oblikovati_martensite::pick_sketch_profile(
            source,
            backend.0,
            line,
            perimeter_tolerance,
        )
        .map_err(|cause| cause.to_string())?
        else {
            return Ok(false);
        };
        let regions = target
            .region_indices()
            .into_iter()
            .map(|index| i32::try_from(index).map_err(|cause| cause.to_string()))
            .collect::<Result<Vec<_>, _>>()?;
        self.extrusion_profile_pick = Some(GuiExtrudeProfileHit {
            pick,
            regions,
            toggle,
        });
        Ok(true)
    }

    pub(in crate::owner) fn hover_extrude_profile(
        &mut self,
        pick: GuiExtrudeProfilePick,
        line: [[f64; 3]; 2],
        pixel: [i32; 2],
        perimeter_tolerance: f64,
    ) -> Result<Option<ViewportSketchFeedback>, String> {
        if let Some(prev) = self.extrusion_profile_hover.as_ref()
            && prev.document == pick.document
            && prev.generation == pick.generation
            && prev.sketch == pick.sketch
            && prev.pixel == pixel
        {
            return Ok((!prev.loop_curves.is_empty()).then(|| {
                ViewportSketchFeedback::Entities(ViewportSketchHover {
                    sketch: pick.sketch,
                    entities: prev.loop_curves.clone(),
                })
            }));
        }
        if self.files.workspace().active_document() != Some(pick.document) {
            self.clear_extrude_profile_hover();
            return Ok(None);
        }
        let Some(backend) = &self.extrusion_access else {
            self.clear_extrude_profile_hover();
            return Ok(None);
        };
        let datums = self
            .part_scenes
            .datum_evaluation(&mut self.files, pick.document)?;
        let session = self
            .files
            .workspace()
            .session(pick.document)
            .map_err(|cause| cause.to_string())?;
        if session.generation() != pick.generation || session.in_transaction() {
            self.clear_extrude_profile_hover();
            return Ok(None);
        }
        let source = session
            .snapshot()
            .require_converged_resolved_sketch_with_datums(pick.sketch, &datums)
            .map_err(|cause| cause.to_string())?;
        if !source.sketch.visible() || source.sketch.geometry().profile_curve_ids().is_empty() {
            self.clear_extrude_profile_hover();
            return Ok(None);
        }
        let Some((target, display_tris)) =
            oblikovati_martensite::pick_sketch_profile_with_triangles(
                source,
                backend.0,
                line,
                perimeter_tolerance,
                crate::part_scene::DISPLAY_MESH,
            )
            .map_err(|cause| cause.to_string())?
        else {
            self.clear_extrude_profile_hover();
            return Ok(None);
        };
        let regions = target
            .region_indices()
            .into_iter()
            .map(|index| i32::try_from(index).map_err(|cause| cause.to_string()))
            .collect::<Result<Vec<_>, _>>()?;
        let loop_curves = match target {
            SketchProfilePickTarget::Loop { curves, .. } => curves,
            SketchProfilePickTarget::Region { .. } => Vec::new(),
        };
        let feedback = (!loop_curves.is_empty()).then(|| {
            ViewportSketchFeedback::Entities(ViewportSketchHover {
                sketch: pick.sketch,
                entities: loop_curves.clone(),
            })
        });
        let unchanged = self.extrusion_profile_hover.as_ref().is_some_and(|prev| {
            prev.document == pick.document
                && prev.generation == pick.generation
                && prev.sketch == pick.sketch
                && prev.regions == regions
                && prev.loop_curves == loop_curves
        });
        if unchanged {
            if let Some(prev) = self.extrusion_profile_hover.as_mut() {
                prev.pixel = pixel;
            }
            return Ok(feedback);
        }
        let triangles = display_tris
            .into_iter()
            .map(|tri| {
                let positions = tri
                    .positions
                    .map(|p| [p[0] as f32, p[1] as f32, p[2] as f32]);
                let normals = tri
                    .normals
                    .map(|ns| ns.map(|n| [n[0] as f32, n[1] as f32, n[2] as f32]));
                ViewportTriangle {
                    positions,
                    normals,
                    color: PROFILE_HOVER_PREHIGHLIGHT,
                    face_index: None,
                }
            })
            .collect();
        self.extrusion_profile_hover = Some(ExtrusionProfileHover {
            document: pick.document,
            generation: pick.generation,
            sketch: pick.sketch,
            pixel,
            regions,
            loop_curves,
            scene: ViewportScene {
                background: [0., 0., 1.],
                triangles,
            },
        });
        self.part_scenes.invalidate_presentation();
        Ok(feedback)
    }

    pub(in crate::owner) fn clear_extrude_profile_hover(&mut self) -> bool {
        if self.extrusion_profile_hover.take().is_some() {
            self.part_scenes.invalidate_presentation();
            return true;
        }
        false
    }

    pub(in crate::owner) fn gui_extrude_profile_hover(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiExtrudeProfileHover> {
        let hover = self.extrusion_profile_hover.as_ref()?;
        (hover.document == document && hover.generation == generation).then(|| {
            GuiExtrudeProfileHover {
                document: hover.document,
                generation: hover.generation,
                sketch: hover.sketch,
                pixel: hover.pixel,
                regions: hover.regions.clone(),
                is_loop: !hover.loop_curves.is_empty(),
            }
        })
    }
}
