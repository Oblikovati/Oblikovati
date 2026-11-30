// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch Silhouette Curve dialog state, picking, and commit.
#[path = "owner_spatial_sketch_silhouette_ops.rs"]
mod ops;

pub(in crate::owner) use ops::{
    append_silhouette_preview, append_spatial_silhouette_curves, browser_silhouette_curves,
    clear_other_spatial_tools, collect_solid_faces_and_bounds,
};

use super::super::*;
use oblikovati_gui::GuiSpatialSilhouettePickMode;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::work_axis::WorkAxisReference,
    sketch::SketchEntityId,
    spatial_sketch::{SpatialSketchSilhouetteCurve, compute_silhouette_segments},
};

pub(in crate::owner) type BodyBounds = ([f64; 3], [f64; 3]);

#[derive(Clone, Debug)]
pub(in crate::owner) struct SilhouetteExcludedFace {
    pub key: Vec<u8>,
    pub origin: [f64; 3],
    pub x_axis: [f64; 3],
    pub y_axis: [f64; 3],
    pub segments: Vec<[[f64; 3]; 2]>,
}

#[derive(Default)]
pub(in crate::owner) struct SpatialSilhouetteToolState {
    pub active: bool,
    pub editing: Option<(DocumentSketchId, SketchEntityId)>,
    pub pick_mode: GuiSpatialSilhouettePickMode,
    pub body_name: Option<String>,
    pub body_bounds: Option<([f64; 3], [f64; 3])>,
    pub direction_label: Option<String>,
    pub direction: Option<[f64; 3]>,
    pub exclude_straight_faces: bool,
    pub exclude_internal_faces: bool,
    pub excluded_faces: Vec<SilhouetteExcludedFace>,
    pub update_error: Option<String>,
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
    pub(in crate::owner) fn dispatch_spatial_silhouette_action(
        &mut self,
        document: u64,
        action: &oblikovati_gui::GuiSpatialSketchAction,
    ) -> Option<Result<bool, String>> {
        use oblikovati_gui::GuiSpatialSketchAction as A;
        match action {
            A::OpenSilhouetteCurve => Some(self.open_spatial_silhouette_curve(document)),
            A::EditSilhouetteCurve { sketch, curve } => {
                Some(self.edit_spatial_silhouette_curve(document, *sketch, *curve))
            }
            A::SetSilhouettePickMode(mode) => Some(Ok(self.set_silhouette_pick_mode(*mode))),
            A::PickSilhouetteOriginAxis(axis) => Some(Ok(self.pick_silhouette_origin_axis(*axis))),
            A::ToggleSilhouetteExcludeStraight => {
                Some(Ok(self.toggle_silhouette_exclude_straight()))
            }
            A::ToggleSilhouetteExcludeInternal => {
                Some(Ok(self.toggle_silhouette_exclude_internal()))
            }
            A::CommitSilhouetteCurve { keep_open } => {
                Some(self.commit_spatial_silhouette_curve(document, *keep_open))
            }
            A::CancelSilhouetteCurve => Some(Ok(self.cancel_spatial_silhouette_curve())),
            A::EditSilhouetteAfterError => Some(Ok(self.edit_silhouette_after_error())),
            _ => None,
        }
    }

