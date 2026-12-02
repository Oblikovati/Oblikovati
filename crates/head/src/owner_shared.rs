// SPDX-License-Identifier: GPL-2.0-only
//! Shared `DesktopOwner` helpers for workspace access, preview projection, and part feature edits.
#[path = "owner_part_shared.rs"]
pub(in crate::owner) mod part_shared;
use super::*;

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn workspace_session(
        &self,
        document: u64,
    ) -> Result<&oblikovati_session::DocumentSession<O>, String> {
        self.files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())
    }

    pub(in crate::owner) fn workspace_snapshot(
        &self,
        document: u64,
    ) -> Result<&oblikovati_model::history::DocumentSnapshot, String> {
        Ok(self.workspace_session(document)?.snapshot())
    }

    pub(in crate::owner) fn workspace_session_and_guid(
        &self,
        document: u64,
    ) -> Result<
        (
            &oblikovati_session::DocumentSession<O>,
            oblikovati_model::identity::DocumentGuid,
        ),
        String,
    > {
        let workspace = self.files.workspace();
        let session = workspace
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let guid = workspace
            .identity(document)
            .map_err(|cause| cause.to_string())?
            .internal_name;
        Ok((session, guid))
    }

    pub(in crate::owner) fn require_document_generation(
        &self,
        document: u64,
        generation: u64,
        feature: &str,
    ) -> Result<(), String> {
        self.require_browser_document(document)?;
        let session = self.workspace_session(document)?;
        if session.generation() != generation {
            return Err(format!(
                "{feature}: expected the current document generation"
            ));
        }
        Ok(())
    }

    pub(in crate::owner) fn preview_create_feature_scene<E: std::fmt::Display>(
        &self,
        document: u64,
        create: impl FnOnce(
            &mut oblikovati_model::history::DocumentSnapshot,
            &mut oblikovati_model::history::RecipeReservations<'_>,
        ) -> Result<oblikovati_model::feature::FeatureId, E>,
    ) -> Result<oblikovati_viewport::ViewportScene, String> {
        let session = self.workspace_session(document)?;
        let projection = session
            .preview_projected(create, |candidate, id| {
                Ok(self
                    .part_scenes
                    .project_feature_edit(&self.files, document, candidate, id))
            })
            .map_err(|cause| cause.to_string())?;
        projection.map_err(|cause| cause.to_string())
    }

    pub(in crate::owner) fn preview_edit_feature_scene<E: std::fmt::Display>(
        &self,
        document: u64,
        id: oblikovati_model::feature::FeatureId,
        edit: impl FnOnce(
            &mut oblikovati_model::history::DocumentSnapshot,
            &mut oblikovati_model::history::RecipeReservations<'_>,
        ) -> Result<(), E>,
    ) -> Result<oblikovati_viewport::ViewportScene, String> {
        let session = self.workspace_session(document)?;
        let projection = session
            .preview_projected(edit, |candidate, ()| {
                Ok(self
                    .part_scenes
                    .project_feature_edit(&self.files, document, candidate, id))
            })
            .map_err(|cause| cause.to_string())?;
        projection.map_err(|cause| cause.to_string())
    }

    pub(in crate::owner) fn set_replacement_preview(
        &mut self,
        document: u64,
        generation: u64,
        scene: oblikovati_viewport::ViewportScene,
    ) {
        self.extrusion_preview = Some((
            document,
            generation,
            scene,
            super::owner_extrusion_preview::PreviewKind::Replacement,
        ));
        self.part_scenes.invalidate_presentation();
    }

    pub(in crate::owner) fn apply_replacement_preview(
        &mut self,
        document: u64,
        generation: u64,
        preview_hidden: bool,
        scene: Result<oblikovati_viewport::ViewportScene, String>,
    ) -> Result<(), String> {
        match scene {
            Ok(scene) => {
                if preview_hidden {
                    self.clear_extrusion_preview();
                } else {
                    self.set_replacement_preview(document, generation, scene);
                }
                Ok(())
            }
            Err(cause) => {
                self.clear_extrusion_preview();
                Err(cause)
            }
        }
    }

    pub(in crate::owner) fn commit_part_feature_edit<T>(
        &mut self,
        document: u64,
        label: &str,
        edit: impl FnOnce(
            &mut oblikovati_model::history::DocumentSnapshot,
            &mut oblikovati_model::history::RecipeReservations<'_>,
        ) -> Result<T, oblikovati_api::Error>,
    ) -> Result<T, String> {
        oblikovati_automation::edit_part_with_checkpoints(
            &mut self.files,
            &mut self.part_scenes,
            document,
            label,
            edit,
        )
        .map(|(value, _)| value)
        .map_err(|cause| cause.to_string())
    }

    pub(in crate::owner) fn pick_part_hit(
        &self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
        kinds: impl IntoIterator<Item = oblikovati_session::selection::SelectionKind>,
    ) -> Result<Option<crate::part_scene::pick_candidates::PickCandidate>, String> {
        let allowed = oblikovati_session::selection::SelectionFilter::only(kinds);
        let candidates = self
            .part_scenes
            .part_candidates(&self.files, document, ray, &allowed)?;
        Ok(candidates
            .resolve_hit(&allowed, &self.ambient_selection, tolerance.unwrap_or(0.0))
            .ok()
            .flatten())
    }

    pub(in crate::owner) fn mutate_spatial_sketch<T>(
        &mut self,
        document: u64,
        sketch_id: oblikovati_model::document_sketch::DocumentSketchId,
        label: &str,
        edit: impl FnOnce(
            oblikovati_model::spatial_sketch::SpatialSketch,
            &mut oblikovati_model::history::RecipeReservations<'_>,
        )
            -> Result<(oblikovati_model::spatial_sketch::SpatialSketch, T), String>,
    ) -> Result<T, String> {
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run(label, |snapshot, ids| -> Result<T, String> {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let (updated, out) = edit(current, ids)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())?;
                Ok(out)
            })
            .map_err(|cause| cause.to_string())
    }

    pub(in crate::owner) fn try_update_spatial_sketch(
        &mut self,
        document: u64,
        sketch_id: oblikovati_model::document_sketch::DocumentSketchId,
        label: &str,
        edit: impl FnOnce(
            oblikovati_model::spatial_sketch::SpatialSketch,
            &mut oblikovati_model::history::RecipeReservations<'_>,
        )
            -> Result<Option<oblikovati_model::spatial_sketch::SpatialSketch>, String>,
    ) -> Result<bool, String> {
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run(label, |snapshot, ids| -> Result<bool, String> {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let Some(updated) = edit(current, ids)? else {
                    return Ok(false);
                };
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())?;
                Ok(true)
            })
            .map_err(|cause| cause.to_string())
    }

    pub(in crate::owner) fn update_spatial_sketch(
        &mut self,
        document: u64,
        sketch_id: oblikovati_model::document_sketch::DocumentSketchId,
        label: &str,
        edit: impl FnOnce(
            oblikovati_model::spatial_sketch::SpatialSketch,
            &mut oblikovati_model::history::RecipeReservations<'_>,
        ) -> Result<oblikovati_model::spatial_sketch::SpatialSketch, String>,
    ) -> Result<(), String> {
        self.mutate_spatial_sketch(document, sketch_id, label, |current, ids| {
            Ok((edit(current, ids)?, ()))
        })
    }

    pub(in crate::owner) fn edit_active_drawing_sheet(
        &mut self,
        drawing: u64,
        label: &str,
        edit: impl FnOnce(&mut oblikovati_model::drawing::DrawingDocument, usize) -> Result<(), String>,
    ) -> Result<bool, String> {
        self.require_editable_drawing(drawing)?;
        self.files
            .commands(drawing)
            .map_err(|cause| cause.to_string())?
            .run(label, |snapshot, _| -> Result<(), String> {
                let doc = snapshot
                    .drawing
                    .as_mut()
                    .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                let active = doc.active_sheet();
                edit(doc, active)
            })
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }
}

