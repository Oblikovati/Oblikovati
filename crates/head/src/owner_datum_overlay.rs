// SPDX-License-Identifier: GPL-2.0-only
//! Display only current evaluated work planes; this path never changes the model.
use oblikovati_model::{
    feature::{FeatureId, work_geometry::WorkGeometryEvaluation},
    history::DocumentSnapshot,
    sketch::SketchPlane,
    theme::{Rgba, ThemeDefinition},
};
use oblikovati_viewport::{ViewportDatumAxis, ViewportDatumPlane};

pub(super) type DatumBoundsCache = (u64, u64, Option<[[f64; 3]; 2]>);

impl_desktop_owner! {
    #[cfg(all(any(test, feature = "test-support"), target_os = "linux"))]
    #[allow(dead_code)]
    pub fn datum_planes_for_view_test(
        &mut self,
    ) -> Result<crate::HeadDatumPlaneUpdate, String> {
        self.datum_planes_for_view()
    }
    pub(super) fn datum_planes_for_view(&mut self) -> Result<crate::HeadDatumPlaneUpdate, String> {
        if let Some(edit) = self.active_sketch_edit() {
            let mut update = crate::HeadDatumPlaneUpdate::default();
            if let Ok(session) = self.files.workspace().session(edit.document) {
                super::owner_blend::owner_spatial_sketch::helix::append_spatial_helix_overlays_with_state(
                    &mut update.axes,
                    session.snapshot(),
                    None,
                    None,
                    false,
                    &self.create_features.spatial_sketch.line.helix,
                );
                super::owner_blend::owner_spatial_sketch::overlay::append_spatial_line_overlays(
                    &mut update.axes,
                    &mut update.planes,
                    session.snapshot(),
                    None,
                    None,
                    &self.create_features.spatial_sketch.line,
                );
            }
            self.append_project_to_3d_preview(&mut update.axes, &mut update.planes);
            return Ok(update);
        }
        let Some(document) = self.active_datum_part()? else {
            return Ok(crate::HeadDatumPlaneUpdate::default());
        };
        let bounds = self.datum_body_bounds(document);
        let section_planes = self.section_plane_overlays(document, bounds);
        if self.work_plane_overlays_hidden {
            return Ok(crate::HeadDatumPlaneUpdate {
                planes: section_planes,
                ..Default::default()
            });
        }
        let theme = datum_theme(&self.themes, &mut self.datum_fallback_theme)?;
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|error| error.to_string())?;
        let evaluated = self.part_scenes.current(session)?.datum_evaluation();
        let hovered = self
            .create_features
            .work_plane
            .hovered_browser_datum
            .and_then(|(doc, id)| (doc == document).then_some(id));
        let mut update = planes_for_snapshot(
            session.snapshot(),
            &evaluated,
            session.selected_browser_feature(),
            hovered,
            theme,
        )?;
        append_axes_for_snapshot(
            &mut update,
            session.snapshot(),
            &evaluated,
            session.selected_browser_feature(),
            hovered,
            bounds,
            theme,
        )?;
        if let Some((preview_doc, frame)) = self.create_features.work_plane.preview
            && preview_doc == document
            && let Ok(preview) = super::owner_blend::owner_work_plane::preview_datum_plane(
                session.snapshot(),
                frame,
                theme,
            )
        {
            update.planes.push(preview);
        }
        if let Some((preview_doc, frame)) = self.create_features.mirror.plane_preview
            && preview_doc == document
            && let Ok(preview) = super::owner_blend::owner_work_plane::preview_datum_plane(
                session.snapshot(),
                frame,
                theme,
            )
        {
            update.planes.push(preview);
        }
        if let Some(overlay) = self.create_features.move_body.axis_overlay.as_ref()
            && overlay.document == document
        {
            update.axes.extend(
                super::owner_blend::owner_move_body::seed::axis_overlay_segments(overlay, bounds),
            );
        }
        let preview_helix = self
            .create_features
            .spatial_sketch
            .preview
            .as_ref()
            .filter(|(req, _)| req.document == document)
            .and_then(|(_, res)| res.as_ref().ok());
        super::owner_blend::owner_spatial_sketch::helix::append_spatial_helix_overlays_with_state(
            &mut update.axes,
            session.snapshot(),
            self.active_spatial_sketch_for(document),
            preview_helix,
            self.create_features.spatial_sketch.helix_dialog_open,
            &self.create_features.spatial_sketch.line.helix,
        );
        let plane_resolver = self
            .part_scenes
            .current(session)
            .ok()
            .map(|e| e as &dyn oblikovati_model::document_sketch::SketchPlaneResolver);
        super::owner_blend::owner_spatial_sketch::overlay::append_spatial_line_overlays(
            &mut update.axes,
            &mut update.planes,
            session.snapshot(),
            plane_resolver,
            self.active_spatial_sketch_for(document),
            &self.create_features.spatial_sketch.line,
        );
        update.planes.extend(section_planes);
        Ok(update)
    }

    fn datum_body_bounds(&mut self, document: u64) -> Option<[[f64; 3]; 2]> {
        let generation = self.files.workspace().session(document).ok()?.generation();
        if let Some((cached_doc, cached_gen, bounds)) = self.datum_bounds_cache
            && cached_doc == document
            && cached_gen == generation
        {
            return bounds;
        }
        let workspace = self.files.workspace();
        let session = workspace.session(document).ok()?;
        let guid = workspace.identity(document).ok()?.internal_name;
        let evaluation = self.part_scenes.current(session).ok()?;
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        let mut any = false;
        for (_, body) in evaluation.ordered_body_outputs() {
            let Ok(vertices) = body.vertex_positions(session.history(), guid) else {
                continue;
            };
            for point in vertices {
                any = true;
                for axis in 0..3 {
                    lo[axis] = lo[axis].min(point[axis]);
                    hi[axis] = hi[axis].max(point[axis]);
                }
            }
        }
        let bounds = any.then_some([lo, hi]);
        self.datum_bounds_cache = Some((document, generation, bounds));
        bounds
    }

    fn active_datum_part(&self) -> Result<Option<u64>, String> {
        if self.active_sketch_edit().is_some() {
            return Ok(None);
        }
        let Some(document) = self.files.workspace().active_document() else {
            return Ok(None);
        };
        let kind = self
            .files
            .document_type(document)
            .map_err(|error| error.to_string())?;
        Ok((kind == oblikovati_api::types::DOCUMENT_PART).then_some(document))
    }
}

