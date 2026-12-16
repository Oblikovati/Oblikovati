// SPDX-License-Identifier: GPL-2.0-only
//! Viewport selection dispatch for parts and assemblies.
use super::*;
impl_desktop_owner! {
    /// Select an eligible viewport hit, or clear the selection on an empty hit.
    /// Example: `owner.click_model(document, view_line)?`.
    pub(in crate::owner) fn click_model(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
    ) -> Result<bool, String> {
        self.click_model_with_window(document, line, None)
    }
    pub(in crate::owner) fn click_model_with_window(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
        depth_window: Option<f64>,
    ) -> Result<bool, String> {
        self.click_model_with_modifiers(document, line, depth_window, false)
    }
    pub(in crate::owner) fn click_model_with_modifiers(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
        depth_window: Option<f64>,
        toggle: bool,
    ) -> Result<bool, String> {
        self.require_browser_document(document)?;
        if let Some(changed) = self.pick_helical_curve_point(document, line)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_surfacing_curve_point(document, line)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_surfacing_tool_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_spatial_line_viewport(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_section_view_geometry(document, line)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_work_axis_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_work_point_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_work_plane_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_hole_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_slot_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_combine_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_copy_object_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_draft_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_thread_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_delete_face_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_replace_face_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_thicken_offset_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_stitch_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_direct_edit_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_split_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_surface_trim_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_sculpt_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_mark_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_finish_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_imate_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_extract_ifeature_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_insert_ifeature_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_ruled_surface_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_ucs_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_sketch_coord_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_extend_surface_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_boundary_patch_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_mirror_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_move_body_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_fit_mesh_face_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_simplify_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) =
            self.pick_rectangular_pattern_geometry(document, line, depth_window)?
        {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_circular_pattern_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) =
            self.pick_sketch_driven_pattern_geometry(document, line, depth_window)?
        {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_bend_part_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_repair_bodies_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_active_freeform_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_freeform_mirror_geometry(document, line)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_shape_generator_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_fillet_v2_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_chamfer_v2_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_shell_v2_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_revolve_geometry(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_loft_section(document, line, depth_window)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_sweep_profile(document, line)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_sweep_path(document, line, depth_window)? {
            return Ok(changed);
        }
        if self.workspace_snapshot(document)?
            .assembly
            .is_some()
        {
            if !self
                .ambient_selection
                .filter()
                .accepts(oblikovati_session::selection::SelectionKind::Occurrence)
            {
                return Ok(false);
            }
            if toggle {
                return self.unsupported_selection_toggle("assembly occurrence");
            }
            return self.click_assembly(document, line);
        }
        if self.measuring_part(document)
            && self.measure_part_sketch_circle(document, line, depth_window)?
        {
            return Ok(true);
        }
        self.click_part_with_window(document, line, depth_window, toggle, false)
    }
    pub(in crate::owner) fn context_click_model(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
        depth_window: Option<f64>,
    ) -> Result<bool, String> {
        self.require_browser_document(document)?;
        if self.context_click_spatial_sketch(document, line, depth_window)? {
            return Ok(true);
        }
        if self.workspace_snapshot(document)?
            .assembly
            .is_some()
        {
            return self.handle_assembly_viewport_context_click(document, line);
        }
        self.click_part_with_window(document, line, depth_window, false, true)
    }
    fn click_part_with_window(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
        depth_window: Option<f64>,
        toggle: bool,
        preserve_on_miss: bool,
    ) -> Result<bool, String> {
        if !preserve_on_miss {
            self.model_pick_cue = None;
            self.create_features.spatial_sketch.part_overlap.clear();
            self.create_features.assembly_selection.part_select_other = None;
        }
        let Some(allowed) = self.part_pick_filter(document, depth_window.is_some()) else {
            return Ok(false);
        };
        let mut candidates =
            self.part_scenes
                .part_candidates(&self.files, document, line, &allowed)?;
        if allowed.accepts(oblikovati_session::selection::SelectionKind::Edge)
            && let Some(tolerance) = depth_window
        {
            if self.part_scenes.edge_pick_available() {
                if let Err(cause) = self.part_scenes.append_edge_candidates(
                    &self.files,
                    document,
                    line,
                    tolerance,
                    &mut candidates,
                ) {
                    self.command_notice =
                        Some(crate::DesktopCommandNotice::SelectionFailed { cause });
                    return Ok(true);
                }
                candidates.include_edges();
            } else if allowed.is_restricted()
                && !allowed.accepts(oblikovati_session::selection::SelectionKind::Face)
                && !allowed.accepts(oblikovati_session::selection::SelectionKind::Body)
            {
                self.command_notice = Some(crate::DesktopCommandNotice::SelectionFailed {
                    cause: "edge selection: expected a certified model resolution".into(),
                });
                return Ok(true);
            }
        }
        if allowed.accepts(oblikovati_session::selection::SelectionKind::WorkPlane) {
            self.append_visible_plane_hits(document, line, &mut candidates)?;
        }
        let resolved = candidates.resolve_with_ambiguity(
            &allowed,
            &self.ambient_selection,
            depth_window.unwrap_or(0.),
        );
        if self.measuring_part(document)
            && let Some(tolerance) = depth_window
            && self.try_measure_visible_sketch_line(document, line, tolerance * 0.5)?
        {
            return Ok(true);
        }
        match resolved {
            Ok(crate::part_scene::pick_candidates::PickResolution::Empty) => {
                if preserve_on_miss {
                    return Ok(false);
                }
                self.apply_resolved_part_hit(document, line, None, toggle)
            }
            Ok(crate::part_scene::pick_candidates::PickResolution::Hit(hit)) => {
                self.apply_resolved_part_hit(document, line, Some(hit), toggle)
            }
            Ok(crate::part_scene::pick_candidates::PickResolution::Ambiguous(hits)) => {
                let snapshot = self.workspace_snapshot(document).ok();
                self.create_features.assembly_selection.part_select_other = Some(
                    crate::runtime::part_select_other::open_session(
                        document, line, toggle, hits, snapshot,
                    ),
                );
                Ok(true)
            }
            Err(cause) => {
                self.command_notice = Some(crate::DesktopCommandNotice::SelectionFailed { cause });
                Ok(true)
            }
        }
    }
    fn part_pick_filter(
        &self,
        document: u64,
        has_window: bool,
    ) -> Option<oblikovati_session::selection::SelectionFilter> {
        use oblikovati_session::selection::{SelectionFilter, SelectionKind};
        let measure = self.measuring_part(document);
        let base_filter = if measure {
            self.ambient_selection.filter()
        } else {
            super::surfacing_viewport::viewport_pick::intersect_selection_filter(
                self.ambient_selection.filter(),
                self.surface_pick_filter.selection_filter(),
            )
        };
        if !measure && !has_window && !base_filter.accepts(SelectionKind::Face) {
            return None;
        }
        let allowed = if measure && has_window {
            SelectionFilter::only([SelectionKind::Edge, SelectionKind::Face])
        } else if measure || !has_window {
            SelectionFilter::only([SelectionKind::Face])
        } else {
            base_filter
        };
        (allowed.accepts(SelectionKind::Face)
            || allowed.accepts(SelectionKind::Edge)
            || allowed.accepts(SelectionKind::Body)
            || allowed.accepts(SelectionKind::WorkPlane))
        .then_some(allowed)
    }
    pub(in crate::owner) fn apply_part_candidate(
        &mut self,
        document: u64,
        picked: Option<crate::part_scene::pick_candidates::PickTarget>,
        toggle: bool,
    ) -> Result<bool, String> {
        if let Some(crate::part_scene::pick_candidates::PickTarget::Edge(feature, key)) = &picked {
            let changed = self.select_model_edge(document, *feature, key.clone(), toggle)?;
            self.measure_part_edges(document)?;
            return Ok(changed);
        }
        if !toggle {
            self.model_edges.clear();
        }
        if let Some(crate::part_scene::pick_candidates::PickTarget::WorkPlane(feature)) = &picked {
            if toggle {
                return self.unsupported_selection_toggle("work plane");
            }
            return self.select_browser_feature(document, *feature);
        }
        if let Some(crate::part_scene::pick_candidates::PickTarget::Body(feature, key)) = &picked {
            if toggle
                && self.chosen_model_face(document).is_some()
                && self.current_face_appearance_picks(document).is_empty()
            {
                return self.unsupported_selection_toggle("unresolved face");
            }
            return self.browser_choice(
                document,
                &oblikovati_gui::GuiBrowserChoice::Body {
                    feature: *feature,
                    key: key.clone(),
                    toggle,
                },
            );
        }
        if toggle && picked.is_none() {
            return Ok(false);
        }
        self.selected_occurrence = None;
        let bodies_selected = !self.workspace_session(document)?
            .selected_browser_bodies()
            .is_empty();
        if !toggle || !bodies_selected {
            self.files
                .commands(document)
                .map_err(|cause| cause.to_string())?
                .set_browser_sketch_selection(None, SelectionClickMode::Replace, false)
                .map_err(|cause| cause.to_string())?;
        }
        let picked = match picked {
            Some(crate::part_scene::pick_candidates::PickTarget::Face(feature, role)) => {
                Some((feature, role))
            }
            None => None,
            Some(other) => return Err(format!("part hit {other:?}: expected a face or body")),
        };
        self.measure_part_face(document, picked.clone())?;
        let selected = picked.map(|(feature, key)| ChosenModelFace {
            document,
            feature,
            key,
        });
        let previous = self.current_face_appearance_picks(document).to_vec();
        let picked = self.capture_face_appearance_pick(document, selected.clone());
        let unresolved_face = if !toggle && picked.is_none() {
            selected
        } else {
            None
        };
        let mut selected_faces = if toggle { previous } else { Vec::new() };
        if let Some(pick) = picked {
            if let Some(index) = selected_faces.iter().position(|item| item.key == pick.key) {
                selected_faces.remove(index);
            } else {
                selected_faces.push(pick);
            }
        }
        self.model_face = selected_faces
            .last()
            .map(|pick| pick.face.clone())
            .or(unresolved_face);
        self.face_appearance_picks = selected_faces;
        Ok(true)
    }
    fn select_model_edge(
        &mut self,
        document: u64,
        feature: oblikovati_model::feature::FeatureId,
        key: Vec<u8>,
        toggle: bool,
    ) -> Result<bool, String> {
        let generation = self.workspace_session(document)?
            .generation();
        if !toggle || self.chosen_model_edges(document).len() != self.model_edges.len() {
            self.model_edges.clear();
        }
        if !toggle {
            self.files
                .commands(document)
                .map_err(|cause| cause.to_string())?
                .set_browser_sketch_selection(None, SelectionClickMode::Replace, false)
                .map_err(|cause| cause.to_string())?;
            self.model_face = None;
            self.face_appearance_picks.clear();
        }
        self.selected_occurrence = None;
        if let Some(index) = self.model_edges.iter().position(|edge| edge.key == key) {
            if toggle {
                self.model_edges.remove(index);
            }
        } else {
            self.model_edges.push(ChosenModelEdge {
                document,
                generation,
                feature,
                key: key.clone(),
            });
        }
        self.record_fillet_edge_pick(document, generation, feature, &key, toggle);
        Ok(true)
    }
    fn unsupported_selection_toggle(&mut self, kind: &str) -> Result<bool, String> {
        self.command_notice = Some(crate::DesktopCommandNotice::SelectionFailed {
            cause: format!("{kind} viewport toggle: expected multiple selection support"),
        });
        Ok(true)
    }
    fn click_assembly(&mut self, document: u64, line: [[f64; 3]; 2]) -> Result<bool, String> {
        if let Some(changed) = self.pick_assembly_constraint_geometry(document, line)? {
            return Ok(changed);
        }
        if let Some(changed) = self.pick_assembly_simplify_occurrence(document, line)? {
            return Ok(changed);
        }
        if let Some(changed) = self.commit_assembly_placement_click(document, line)? {
            return Ok(changed);
        }
        if let Some(changed) = self.commit_copy_components_placement(document, line)? {
            return Ok(changed);
        }
        self.handle_assembly_viewport_click(document, line)
    }
}