pub(in crate::owner) fn is_cancel_key(event: oblikovati_viewport::ViewportEvent) -> bool {
    use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportKey, ViewportPhysicalKey};
    matches!(
        event,
        ViewportEvent::Input(ViewportInput::Key {
            key: ViewportKey::Cancel,
            pressed: true,
        }) | ViewportEvent::Input(ViewportInput::PhysicalKey {
            key: ViewportPhysicalKey::Escape,
            pressed: true,
            ..
        })
    )
}

pub(in crate::owner) fn sketch_pointer_event(
    event: oblikovati_viewport::ViewportEvent,
) -> Option<([i32; 2], bool)> {
    use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput};
    match event {
        ViewportEvent::Input(ViewportInput::Motion { position, .. }) => Some((position, false)),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position,
            modifiers,
        }) if !modifiers.alt && !modifiers.super_key => Some((position, true)),
        _ => None,
    }
}

pub(in crate::owner) fn collect_selected_sketch_points(
    geometry: &oblikovati_model::sketch::Sketch2D,
    entities: &[oblikovati_model::sketch::SketchEntityId],
) -> (
    std::collections::BTreeSet<oblikovati_model::sketch::SketchEntityId>,
    std::collections::BTreeSet<oblikovati_model::sketch::SketchEntityId>,
) {
    let entity_set: std::collections::BTreeSet<_> = entities.iter().copied().collect();
    let mut points = std::collections::BTreeSet::new();
    let index = geometry.read_index();
    for &entity in entities {
        if geometry.point(entity).is_ok() {
            points.insert(entity);
        }
        if let Ok(entry) = index.entity(entity) {
            points.extend(entry.points());
        }
    }
    (entity_set, points)
}

