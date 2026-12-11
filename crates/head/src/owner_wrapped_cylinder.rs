// SPDX-License-Identifier: GPL-2.0-only
//! Wrapped cylindrical sketch extrusion preview and live developed-coordinate drag (#4187, #4189).
use super::owner_extrusion_preview::PreviewKind;
use oblikovati_gui::{GuiExtrudeDirection, GuiExtrudePreview};
use oblikovati_martensite::WrappedCylinderSupportInfo;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::sketch_prism::{
        ResolvedWrappedCylinderPrism, SketchPrismOutput, WrappedCylinderExtrudeKind,
    },
    sketch::SketchEntityId,
};
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportKey};

const WRAPPED_POCKET_PREVIEW: [f32; 4] = [0.92, 0.25, 0.22, 0.28];

#[derive(Clone, Copy, Debug)]
pub(super) struct WrappedCylinderPointDrag {
    pub document: u64,
    pub sketch: DocumentSketchId,
    pub point: SketchEntityId,
    pub cylinder: WrappedCylinderSupportInfo,
    pub original: [f64; 2],
    pub last_s: f64,
    pub moved: bool,
}

impl_desktop_owner! {
    /// Create a wrapped sketch on a named cylindrical face with an explicit seam angle (radians) (#4187).
    pub fn start_wrapped_cylinder_sketch_on_face(
        &mut self,
        document: u64,
        face: oblikovati_model::feature::work_plane::WorkPlaneFaceReference,
        seam_angle: f64,
    ) -> Result<DocumentSketchId, String> {
        self.require_browser_document(document)?;
        let wrapped =
            oblikovati_model::document_sketch::WrappedCylinderPlacement::new(face, seam_angle)
                .map_err(|cause| cause.to_string())?;
        if self
            .part_scenes
            .wrapped_cylinder_support(&mut self.files, document, &wrapped)?
            .is_none()
        {
            return Err(format!(
                "wrapped cylinder sketch on face {:?}: expected a cylindrical lateral face",
                wrapped.face().source()
            ));
        }
        self.create_automatic_sketch_for_edit(
            document,
            &oblikovati_model::history::DocumentSketchCreation {
                name: String::new(),
                placement: oblikovati_model::document_sketch::SketchPlacement::WrappedCylinder(
                    wrapped,
                ),
                orientation: None,
                project_origin: false,
            },
        )
    }

    pub(super) fn set_wrapped_cylinder_extrusion_preview(
        &mut self,
        preview: &GuiExtrudePreview,
    ) -> Result<bool, String> {
        let document = preview.document;
        if preview.taper.is_some()
            || preview.reference_extent.is_some()
            || preview.flip_side_to_cut
            || preview.second_distance.is_some()
        {
            return Err(
                "wrapped cylinder extrusion preview: only Distance extent without taper is supported"
                    .into(),
            );
        }
        let kind = match (preview.direction, preview.operation) {
            (GuiExtrudeDirection::Positive, None | Some(oblikovati_gui::declarative::view_models::feature::PrismBoolean::Join)) => {
                WrappedCylinderExtrudeKind::Boss
            }
            (GuiExtrudeDirection::Negative, None | Some(oblikovati_gui::declarative::view_models::feature::PrismBoolean::Cut)) => {
                WrappedCylinderExtrudeKind::Pocket
            }
            (dir, op) => {
                return Err(format!(
                    "wrapped cylinder extrusion preview direction {dir:?} operation {op:?}: expected Positive/Join for boss or Negative (Flipped)/Cut for pocket"
                ));
            }
        };
        let policy = self
            .extrusion_access
            .as_ref()
            .map(|access| access.0)
            .unwrap_or_else(crate::part_scene::resolution_policy::desktop_policy);
        let (depth, primary, additional) = {
            let snapshot = self.workspace_snapshot(document)?;
            let depth = oblikovati_automation::evaluated_extrude_distance(snapshot, &preview.distance)
                .map_err(|cause| cause.to_string())?;
            if !depth.is_finite() || depth <= 0.0 {
                return Err(format!(
                    "wrapped cylinder extrusion depth {depth}: expected a finite positive distance"
                ));
            }
            let regions = oblikovati_martensite::certified_sketch_regions_with_policy(
                snapshot,
                preview.sketch,
                policy,
            )
            .map_err(|cause| cause.to_string())?;
            let index = usize::try_from(preview.profile)
                .map_err(|_| format!("profile index {}: expected non-negative", preview.profile))?;
            let primary = regions
                .get(index)
                .ok_or_else(|| format!("profile index {index}: expected 0..{}", regions.len()))?
                .selection();
            let mut additional = Vec::with_capacity(preview.additional_profiles.len());
            for (slot_idx, &extra) in preview.additional_profiles.iter().enumerate() {
                let extra_idx = usize::try_from(extra)
                    .map_err(|_| format!("profile index {extra}: expected non-negative"))?;
                let sel = regions
                    .get(extra_idx)
                    .ok_or_else(|| {
                        format!("profile index {extra_idx}: expected 0..{}", regions.len())
                    })?
                    .selection();
                additional.push(SketchPrismOutput {
                    slot: (slot_idx + 1) as u32,
                    selection: sel,
                });
            }
            (depth, primary, additional)
        };
        let presentation = {
            let snapshot = self.workspace_snapshot(document)?.clone();
            let (sketch, verification) = snapshot
                .require_converged_wrapped_sketch(preview.sketch)
                .map_err(|cause| cause.to_string())?;
            let support = sketch
                .wrapped_cylinder()
                .ok_or_else(|| "wrapped cylinder preview: expected wrapped sketch".to_string())?;
            let resolved = ResolvedWrappedCylinderPrism {
                sketch,
                verification,
                support,
                selection: &primary,
                additional_outputs: &additional,
                depth,
                kind,
            };
            self.part_scenes
                .preview_wrapped_cylinder_extrusion(&mut self.files, document, resolved, policy)?
        };
        let color = match kind {
            WrappedCylinderExtrudeKind::Boss => crate::part_scene::NEW_SOLID_PREVIEW,
            WrappedCylinderExtrudeKind::Pocket => WRAPPED_POCKET_PREVIEW,
        };
        let scene = crate::part_scene::scene_from_prism(&presentation, [0., 0., 1.], color)?;
        let generation = self.workspace_session(document)?.generation();
        self.extrusion_preview = Some((document, generation, scene, PreviewKind::Additive));
        self.extrusion_handle_axis = None;
        self.extrusion_draft_preview = Some(preview.clone());
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    /// Drag a wrapped cylindrical sketch point along a 3D view ray in developed coordinates (#4187).
    /// When `reference_s` is provided, angular motion across the seam stays continuous.
    pub fn drag_wrapped_sketch_point_on_ray(
        &mut self,
        document: u64,
        sketch: DocumentSketchId,
        point: SketchEntityId,
        ray: [[f64; 3]; 2],
        reference_s: Option<f64>,
    ) -> Result<[f64; 2], String> {
        let wrapped = self
            .workspace_snapshot(document)?
            .sketches
            .get(sketch)
            .map_err(|cause| cause.to_string())?
            .wrapped_cylinder()
            .cloned()
            .ok_or_else(|| format!("sketch {sketch:?}: expected wrapped cylindrical placement"))?;
        let cylinder = self
            .part_scenes
            .wrapped_cylinder_support(&mut self.files, document, &wrapped)?
            .ok_or_else(|| {
                format!("sketch {sketch:?}: cylindrical support face is unavailable or stale")
            })?;
        let current = self
            .workspace_snapshot(document)?
            .sketches
            .get(sketch)
            .map_err(|cause| cause.to_string())?
            .geometry()
            .point(point)
            .map_err(|cause| cause.to_string())?
            .position;
        let hit = cylinder
            .ray_hit_developed(ray, Some(reference_s.unwrap_or(current[0])))
            .ok_or_else(|| "wrapped cylinder drag: view ray missed the cylindrical support".to_string())?;
        self.move_wrapped_point_to(document, sketch, point, hit)?;
        Ok(hit)
    }

    pub(super) fn handle_wrapped_cylinder_drag_event(
        &mut self,
        event: ViewportEvent,
        window: &dyn crate::HeadWindow,
    ) -> Result<bool, String> {
        if let Some(drag) = self.wrapped_cylinder_drag {
            match event {
                ViewportEvent::Input(ViewportInput::Motion { position, .. }) => {
                    let Ok(ray) = window.view_line(position) else {
                        return Ok(true);
                    };
                    if let Some(hit) = drag.cylinder.ray_hit_developed(ray, Some(drag.last_s)) {
                        self.move_wrapped_point_to(drag.document, drag.sketch, drag.point, hit)?;
                        self.wrapped_cylinder_drag = Some(WrappedCylinderPointDrag {
                            last_s: hit[0],
                            moved: true,
                            ..drag
                        });
                    }
                    return Ok(true);
                }
                ViewportEvent::Input(ViewportInput::Button {
                    button: ViewportButton::Left,
                    pressed: false,
                    ..
                }) => {
                    self.wrapped_cylinder_drag = None;
                    return Ok(true);
                }
                ViewportEvent::Input(ViewportInput::Key {
                    key: ViewportKey::Cancel,
                    pressed: true,
                    ..
                })
                | ViewportEvent::Input(ViewportInput::Button {
                    button: ViewportButton::Right,
                    pressed: true,
                    ..
                }) => {
                    self.wrapped_cylinder_drag = None;
                    if drag.moved {
                        self.move_wrapped_point_to(
                            drag.document,
                            drag.sketch,
                            drag.point,
                            drag.original,
                        )?;
                    }
                    return Ok(true);
                }
                _ => return Ok(false),
            }
        }
        let ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position,
            modifiers,
        }) = event
        else {
            return Ok(false);
        };
        if modifiers.shift || modifiers.control || self.sketch_tool.is_some() || window.navigation_active() {
            return Ok(false);
        }
        let Some(edit) = self.active_sketch_edit() else {
            return Ok(false);
        };
        let wrapped = {
            let snapshot = self.workspace_snapshot(edit.document)?;
            match snapshot
                .sketches
                .get(edit.sketch)
                .ok()
                .and_then(|s| s.wrapped_cylinder().cloned())
            {
                Some(wrapped) => wrapped,
                None => return Ok(false),
            }
        };
        let Some(cylinder) =
            self.part_scenes
                .wrapped_cylinder_support(&mut self.files, edit.document, &wrapped)?
        else {
            return Ok(false);
        };
        let Ok(ray) = window.view_line(position) else {
            return Ok(false);
        };
        let Some(hit) = cylinder.ray_hit_developed(ray, None) else {
            return Ok(false);
        };
        let snapshot = self.workspace_snapshot(edit.document)?;
        let sketch = snapshot
            .sketches
            .get(edit.sketch)
            .map_err(|cause| cause.to_string())?;
        let period = std::f64::consts::TAU * cylinder.radius;
        let pick_tol = (cylinder.radius * 0.08).clamp(0.15, 2.0);
        let nearest = sketch
            .geometry()
            .points()
            .iter()
            .filter_map(|pt| {
                let mut ds = pt.position[0] - hit[0];
                ds -= (ds / period).round() * period;
                let dz = pt.position[1] - hit[1];
                let dist = ds.hypot(dz);
                (dist <= pick_tol).then_some((dist, pt.id, pt.position))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, point_id, original)) = nearest else {
            return Ok(false);
        };
        self.wrapped_cylinder_drag = Some(WrappedCylinderPointDrag {
            document: edit.document,
            sketch: edit.sketch,
            point: point_id,
            cylinder,
            original,
            last_s: original[0],
            moved: false,
        });
        Ok(true)
    }

    fn move_wrapped_point_to(
        &mut self,
        document: u64,
        sketch: DocumentSketchId,
        point: SketchEntityId,
        target: [f64; 2],
    ) -> Result<(), String> {
        let current = self
            .workspace_snapshot(document)?
            .sketches
            .get(sketch)
            .map_err(|cause| cause.to_string())?
            .geometry()
            .point(point)
            .map_err(|cause| cause.to_string())?
            .position;
        let delta = [target[0] - current[0], target[1] - current[1]];
        let mut commands = self
            .files
            .commands(document)
            .map_err(|cause| cause.to_string())?;
        commands
            .move_sketch_entities_with_options(
                sketch,
                &[point],
                delta,
                &oblikovati_session::SketchStretchOptions::default(),
            )
            .map_err(|cause| cause.to_string())?;
        Ok(())
    }
}