fn datum_theme<'a>(
    library: &'a Option<oblikovati_model::theme::ThemeLibrary>,
    fallback: &'a mut Option<Result<ThemeDefinition, String>>,
) -> Result<&'a ThemeDefinition, String> {
    match library {
        Some(library) => Ok(library.active()),
        None => fallback
            .get_or_insert_with(ThemeDefinition::dark)
            .as_ref()
            .map_err(Clone::clone),
    }
}

fn planes_for_snapshot(
    snapshot: &DocumentSnapshot,
    evaluated: &WorkGeometryEvaluation,
    selected: Option<FeatureId>,
    hovered: Option<FeatureId>,
    theme: &ThemeDefinition,
) -> Result<crate::HeadDatumPlaneUpdate, String> {
    let mut update = crate::HeadDatumPlaneUpdate::default();
    for (id, frame) in evaluated.planes() {
        let feature = snapshot
            .work_geometry
            .get(id)
            .map_err(|error| error.to_string())?;
        let is_hovered = hovered == Some(id);
        if !feature.is_visible() && !is_hovered {
            continue;
        }
        match plane_for_feature(
            snapshot,
            feature,
            frame,
            selected == Some(id) || is_hovered,
            theme,
        ) {
            Ok(plane) => update.planes.push(plane),
            Err(cause) => update.declines.push((id, cause)),
        }
    }
    Ok(update)
}

