// SPDX-License-Identifier: GPL-2.0-only
#[path = "owner_bom.rs"]
mod bom;
#[path = "owner_command_state_helpers.rs"]
mod helpers;
use super::*;
impl_desktop_owner! {
    pub(super) fn gui_command_snapshot(
        &mut self,
    ) -> Result<oblikovati_gui::GuiCommandState, String> {
        let theme = self.gui_theme_snapshot();
        let color_scheme = Some(self.gui_color_scheme_snapshot(theme.as_ref())?);
        let (ts, tsi) = document_creation::template_size_snapshot();
        let tm = document_creation::gui_template_materials(&self.files);
        let Some(document) = self.files.workspace().active_document() else {
            return Ok(self.gui_empty_command_snapshot(theme, color_scheme, ts, tsi, tm));
        };
        let (template_sizes, template_size_issue, template_materials) = (ts, tsi, tm);
        let drawing_projections = self.gui_drawing_projections()?;
        let (is_part, model_state_table) = self.gui_model_state_table(document)?;
        let mark_eligibility = self.part_mark_eligibility(document);
        let has_threadable_faces = self.part_has_threadable_faces(document);
        let ws = self.files.workspace();
        let session = ws.session(document).map_err(|e| e.to_string())?;
        let doc_gen = session.generation();
        let (inference_scope, inference_scope_error) = self.gui_inference_scope()?;
        let active_edit = self.active_sketch_edit().filter(|e| e.document == document);
        let (face_toolbar_anchor, model_pick_cue) = self.gui_model_pick_presentation();
        let cf = &self.create_features;
        let (wp, sp) = (&cf.work_plane, &cf.spatial_sketch);
        Ok(oblikovati_gui::GuiCommandState {
            window_maximized: false,
            window_chrome: oblikovati_gui::GuiWindowChrome::Application,
            selection_mode: self.selection_mode,
            histories: self.gui_histories()?,
            selection_filter: Some(selection_filter::gui_selection_filter(
                &self.ambient_selection,
            )?),
            marking_menus: Some(self.marking_menus.clone()),
            sketch_marking_menu: Some(
                self.marking_menus
                    .get(oblikovati_api::types::SKETCH_ENVIRONMENT),
            ),
            sketch_classic_menu: self.marking_menu_display.classic,
            marking_menu_display: self.marking_menu_display,
            keymap: Some(self.keymap.clone()),
            keymap_bindings: self.keymap.catalog(),
            viewport_coordinates: None,
            viewport_zoom_percent: None,
            document_units: Some(
                oblikovati_api::client::Client::new(oblikovati_automation::FileQueryHost::new(
                    &self.files,
                ))
                .documents()
                .get_units()
                .map_err(|cause| cause.to_string())?,
            ),
            ui_scale: self.gui_ui_scale(),
            sketch_options: Some(self.sketch_options.clone()),
            document_sketch_settings: is_part
                .then(|| session.snapshot().effective_sketch_settings()),
            sketch_isolated: session.sketch_isolated(),
            part_options: self.part_store.as_ref().map(|store| store.part_options()),
            // Projected by the frame, which owns the camera.
            constraint_glyphs: Vec::new(),
            degrees_of_freedom_shown: self.gui_degrees_of_freedom_shown(),
            freedom_indicators: self.gui_freedom_indicators(),
            constraint_dialog: self.sketch_memory.constraint_dialog,
            active_sketch_constraint: self.gui_active_sketch_constraint(),
            active_sketch_constraint_picks: self.gui_active_sketch_constraint_picks(),
            sketch_ellipse_axis_preview: None,
            recent_documents: self.gui_recent_rows(),
            theme,
            color_scheme,
            dimension_draft: self.gui_dimension_draft()?,
            sketch_formats: self.sketch_formats.clone(),
            sketch_geometry_format: self.gui_sketch_geometry_format_state(),
            sketch_entity_format: self.gui_sketch_entity_format(session),
            sketch_format_available: self.gui_sketch_format_available(),
            dimension_labels: Vec::new(),
            sketch_delete_available: self.sketch_delete_available(document),
            sketch_selection: self.gui_sketch_selection_state(session),
            selected_sketch_dimensions: browser_selection::gui_selected_sketch_dimensions(session),
            sketch_inference_scope: inference_scope,
            sketch_inference_scope_error: inference_scope_error,
            sketch_pick_cue: self.gui_sketch_pick_cue(),
            model_pick_cue,
            face_toolbar_anchor,
            sketch_block_names: browser_selection::gui_sketch_block_names(session),
            sketch_block_created: self.block_dialog.created.clone(),
            sketch_block: self.gui_sketch_block_state(session),
            sketch_image: self.gui_sketch_image_state(Some(document), None),
            sketch_block_placement: self.gui_sketch_block_placement_status(),
            sketch_pattern_created: self.pattern_result,
            sketch_pattern_available: true,
            sketch_pattern_ui: oblikovati_gui::GuiSketchPatternUiState {
                pick: self.pattern_ui.pick.clone(),
                overlay: Default::default(),
            },
            active_sketch: active_edit.map(|edit| edit.sketch),
            active_sketch_plane: active_edit.map(|edit| edit.plane),
            sketch_axes: Vec::new(),
            sketch_grid: Default::default(),
            documents: self.gui_document_rows()?,
            document_model_states: self.gui_document_model_states()?,
            document_storage: self.gui_document_storage()?,
            drawing_documents: self.gui_drawing_documents()?,
            drawing_projections,
            drawing_updates_deferred: self
                .files
                .deferred_drawing_views(document)
                .map_err(|cause| cause.to_string())?
                .is_some(),
            projects: self.gui_projects(),
            project_file_result: self.project_file_result.clone(),
            project_templates: self.project_template_catalog.templates.clone(),
            project_template_revision: self.project_template_revision,
            project_template_issue: self.project_template_catalog.issue.clone(),
            layout_warning: self.layout_creation.warning(),
            template_sizes,
            template_size_issue,
            template_materials,
            prompts: self.prompt_frequencies,
            browser: Some(self.gui_browser_snapshot_with_patterns(document)?),
            selected_face_appearances: self
                .current_face_appearance_picks(document)
                .iter()
                .map(|pick| {
                    (
                        pick.key.clone(),
                        session
                            .snapshot()
                            .assets
                            .assignments
                            .face_appearances()
                            .any(|(key, _)| {
                                key.reference_key() == pick.key && key.occurrence_path().is_empty()
                            }),
                    )
                })
                .collect(),
            selected_body_key: session
                .selected_browser_body()
                .map(|(key, _)| key.to_owned()),
            selected_body_keys: session
                .selected_browser_bodies()
                .iter()
                .map(|body| body.key.clone())
                .collect(),
            document: Some(document),
            document_type: Some(
                self.files
                    .document_type(document)
                    .map_err(|cause| cause.to_string())?,
            ),
            parameters: self.gui_parameter_rows()?,
            model_state_table,
            model_state_table_ack: self.model_state_table_ack.clone(),
            model_state_verification: self.model_state_verification.clone(),
            document_properties: session
                .snapshot()
                .properties
                .sets()
                .iter()
                .flat_map(|set| {
                    set.properties().iter().filter_map(|property| {
                        session
                            .snapshot()
                            .properties
                            .info(&set.name, &property.name)
                    })
                })
                .collect(),
            dimension_properties: self.dimension_properties_snapshot(),
            dimension_display_type: self.dimension_display_type(),
            assembly_bom_components: bom::components(&self.files, document),
            authoring: self.gui_authoring_context(document)?,
            undo_label: session.undo_label().map(str::to_owned),
            redo_label: session.redo_label().map(str::to_owned),
            undo_labels: session
                .undo_labels()
                .iter()
                .map(|&label| label.to_owned())
                .collect(),
            transaction_open: session.in_transaction(),
            extrude_available: self.extrusion_access.is_some(),
            extrude_distance_validation: self
                .extrusion_distance_validation
                .as_ref()
                .filter(|(generation, validation)| {
                    *generation == session.generation() && validation.document == document
                })
                .map(|(_, validation)| validation.clone()),
            offset_plane_validation: self
                .offset_plane_validation
                .as_ref()
                .filter(|validation| {
                    validation.generation == session.generation() && validation.document == document
                })
                .cloned(),
            extrude_preview_active: self.extrusion_preview.as_ref().is_some_and(
                |(id, generation, _, _)| *id == document && *generation == session.generation(),
            ),
            loft_sections: self.gui_loft_sections(document, session.generation()),
            loft_center_line: self.gui_loft_center_line(document, session.generation()),
            loft_placed: self.gui_loft_placed(document, session.generation()),
            loft_takeoff_dirty: self.gui_loft_takeoff_dirty(document, session.generation()),
            loft_edit_warning: self.gui_loft_edit_warning(document, session.generation()),
            loft_preview: self.gui_loft_preview(document, session.generation()),
            sweep_preview: self.gui_sweep_preview(document, session.generation()),
            revolve_preview: self.gui_revolve_preview(document, session.generation()),
            coil_preview: self.gui_coil_preview(document, session.generation()),
            emboss_preview: self.gui_emboss_preview(document, session.generation()),
            derive_preview: self.gui_derive_preview(document, session.generation()),
            derive_source: self.gui_derive_source(document),
            rib_preview: self.gui_rib_preview(document, session.generation()),
            rib_sketches: self.gui_rib_sketches(document),
            decal_preview: self.gui_decal_preview(document, session.generation()),
            decal_images: self.gui_decal_images(document),
            import_preview: self.gui_import_preview(document, session.generation()),
            import_source: self.gui_import_source(document),
            unwrap_preview: self.gui_unwrap_preview(document, session.generation()),
            unwrap_pick: self.gui_unwrap_pick(document, session.generation()),
            hole_preview: self.gui_hole_preview(document, session.generation()),
            hole_pick: self.gui_hole_pick(document, session.generation()),
            slot_preview: self.gui_slot_preview(document, session.generation()),
            slot_pick: self.gui_slot_pick(document, session.generation()),
            combine_preview: self.gui_combine_preview(document, session.generation()),
            combine_pick: self.gui_combine_pick(document, session.generation()),
            draft_preview: self.gui_draft_preview(document, session.generation()),
            draft_pick: self.gui_draft_pick(document, session.generation()),
            has_threadable_faces,
            thread_preview: self.gui_thread_preview(document, session.generation()),
            thread_pick: self.gui_thread_pick(document, session.generation()),
            delete_face_preview: self.gui_delete_face_preview(document, session.generation()),
            delete_face_pick: self.gui_delete_face_pick(document, session.generation()),
            replace_face_preview: self.gui_replace_face_preview(document, session.generation()),
            replace_face_pick: self.gui_replace_face_pick(document, session.generation()),
            thicken_offset_preview: self.gui_thicken_offset_preview(document, session.generation()),
            thicken_offset_pick: self.gui_thicken_offset_pick(document, session.generation()),
            stitch_preview: self.gui_stitch_preview(document, session.generation()),
            stitch_pick: self.gui_stitch_pick(document, session.generation()),
            direct_edit_preview: self.gui_direct_edit_preview(document, session.generation()),
            direct_edit_pick: self.gui_direct_edit_pick(document, session.generation()),
            split_preview: self.gui_split_preview(document, session.generation()),
            split_pick: self.gui_split_pick(document, session.generation()),
            surface_trim_preview: self.gui_surface_trim_preview(document, session.generation()),
            surface_trim_pick: self.gui_surface_trim_pick(document, session.generation()),
            sculpt_preview: self.gui_sculpt_preview(document, session.generation()),
            sculpt_pick: self.gui_sculpt_pick(document, session.generation()),
            mark_eligibility,
            mark_preview: self.gui_mark_preview(document, session.generation()),
            mark_face_pick: self.gui_mark_face_pick(document, session.generation()),
            mark_sketch_pick: self.gui_mark_sketch_pick(document, session.generation()),
            finish_preview: self.gui_finish_preview(document, session.generation()),
            finish_pick: self.gui_finish_pick(document, session.generation()),
            imate_preview: self.gui_imate_preview(document, session.generation()),
            imate_pick: self.gui_imate_pick(document, session.generation()),
            export_objects: self.gui_export_objects_state(document, session.generation()),
            extract_ifeature_state: self.gui_extract_ifeature_state(document, session.generation()),
            extract_ifeature_pick: self.gui_extract_ifeature_pick(document, session.generation()),
            insert_ifeature_state: self.gui_insert_ifeature_state(document, session.generation()),
            insert_ifeature_pick: self.gui_insert_ifeature_pick(document, session.generation()),
            insert_ifeature_error: self.gui_insert_ifeature_error(document, session.generation()),
            ruled_surface_preview: self.gui_ruled_surface_preview(document, session.generation()),
            ruled_surface_pick: self.gui_ruled_surface_pick(document, session.generation()),
            ucs: self.gui_ucs_state(document, session.generation()),
            extend_surface_preview: self.gui_extend_surface_preview(document, session.generation()),
            extend_surface_pick: self.gui_extend_surface_pick(document, session.generation()),
            boundary_patch_preview: self.gui_boundary_patch_preview(document, session.generation()),
            boundary_patch_pick: self.gui_boundary_patch_pick(document, session.generation()),
            mirror_preview: self.gui_mirror_preview(document, session.generation()),
            mirror_pick: self.gui_mirror_pick(document, session.generation()),
            assembly_constraint: self.gui_assembly_constraint_state(document),
            assembly_joint: self.gui_assembly_joint_state(document),
            assembly_in_place: self.gui_assembly_in_place_state(document),
            assembly_mirror_pick: self.gui_assembly_mirror_pick(document, doc_gen),
            assembly_pattern_active: self.create_features.assembly_pattern.active,
            assembly_pattern_pick: self.gui_assembly_pattern_pick(document, doc_gen),
            assembly_pattern_origin_pick: self.create_features.assembly_pattern.origin_pick,
            assembly_pattern_preview: self.gui_assembly_pattern_preview(),
            has_mesh_bodies: self.part_has_mesh_bodies(document),
            fit_mesh_face_preview: self.gui_fit_mesh_face_preview(document, session.generation()),
            fit_mesh_face_pick: self.gui_fit_mesh_face_pick(document, session.generation()),
            simplify_preview: self.gui_simplify_preview(document, session.generation()),
            simplify_pick: self.gui_simplify_pick(document, session.generation()),
            rectangular_pattern_preview: self.gui_rectangular_pattern_preview(document, doc_gen),
            rectangular_pattern_pick: self.gui_rectangular_pattern_pick(document, doc_gen),
            rectangular_pattern_active: self.create_features.rectangular_pattern.active,
            circular_pattern_preview: self.gui_circular_pattern_preview(document, doc_gen),
            circular_pattern_pick: self.gui_circular_pattern_pick(document, doc_gen),
            sketch_driven_pattern_preview: self
                .gui_sketch_driven_pattern_preview(document, doc_gen),
            sketch_driven_pattern_pick: self.gui_sketch_driven_pattern_pick(document, doc_gen),
            copy_object_preview: self.gui_copy_object_preview(document, doc_gen),
            copy_object_pick: self.gui_copy_object_pick(document, doc_gen),
            bend_part_preview: self.gui_bend_part_preview(document, doc_gen),
            bend_part_pick: self.gui_bend_part_pick(document, doc_gen),
            active_freeform_feature: self.active_freeform_for(document),
            freeform_faceted_display: self.create_features.freeform.faceted_display,
            freeform_translucent: self.create_features.freeform.translucent,
            freeform_select_through: self.create_features.freeform.select_through.0,
            freeform_crease: self.gui_freeform_crease_state(document),
            freeform_bridge: self.gui_freeform_bridge_state(document),
            freeform_subdivide_preview: self.gui_freeform_subdivide_preview(document, doc_gen),
            freeform_subdivide_pick: self.gui_freeform_subdivide_pick(document, doc_gen),
            freeform_match_edge: self.gui_freeform_match_edge_state(document),
            freeform_weld: self.gui_freeform_weld_state(document),
            freeform_make_uniform: self.gui_freeform_make_uniform_state(document),
            freeform_align: self.gui_freeform_align_state(document),
            freeform_edit_form: self.gui_freeform_edit_form_state(document),
            freeform_box_active: self.create_features.freeform.box_active,
            freeform_box_preview: self.gui_freeform_box_preview(document, doc_gen),
            freeform_box_pick: self.gui_freeform_box_pick(document, doc_gen),
            repair_bodies_pick: self.gui_repair_bodies_pick(document, doc_gen),
            repair_bodies_dialog_active: self.create_features.repair_bodies.dialog_active,
            repair_environment: self.gui_repair_environment_state(document),
            freeform_sphere_active: self.create_features.freeform.sphere.active,
            freeform_sphere_preview: self.gui_freeform_sphere_preview(document, doc_gen),
            freeform_sphere_pick: self.gui_freeform_sphere_pick(document, doc_gen),
            freeform_cylinder_active: self.create_features.freeform.cylinder_active,
            freeform_cylinder_preview: self.gui_freeform_cylinder_preview(document, doc_gen),
            freeform_cylinder_pick: self.gui_freeform_cylinder_pick(document, doc_gen),
            freeform_torus_active: self.create_features.freeform.torus.active,
            freeform_torus_preview: self.gui_freeform_torus_preview(document, doc_gen),
            freeform_torus_pick: self.gui_freeform_torus_pick(document, doc_gen),
            freeform_quadball_active: self.create_features.freeform.quadball_active,
            freeform_quadball_preview: self.gui_freeform_quadball_preview(document, doc_gen),
            freeform_quadball_pick: self.gui_freeform_quadball_pick(document, doc_gen),
            freeform_plane_active: self.create_features.freeform.plane.active,
            freeform_plane_preview: self.gui_freeform_plane_preview(document, doc_gen),
            freeform_plane_pick: self.gui_freeform_plane_pick(document, doc_gen),
            freeform_add_distance_active: self.create_features.freeform.add_distance.active,
            freeform_add_distance_preview: self
                .gui_freeform_add_distance_preview(document, doc_gen),
            freeform_add_distance_pick: self.gui_freeform_add_distance_pick(document, doc_gen),
            freeform_distance_annotations: self.gui_freeform_distance_annotations(document),
            freeform_thicken_active: self.create_features.freeform.thicken.active,
            freeform_thicken_preview: self.gui_freeform_thicken_preview(document, doc_gen),
            freeform_thicken_pick: self.gui_freeform_thicken_pick(document, doc_gen),
            freeform_convert_active: self.create_features.freeform.convert.active,
            freeform_convert_preview: self.gui_freeform_convert_preview(document, doc_gen),
            freeform_convert_pick: self.gui_freeform_convert_pick(document, doc_gen),
            freeform_insert_edge_active: self.create_features.freeform.insert_edge.active,
            freeform_insert_edge_preview: self.gui_freeform_insert_edge_preview(document, doc_gen),
            freeform_insert_edge_pick: self.gui_freeform_insert_edge_pick(document, doc_gen),
            freeform_symmetry_pick: self.gui_freeform_symmetry_pick(document, doc_gen),
            freeform_flatten: self.gui_freeform_flatten_state(document, doc_gen),
            freeform_mirror_active: self.create_features.freeform.mirror.active,
            freeform_mirror_preview: self.gui_freeform_mirror_preview(document, doc_gen),
            freeform_mirror_pick: self.gui_freeform_mirror_pick(document, doc_gen),
            shape_generator: self.gui_shape_generator_state(document)?,
            fillet_v2_preview: self.gui_fillet_v2_preview(document, session.generation()),
            fillet_v2_pick: self.gui_fillet_v2_pick(document, session.generation()),
            chamfer_v2_preview: self.gui_chamfer_v2_preview(document, session.generation()),
            chamfer_v2_pick: self.gui_chamfer_v2_pick(document, session.generation()),
            shell_v2_preview: self.gui_shell_v2_preview(document, session.generation()),
            shell_v2_pick: self.gui_shell_v2_pick(document, session.generation()),
            move_body_preview: self.gui_move_body_preview(document, session.generation()),
            move_body_pick: self.gui_move_body_pick(document, session.generation()),
            section_view: self.gui_section_view_state(document),
            copy_components: self.gui_copy_components_state(document),
            assembly_placement: cf.assembly_placement.to_gui(Some(document)),
            assembly_free_move: cf.assembly_free_move.to_gui(Some(document)),
            selected_model_face: self
                .chosen_model_face(document)
                .map(|face| face.key.clone()),
            extrude_draft_preview: self
                .extrusion_draft_preview
                .as_ref()
                .filter(|draft| {
                    draft.document == document && draft.generation == Some(session.generation())
                })
                .cloned(),
            extrude_profile_pick: self.extrusion_profile_pick.clone().filter(|hit| {
                hit.pick.document == document && hit.pick.generation == session.generation()
            }),
            extrude_profile_hover: self.gui_extrude_profile_hover(document, session.generation()),
            extrude_handle: self
                .extrusion_handle_axis
                .filter(|_| {
                    self.extrusion_draft_preview.as_ref().is_some_and(|draft| {
                        draft.document == document && draft.generation == Some(session.generation())
                    })
                })
                .map(|axes| {
                    oblikovati_gui::GuiExtrudeHandle::new(axes.primary)
                        .with_secondary(axes.secondary)
                }),
            sketch_tool_keyboard: self
                .placement_state()
                .is_some_and(|tool| self.placement_context_valid(tool)),
            dimension_tool_active: self.dimension_tool_active(),
            dimension_orientation: self.gui_dimension_orientation(),
            dimension_type: self.gui_dimension_type(),
            driven_style_error: self.sketch_memory.driven_style_error.clone(),
            sketch_selection_priority: self.sketch_memory.selection_priority,
            sketch_selection_priority_menu: self.sketch_memory.selection_priority_menu,
            takes_command_alias: self.takes_command_alias(),
            sketch_alias: (!self.sketch_alias.is_empty()).then(|| self.sketch_alias.clone()),
            dimensions_needed: self.gui_dimensions_needed(document),
            sketch_move: self.gui_sketch_move_stage(),
            sketch_copy: self.gui_sketch_copy_stage(),
            sketch_rotate: self.gui_sketch_rotate_status(),
            sketch_scale: self.gui_sketch_scale_status(),
            sketch_stretch: self.gui_sketch_stretch_status(),
            prompt_rows: self.gui_prompt_rows(),
            sketch_chamfer: self.gui_sketch_chamfer_status(),
            sketch_fillet: self.gui_sketch_fillet_status(),
            sketch_polygon: self.gui_sketch_polygon_status(),
            sketch_equation_curve: self.gui_sketch_equation_curve_status(),
            sketch_placement_failure: self.placement_state().and_then(|tool| tool.failure.clone()),
            auto_dimension: self.gui_auto_dimension_status(),
            sketch_trim_active: self.gui_sketch_trim_active(),
            sketch_extend_active: self.gui_sketch_extend_active(),
            sketch_split_active: self.gui_sketch_split_active(),
            sketch_offset: self.gui_sketch_offset_status(),
            sketch_project_geometry: self.gui_sketch_project_geometry_mode(),
            sketch_projection_flyout_open: self.sketch_memory.projection_flyout_open,
            sketch_cut_edges_diagnostic: self.sketch_memory.cut_edges_diagnostic.clone(),
            sketch_mirror: self.gui_sketch_mirror_status(),
            sketch_circular_pattern: self.gui_sketch_circular_pattern_status(),
            sketch_text: self.gui_sketch_text(),
            sketch_geometry_text: self.gui_sketch_geometry_text(),
            sketch_text_existing: self.gui_sketch_text_existing(),
            sketch_text_preset: self.gui_sketch_text_preset(),
            sketch_text_font_families: self
                .gui_sketch_text_font_families()
                .or_else(|| self.gui_sketch_geometry_text_font_families()),
            sketch_text_field_sources: self.gui_sketch_text_field_sources(),
            sketch_text_editor_fields: self.gui_sketch_text_editor_fields(),
            sketch_at_ready: self.sketch_tool.is_none() && self.active_sketch_edit().is_some(),
            sketch_constraints_shown: self.gui_sketch_constraints_shown(document),
            // Projected by the frame, which owns the camera.
            origin_planes: Vec::new(),
            origin_visibility: session.snapshot().origin_visibility.clone(),
            work_point: self.gui_work_point_state(document),
            work_points: self.gui_work_point_markers(document),
            feature_edges: Vec::new(),
            selected_edge_outlines: Vec::new(),
            origin_axes: Vec::new(),
            origin_center: None,
            work_axis_prompt: self.gui_work_axis_prompt(document),
            work_axes: Vec::new(),
            view_axes: None,
            inspected_file: self.inspected_file.clone(),
            model_face_chosen: self.chosen_model_face(document).is_some(),
            selected_edge_count: self.chosen_model_edges(document).len(),
            look_at_available: self.look_at_plane()?.is_some(),
            document_generation: Some(session.generation()),
            certified_part_feature_available: self.part_scenes.certified_part_feature_available(),
            fillet_selection: Some((doc_gen, self.chosen_model_edge_keys(document))),
            fillet_available: self.part_scenes.edge_pick_available(),
            orientation_selection_available: self.chosen_model_face(document).is_some()
                || session.selected_browser_body().is_some(),
            orientation_selection_locked: self.orientation_lock,
            document_windows: self.document_windows.clone(),
            active_window: Some(self.active_view_slot()),
            measure: self.gui_measure_panel(),
            face_properties: self.gui_face_properties(),
            view_visibility: self.gui_view_visibility_state(document),
            region_properties: self.gui_region_panel(),
            sketch_hud: self.gui_sketch_hud(),
            precise_target: self.gui_precise_target(),
            center_point_format: self.sketch_memory.center_point,
            sketch_context: self.gui_sketch_context()?,
            curvature_settings: self.gui_curvature_settings(),
            spline_tension: self.gui_spline_tension(),
            spline_placement: self.gui_spline_placement_overlay(),
            spline_cv: self.gui_spline_cv_state(),
            repeat_command: self.sketch_memory.repeat_command,
            line_command: self.gui_line_command_menu(),
            work_plane_pick: wp.last_pick.clone().filter(|p| p.document == document),
            content_center_catalog: Default::default(),
            work_plane_preview_active: wp.preview.is_some_and(|(doc, _)| doc == document),
            active_spatial_sketch: self.active_spatial_sketch_for(document),
            helical_curve_preview: self.gui_helical_curve_preview(document),
            helical_curve_pick: sp.last_pick.clone().filter(|p| p.document == document),
            context_helix: sp
                .context_helix
                .and_then(|(d, s, h)| (d == document).then_some((s, h))),
            spatial_line: self.gui_spatial_line_state(document),
            document_loading: self.gui_document_loading(),
            sketch_coordinate_system: self.gui_sketch_coord_state(document),
            sketch_doctor: self.gui_sketch_doctor_state(),
            sketch_acad_import: self.gui_sketch_acad_import_state(),
            rules: self.rules.snapshot(Some(document)),
            advanced_surfacing: self.gui_advanced_surfacing_state(),
        })
    }
}