    fn open_spatial_silhouette_curve(&mut self, document: u64) -> Result<bool, String> {
        let body_info = self.resolve_default_silhouette_body(document)?;
        let st = &mut self.create_features.spatial_sketch.line;
        clear_other_spatial_tools(st);
        st.silhouette.reset_for_sketch();
        st.silhouette.active = true;
        if let Some((name, bounds)) = body_info {
            st.silhouette.body_name = Some(name);
            st.silhouette.body_bounds = Some(bounds);
            st.silhouette.pick_mode = GuiSpatialSilhouettePickMode::Direction;
        } else {
            st.silhouette.pick_mode = GuiSpatialSilhouettePickMode::Body;
        }
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    fn edit_spatial_silhouette_curve(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        curve_id: SketchEntityId,
    ) -> Result<bool, String> {
        let curve = {
            let session = self
                .files
                .workspace()
                .session(document)
                .map_err(|cause| cause.to_string())?;
            session
                .snapshot()
                .sketches
                .spatial(sketch_id)
                .and_then(|s| s.silhouette_curve(curve_id))
                .cloned()
                .ok_or_else(|| format!("silhouette curve {curve_id:?}: not found"))?
        };
        let bounds = self
            .resolve_default_silhouette_body(document)?
            .map(|(_, b)| b);
        let st = &mut self.create_features.spatial_sketch.line;
        clear_other_spatial_tools(st);
        st.silhouette.reset_for_sketch();
        st.silhouette.active = true;
        st.silhouette.editing = Some((sketch_id, curve_id));
        st.silhouette.body_name = Some(curve.body_name);
        st.silhouette.body_bounds = bounds;
        st.silhouette.direction_label = Some(curve.direction_label);
        st.silhouette.direction = Some(curve.direction);
        st.silhouette.exclude_straight_faces = curve.exclude_straight_faces;
        st.silhouette.exclude_internal_faces = curve.exclude_internal_faces;
        st.silhouette.pick_mode = GuiSpatialSilhouettePickMode::Direction;
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    fn set_silhouette_pick_mode(&mut self, mode: GuiSpatialSilhouettePickMode) -> bool {
        let sil = &mut self.create_features.spatial_sketch.line.silhouette;
        if !sil.active || sil.update_error.is_some() {
            return false;
        }
        sil.pick_mode = mode;
        true
    }

    fn pick_silhouette_origin_axis(&mut self, axis: WorkAxisReference) -> bool {
        let sil = &mut self.create_features.spatial_sketch.line.silhouette;
        if !sil.active || sil.update_error.is_some() {
            return false;
        }
        let (label, dir) = match axis {
            WorkAxisReference::OriginX => ("X Axis", [1.0, 0.0, 0.0]),
            WorkAxisReference::OriginY => ("Y Axis", [0.0, 1.0, 0.0]),
            WorkAxisReference::OriginZ => ("Z Axis", [0.0, 0.0, 1.0]),
            WorkAxisReference::Feature(_) => return false,
        };
        sil.direction_label = Some(label.to_owned());
        sil.direction = Some(dir);
        self.part_scenes.invalidate_presentation();
        true
    }

    fn toggle_silhouette_exclude_straight(&mut self) -> bool {
        let sil = &mut self.create_features.spatial_sketch.line.silhouette;
        if !sil.active || sil.update_error.is_some() {
            return false;
        }
        sil.exclude_straight_faces = !sil.exclude_straight_faces;
        true
    }

    fn toggle_silhouette_exclude_internal(&mut self) -> bool {
        let sil = &mut self.create_features.spatial_sketch.line.silhouette;
        if !sil.active || sil.update_error.is_some() {
            return false;
        }
        sil.exclude_internal_faces = !sil.exclude_internal_faces;
        true
    }

    fn cancel_spatial_silhouette_curve(&mut self) -> bool {
        let st = &mut self.create_features.spatial_sketch.line;
        let changed = st.silhouette.active || st.silhouette.update_error.is_some();
        st.silhouette.reset_for_sketch();
        st.pick_cue = None;
        if changed {
            self.part_scenes.invalidate_presentation();
        }
        changed
    }

    fn edit_silhouette_after_error(&mut self) -> bool {
        let sil = &mut self.create_features.spatial_sketch.line.silhouette;
        if sil.update_error.take().is_none() {
            return false;
        }
        sil.active = true;
        self.part_scenes.invalidate_presentation();
        true
    }

    pub(in crate::owner) fn pick_spatial_silhouette_or_curve_on_face(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        ray: [[f64; 3]; 2],
    ) -> Result<Option<bool>, String> {
        if self.create_features.spatial_sketch.line.silhouette.active {
            return self.pick_spatial_silhouette_face(document, ray).map(Some);
        }
        if self
            .create_features
            .spatial_sketch
            .line
            .curve_on_face
            .active
        {
            return self
                .pick_spatial_curve_on_face(document, sketch_id, ray)
                .map(Some);
        }
        Ok(None)
    }

    pub(in crate::owner) fn pick_spatial_silhouette_face(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
    ) -> Result<bool, String> {
        let pick_mode = self
            .create_features
            .spatial_sketch
            .line
            .silhouette
            .pick_mode;
        if pick_mode != GuiSpatialSilhouettePickMode::Faces {
            return Ok(false);
        }
        let allowed = oblikovati_session::selection::SelectionFilter::only([
            oblikovati_session::selection::SelectionKind::Face,
        ]);
        let candidates = self
            .part_scenes
            .part_candidates(&self.files, document, ray, &allowed)?;
        let Ok(Some(picked)) = candidates.resolve_hit(&allowed, &self.ambient_selection, 0.0)
        else {
            return Ok(false);
        };
        let crate::part_scene::pick_candidates::PickTarget::Face(_, key) = picked.target else {
            return Ok(false);
        };
        let face = self.build_excluded_face(document, &key)?;
        let st = &mut self.create_features.spatial_sketch.line;
        if let Some(pos) = st
            .silhouette
            .excluded_faces
            .iter()
            .position(|f| f.key == key)
        {
            st.silhouette.excluded_faces.remove(pos);
        } else {
            st.silhouette.excluded_faces.push(face);
        }
        let count = st.silhouette.excluded_faces.len();
        st.pick_cue = (count > 0).then(|| {
            if count == 1 {
                "1. Face".to_owned()
            } else {
                format!("{count}. Faces")
            }
        });
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    fn commit_spatial_silhouette_curve(
        &mut self,
        document: u64,
        keep_open: bool,
    ) -> Result<bool, String> {
        let Some(sketch_id) = self.active_spatial_sketch_for(document) else {
            return Ok(false);
        };
        let (body_name, direction_label, direction, ex_straight, ex_internal, ex_keys, editing) = {
            let sil = &self.create_features.spatial_sketch.line.silhouette;
            let (Some(body_name), Some(direction_label), Some(direction)) = (
                sil.body_name.clone(),
                sil.direction_label.clone(),
                sil.direction,
            ) else {
                return Ok(false);
            };
            let keys: Vec<Vec<u8>> = sil.excluded_faces.iter().map(|f| f.key.clone()).collect();
            (
                body_name,
                direction_label,
                direction,
                sil.exclude_straight_faces,
                sil.exclude_internal_faces,
                keys,
                sil.editing,
            )
        };
        let (faces, doc_name) = {
            let doc_name = self
                .files
                .document_info(document)
                .map_err(|cause| cause.to_string())?
                .name;
            let workspace = self.files.workspace();
            let session = workspace
                .session(document)
                .map_err(|cause| cause.to_string())?;
            let ident = workspace
                .identity(document)
                .map_err(|cause| cause.to_string())?;
            let (faces, _) = collect_solid_faces_and_bounds(
                self.part_scenes.current(session)?,
                session.history(),
                ident.internal_name,
            )?;
            (faces, doc_name)
        };
        let segments = match compute_silhouette_segments(
            &faces,
            direction,
            ex_straight,
            ex_internal,
            &ex_keys,
        ) {
            Ok(segs) => segs,
            Err(_) => {
                self.create_features
                    .spatial_sketch
                    .line
                    .silhouette
                    .update_error = Some(format!("{doc_name}: Errors occurred during update"));
                self.part_scenes.invalidate_presentation();
                return Ok(true);
            }
        };
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Silhouette Curve", |snapshot, ids| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let mut curves = current.silhouette_curves().to_vec();
                if let Some((_, edit_id)) = editing
                    && let Some(existing) = curves.iter_mut().find(|c| c.id == edit_id)
                {
                    existing.body_name = body_name.clone();
                    existing.direction_label = direction_label.clone();
                    existing.direction = direction;
                    existing.exclude_straight_faces = ex_straight;
                    existing.exclude_internal_faces = ex_internal;
                    existing.excluded_faces = ex_keys.clone();
                    existing.segments = segments.clone();
                } else {
                    let ordinal = curves.iter().map(|c| c.ordinal).max().unwrap_or(0) + 1;
                    let cid = ids
                        .allocate_sketch_entity()
                        .map_err(|cause| cause.to_string())?;
                    curves.push(SpatialSketchSilhouetteCurve {
                        id: cid,
                        ordinal,
                        body_name: body_name.clone(),
                        direction_label: direction_label.clone(),
                        direction,
                        exclude_straight_faces: ex_straight,
                        exclude_internal_faces: ex_internal,
                        excluded_faces: ex_keys.clone(),
                        segments: segments.clone(),
                        construction: false,
                    });
                }
                let updated = current.with_silhouette_curves(curves)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())?;
                Ok::<_, String>(())
            })
            .map_err(|cause| cause.to_string())?;
        let st = &mut self.create_features.spatial_sketch.line;
        st.pick_cue = None;
        if keep_open {
            st.silhouette.direction = None;
            st.silhouette.direction_label = None;
            st.silhouette.excluded_faces.clear();
            st.silhouette.pick_mode = GuiSpatialSilhouettePickMode::Direction;
            st.silhouette.update_error = None;
        } else {
            st.silhouette.reset_for_sketch();
        }
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    fn resolve_default_silhouette_body(
        &mut self,
        document: u64,
    ) -> Result<Option<(String, BodyBounds)>, String> {
        let workspace = self.files.workspace();
        let session = workspace
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let guid = workspace
            .identity(document)
            .map_err(|cause| cause.to_string())?
            .internal_name;
        let eval = self.part_scenes.current(session)?;
        let count = eval.ordered_body_outputs().count();
        if count == 0 {
            return Ok(None);
        }
        let (_, bounds) = collect_solid_faces_and_bounds(eval, session.history(), guid)?;
        let name = if count == 1 {
            "Solid1".to_owned()
        } else {
            return Ok(None);
        };
        Ok(bounds.map(|b| (name, b)))
    }

    fn build_excluded_face(
        &mut self,
        document: u64,
        key: &[u8],
    ) -> Result<SilhouetteExcludedFace, String> {
        let workspace = self.files.workspace();
        let session = workspace
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let guid = workspace
            .identity(document)
            .map_err(|cause| cause.to_string())?
            .internal_name;
        let eval = self.part_scenes.current(session)?;
        for (_, body) in eval.ordered_body_outputs() {
            if let Ok(plane) = body.face_plane(session.history(), guid, key) {
                let recipe = plane.recipe();
                let segments = body
                    .face_outlines(
                        session.history(),
                        guid,
                        Some(key),
                        crate::part_scene::DISPLAY_MESH,
                    )
                    .unwrap_or_default();
                return Ok(SilhouetteExcludedFace {
                    key: key.to_vec(),
                    origin: recipe.origin,
                    x_axis: recipe.x_axis,
                    y_axis: recipe.y_axis,
                    segments,
                });
            }
        }
        Err("silhouette curve: expected a planar face on the selected solid".into())
    }
}
