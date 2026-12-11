// SPDX-License-Identifier: GPL-2.0-only
//! Transient hover prehighlight and region/loop picking for Extrude profile selection.
use oblikovati_automation::PartUpdateAccess;
use oblikovati_gui::{GuiExtrudeProfileHit, GuiExtrudeProfileHover, GuiExtrudeProfilePick};
use oblikovati_martensite::SketchProfilePickTarget;
use oblikovati_model::sketch_presentation::{ViewportSketchFeedback, ViewportSketchHover};
use oblikovati_viewport::{ViewportScene, ViewportTriangle};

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

impl_desktop_owner! {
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
        let session = self.workspace_session(pick.document)?;
        if session.generation() != pick.generation || session.in_transaction() {
            return Ok(false);
        }
        let candidates = ordered_visible_profile_sketches(session.snapshot(), pick.sketch);
        let Some((matched_sketch, target)) = find_first_matching_profile(
            session.snapshot(),
            &datums,
            (&candidates, pick.sketch),
            |source| {
                oblikovati_martensite::pick_sketch_profile(
                    source,
                    backend.0,
                    line,
                    perimeter_tolerance,
                )
            },
        )?
        else {
            return Ok(false);
        };
        let regions = region_indices_i32(&target)?;
        self.extrusion_profile_pick = Some(GuiExtrudeProfileHit {
            pick: GuiExtrudeProfilePick {
                sketch: matched_sketch,
                ..pick
            },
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
            && prev.pixel == pixel
        {
            return Ok(loop_hover_feedback(prev.sketch, &prev.loop_curves));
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
        let session = self.workspace_session(pick.document)?;
        if session.generation() != pick.generation || session.in_transaction() {
            self.clear_extrude_profile_hover();
            return Ok(None);
        }
        let candidates = ordered_visible_profile_sketches(session.snapshot(), pick.sketch);
        let Some((matched_sketch, (target, display_tris))) = find_first_matching_profile(
            session.snapshot(),
            &datums,
            (&candidates, pick.sketch),
            |source| {
                oblikovati_martensite::pick_sketch_profile_with_triangles(
                    source,
                    backend.0,
                    line,
                    perimeter_tolerance,
                    crate::part_scene::DISPLAY_MESH,
                )
            },
        )?
        else {
            self.clear_extrude_profile_hover();
            return Ok(None);
        };
        let regions = region_indices_i32(&target)?;
        let loop_curves = match target {
            SketchProfilePickTarget::Loop { curves, .. } => curves,
            SketchProfilePickTarget::Region { .. } => Vec::new(),
        };
        let feedback = loop_hover_feedback(matched_sketch, &loop_curves);
        let unchanged = self.extrusion_profile_hover.as_ref().is_some_and(|prev| {
            prev.document == pick.document
                && prev.generation == pick.generation
                && prev.sketch == matched_sketch
                && prev.regions == regions
                && prev.loop_curves == loop_curves
        });
        if unchanged {
            if let Some(prev) = self.extrusion_profile_hover.as_mut() {
                prev.pixel = pixel;
            }
            return Ok(feedback);
        }
        self.extrusion_profile_hover = Some(ExtrusionProfileHover {
            document: pick.document,
            generation: pick.generation,
            sketch: matched_sketch,
            pixel,
            regions,
            loop_curves,
            scene: ViewportScene {
                background: [0., 0., 1.],
                triangles: prehighlight_triangles(display_tris),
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

fn ordered_visible_profile_sketches(
    snapshot: &oblikovati_model::history::DocumentSnapshot,
    primary: oblikovati_model::document_sketch::DocumentSketchId,
) -> Vec<oblikovati_model::document_sketch::DocumentSketchId> {
    let mut ordered = Vec::new();
    let eligible = |sketch: &oblikovati_model::document_sketch::PlacedSketch| {
        sketch.visible() && !sketch.geometry().profile_curve_ids().is_empty()
    };
    if snapshot.sketches.get(primary).is_ok_and(eligible) {
        ordered.push(primary);
    }
    append_visible_sketches(snapshot, true, &mut ordered);
    append_visible_sketches(snapshot, false, &mut ordered);
    ordered
}

fn append_visible_sketches(
    snapshot: &oblikovati_model::history::DocumentSnapshot,
    want_unconsumed: bool,
    ordered: &mut Vec<oblikovati_model::document_sketch::DocumentSketchId>,
) {
    for sketch in snapshot.sketches.sketches().iter().rev() {
        let eligible = sketch.visible() && !sketch.geometry().profile_curve_ids().is_empty();
        let unconsumed = snapshot
            .work_geometry
            .sketch_consumers(sketch.id())
            .next()
            .is_none();
        if eligible && unconsumed == want_unconsumed && !ordered.contains(&sketch.id()) {
            ordered.push(sketch.id());
        }
    }
}

fn find_first_matching_profile<T>(
    snapshot: &oblikovati_model::history::DocumentSnapshot,
    datums: &oblikovati_model::feature::work_geometry::WorkGeometryEvaluation,
    (candidates, primary): (
        &[oblikovati_model::document_sketch::DocumentSketchId],
        oblikovati_model::document_sketch::DocumentSketchId,
    ),
    mut pick_one: impl FnMut(
        oblikovati_model::history::ResolvedDocumentSketch<'_>,
    ) -> Result<Option<T>, oblikovati_martensite::EvaluationFailure>,
) -> Result<Option<(oblikovati_model::document_sketch::DocumentSketchId, T)>, String> {
    let mut primary_error = None;
    for &sketch_id in candidates {
        let source = match snapshot.require_converged_resolved_sketch_with_datums(sketch_id, datums)
        {
            Ok(source) => source,
            Err(cause) => {
                if sketch_id == primary {
                    primary_error = Some(cause.to_string());
                }
                continue;
            }
        };
        match pick_one(source) {
            Ok(Some(found)) => return Ok(Some((sketch_id, found))),
            Ok(None) => {}
            Err(cause) if sketch_id == primary => primary_error = Some(cause.to_string()),
            Err(_) => {}
        }
    }
    match primary_error {
        Some(cause) => Err(cause),
        None => Ok(None),
    }
}

fn region_indices_i32(target: &SketchProfilePickTarget) -> Result<Vec<i32>, String> {
    target
        .region_indices()
        .into_iter()
        .map(|index| i32::try_from(index).map_err(|cause| cause.to_string()))
        .collect()
}

fn loop_hover_feedback(
    sketch: oblikovati_model::document_sketch::DocumentSketchId,
    loop_curves: &[oblikovati_model::sketch::SketchEntityId],
) -> Option<ViewportSketchFeedback> {
    (!loop_curves.is_empty()).then(|| {
        ViewportSketchFeedback::Entities(ViewportSketchHover {
            sketch,
            entities: loop_curves.to_vec(),
        })
    })
}

fn prehighlight_triangles(
    display_tris: Vec<oblikovati_martensite::DisplayTriangle>,
) -> Vec<ViewportTriangle> {
    display_tris
        .into_iter()
        .map(|tri| ViewportTriangle {
            positions: tri
                .positions
                .map(|p| [p[0] as f32, p[1] as f32, p[2] as f32]),
            normals: tri
                .normals
                .map(|ns| ns.map(|n| [n[0] as f32, n[1] as f32, n[2] as f32])),
            color: PROFILE_HOVER_PREHIGHLIGHT,
            face_index: None,
        })
        .collect()
}