fn append_axes_for_snapshot(
    update: &mut crate::HeadDatumPlaneUpdate,
    snapshot: &DocumentSnapshot,
    evaluated: &WorkGeometryEvaluation,
    selected: Option<FeatureId>,
    hovered: Option<FeatureId>,
    bounds: Option<[[f64; 3]; 2]>,
    theme: &ThemeDefinition,
) -> Result<(), String> {
    for (id, line) in evaluated.axes() {
        let feature = snapshot
            .work_geometry
            .get(id)
            .map_err(|error| error.to_string())?;
        let is_hovered = hovered == Some(id);
        if !feature.is_visible() && !is_hovered {
            continue;
        }
        let is_highlighted = selected == Some(id) || is_hovered;
        let color = if is_highlighted {
            theme.color(&oblikovati_api::types::TOKEN_PLANE_SELECTED)
        } else {
            Rgba {
                r: 0.85,
                g: 0.65,
                b: 0.25,
                a: 0.9,
            }
        };
        let axis = ViewportDatumAxis {
            endpoints: super::owner_blend::owner_work_axis::axis_display_endpoints(line, bounds),
            color,
            width: if is_highlighted { 2.5 } else { 1.5 },
            selected: is_highlighted,
        };
        match axis.validate() {
            Ok(()) => update.axes.push(axis),
            Err(cause) => update.declines.push((id, cause)),
        }
    }
    Ok(())
}

fn plane_for_feature(
    snapshot: &DocumentSnapshot,
    feature: &oblikovati_model::feature::AuthoredFeature<
        oblikovati_model::feature::work_geometry::WorkGeometryDefinition,
    >,
    frame: SketchPlane,
    selected: bool,
    theme: &ThemeDefinition,
) -> Result<ViewportDatumPlane, String> {
    let corners = feature_corners(snapshot, feature, frame)?;
    let token = if selected {
        oblikovati_api::types::TOKEN_PLANE_SELECTED
    } else {
        oblikovati_api::types::TOKEN_PLANE_FAINT
    };
    let plane = ViewportDatumPlane {
        corners,
        fill: theme.color(&oblikovati_api::types::TOKEN_PLANE_FILL),
        border: theme.color(&token),
    };
    plane.validate()?;
    Ok(plane)
}

pub(super) fn feature_corners(
    snapshot: &DocumentSnapshot,
    feature: &oblikovati_model::feature::AuthoredFeature<
        oblikovati_model::feature::work_geometry::WorkGeometryDefinition,
    >,
    frame: SketchPlane,
) -> Result<[[f64; 3]; 4], String> {
    let units = snapshot.parameters.units();
    let corners = feature
        .plane_display_settings()
        .current_corners(Some(frame), units)
        .map_err(|error| error.to_string())?
        .ok_or_else(|| format!("work plane {:?}: expected display corners", feature.id()))?;
    plane_corners(frame, corners, units.working_scale())
}

fn plane_corners(
    frame: SketchPlane,
    corners: [[f64; 3]; 2],
    scale: f64,
) -> Result<[[f64; 3]; 4], String> {
    let [first, second] = local_diagonal(frame, corners, scale)?;
    let points = [first, [second[0], first[1]], second, [first[0], second[1]]];
    let mut result = [[0.; 3]; 4];
    for (out, point) in result.iter_mut().zip(points) {
        *out = frame.to_model(point).map_err(|error| error.to_string())?;
    }
    Ok(result)
}