pub(in crate::owner) fn constraint_blocks_sketch_transform(
    relation: &oblikovati_model::sketch::PlanarConstraint,
    geometry: &oblikovati_model::sketch::Sketch2D,
    entities: &std::collections::BTreeSet<oblikovati_model::sketch::SketchEntityId>,
    points: &std::collections::BTreeSet<oblikovati_model::sketch::SketchEntityId>,
    rigid_rotation: bool,
) -> bool {
    use oblikovati_model::sketch::PlanarConstraint;
    match relation {
        PlanarConstraint::Fix { point, .. } => points.contains(point),
        PlanarConstraint::Ground { points: grounded } => {
            grounded.iter().any(|p| points.contains(&p.id))
        }
        PlanarConstraint::FixCircle { circle, .. } => {
            entities.contains(circle)
                || geometry
                    .circle(*circle)
                    .is_ok_and(|shape| points.contains(&shape.center))
        }
        PlanarConstraint::LineHorizontal { line } | PlanarConstraint::LineVertical { line }
            if rigid_rotation =>
        {
            entities.contains(line)
        }
        PlanarConstraint::EllipseAxisAlignment { ellipse, .. } if rigid_rotation => {
            entities.contains(ellipse)
        }
        PlanarConstraint::Coincident { points: [a, b] } => points.contains(a) ^ points.contains(b),
        PlanarConstraint::Horizontal { points: [a, b] }
        | PlanarConstraint::Vertical { points: [a, b] } => {
            if rigid_rotation {
                points.contains(a) || points.contains(b)
            } else {
                points.contains(a) ^ points.contains(b)
            }
        }
        PlanarConstraint::Lines { lines: [a, b], .. } => {
            entities.contains(a) ^ entities.contains(b)
        }
        PlanarConstraint::PointOnLine { point, line }
        | PlanarConstraint::Midpoint { point, line } => {
            points.contains(point) ^ entities.contains(line)
        }
        PlanarConstraint::PointOnCircularCurve { point, curve } => {
            points.contains(point) ^ entities.contains(curve)
        }
        PlanarConstraint::Concentric { curves: [a, b] }
        | PlanarConstraint::EqualRadius { curves: [a, b] } => {
            entities.contains(a) ^ entities.contains(b)
        }
        PlanarConstraint::LineTangent { line, curve, .. } => {
            entities.contains(line) ^ entities.contains(curve)
        }
        _ => false,
    }
}

pub(in crate::owner) fn encode_hex_key(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}

pub(in crate::owner) fn decode_hex_key(hex: &str) -> Result<Vec<u8>, String> {
    let hex = hex.trim();
    if !hex.len().is_multiple_of(2) {
        return Err(format!("reference key `{hex}`: expected even hex length"));
    }
    let mut bytes = Vec::with_capacity(hex.len() / 2);
    for pair in hex.as_bytes().as_chunks::<2>().0 {
        let text = std::str::from_utf8(pair).map_err(|cause| cause.to_string())?;
        let byte = u8::from_str_radix(text, 16)
            .map_err(|cause| format!("reference key `{hex}`: {cause}"))?;
        bytes.push(byte);
    }
    Ok(bytes)
}

pub(in crate::owner) fn length_field_preferred(
    snapshot: &oblikovati_model::history::DocumentSnapshot,
    length: oblikovati_model::feature::work_geometry::DatumLength,
    format_number: impl FnOnce(f64) -> String,
) -> Option<String> {
    use oblikovati_model::quantity::{Dimension, Quantity};
    match length.parameter() {
        Some(id) => Some(snapshot.parameters.get(id)?.name.clone()),
        None => {
            let value = length.resolve(&snapshot.parameters).ok()?;
            let units = snapshot.parameters.units();
            let preferred = units.to_preferred(Quantity::new(value, Dimension::Length));
            let unit = units.preferred_name(Dimension::Length);
            Some(format!("{} {unit}", format_number(preferred)))
        }
    }
}