fn local_diagonal(
    frame: SketchPlane,
    corners: [[f64; 3]; 2],
    scale: f64,
) -> Result<[[f64; 2]; 2], String> {
    if !scale.is_finite() || scale <= 0. {
        return Err(format!(
            "work-plane scale {scale:?}: expected a finite positive working scale"
        ));
    }
    let [first, second] = corners.map(|point| point.map(|coordinate| coordinate / scale));
    let first = frame.to_sketch(first).map_err(|error| error.to_string())?;
    let second = frame.to_sketch(second).map_err(|error| error.to_string())?;
    if first[0] == second[0] || first[1] == second[1] {
        return Err(format!(
            "work-plane corners {corners:?}: expected a nondegenerate rectangle"
        ));
    }
    Ok([first, second])
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_model::feature::{AuthoredFeature, work_geometry::WorkGeometryDefinition};
    use oblikovati_model::{parameter::ParameterCollection, units::UnitsOfMeasure};

    fn snapshot() -> DocumentSnapshot {
        DocumentSnapshot {
            assembly: None,
            drawing: None,
            model_states: None,
            ipart_factory: None,
            body_names: Default::default(),
            origin_visibility: Default::default(),
            export_objects: Default::default(),
            design_views: Vec::new(),
            part_design_views: None,
            work_geometry: Default::default(),
            assets: Default::default(),
            sketch_settings: None,
            sketches: Default::default(),
            attributes: Default::default(),
            attachments: Default::default(),
            interests: Default::default(),
            resources: Default::default(),
            parameters: ParameterCollection::new(UnitsOfMeasure::default()),
            properties: Default::default(),
        }
    }

    #[test]
    fn corners_use_the_plane_frame_and_working_unit_scale() {
        let frame = SketchPlane::xz();
        let corners = plane_corners(frame, [[-5., 0., -5.], [5., 0., 5.]], 1.).unwrap();
        assert_eq!(
            corners,
            [[-5., 0., -5.], [5., 0., -5.], [5., 0., 5.], [-5., 0., 5.]]
        );
        assert!(plane_corners(frame, [[0.; 3]; 2], 1.).is_err());
        assert!(plane_corners(frame, [[0.; 3]; 2], 0.).is_err());
    }

    #[test]
    fn invalid_display_is_local_to_the_affected_plane() {
        let mut snapshot = snapshot();
        for id in 1..=2 {
            snapshot
                .work_geometry
                .append(AuthoredFeature::datum(
                    FeatureId(id),
                    "Plane",
                    WorkGeometryDefinition::Fixed(SketchPlane::xy()),
                ))
                .unwrap();
        }
        let settings = snapshot
            .work_geometry
            .get(FeatureId(2))
            .unwrap()
            .plane_display_settings()
            .edited(None, None, Some([[0.; 3]; 2]))
            .unwrap();
        snapshot
            .work_geometry
            .set_plane_display(FeatureId(2), settings)
            .unwrap();
        let evaluated = snapshot
            .work_geometry
            .evaluate_work_geometry(&snapshot.parameters)
            .unwrap();
        let result = planes_for_snapshot(
            &snapshot,
            &evaluated,
            None,
            None,
            &ThemeDefinition::dark().unwrap(),
        )
        .unwrap();
        assert_eq!(result.planes.len(), 1);
        assert_eq!(result.declines.len(), 1);
        assert_eq!(result.declines[0].0, FeatureId(2));
        assert!(
            result.declines[0]
                .1
                .contains("expected a nondegenerate rectangle")
        );
    }

    #[test]
    fn visible_planes_use_evaluation_and_selected_theme_color() {
        let mut snapshot = snapshot();
        for id in 1..=2 {
            snapshot
                .work_geometry
                .append(AuthoredFeature::datum(
                    FeatureId(id),
                    "Plane",
                    WorkGeometryDefinition::Fixed(SketchPlane::xy()),
                ))
                .unwrap();
        }
        snapshot
            .work_geometry
            .set_datum_visible(FeatureId(2), false)
            .unwrap();
        let evaluated = snapshot
            .work_geometry
            .evaluate_work_geometry(&snapshot.parameters)
            .unwrap();
        let theme = ThemeDefinition::dark().unwrap();
        let overlays =
            planes_for_snapshot(&snapshot, &evaluated, Some(FeatureId(1)), None, &theme).unwrap();
        assert!(overlays.declines.is_empty());
        let overlays = overlays.planes;
        assert_eq!(overlays.len(), 1);
        assert_eq!(
            overlays[0].border,
            theme.color(&oblikovati_api::types::TOKEN_PLANE_SELECTED)
        );
        assert_eq!(
            overlays[0].fill,
            theme.color(&oblikovati_api::types::TOKEN_PLANE_FILL)
        );
        // Hovering a hidden work plane in the model browser highlights it in the viewport (#4194).
        let hovered =
            planes_for_snapshot(&snapshot, &evaluated, None, Some(FeatureId(2)), &theme).unwrap();
        assert_eq!(hovered.planes.len(), 2);
        assert_eq!(
            hovered.planes[1].border,
            theme.color(&oblikovati_api::types::TOKEN_PLANE_SELECTED)
        );
    }
}
