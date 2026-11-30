// SPDX-License-Identifier: GPL-2.0-only

// Fixed chrome and transient modal file pickers, wizards, confirmations, and help
// have a separate owner. Every entry is exact, so another window fails the guard.
pub(super) const INFRASTRUCTURE: &[(&str, &str)] = &[
    ("appearance_editor.rs", "modal:Save Edits"),
    ("appearance_editor/image_chooser.rs", "modal:TITLE"),
    ("material_editor.rs", "modal:Save Edits"),
    (
        "application/document-creation/assembly_place_dialog.rs",
        "modal:FILE_CHOOSER",
    ),
    (
        "application/document-creation/presentation_panels.rs",
        "title",
    ),
    (
        "application/document-tabs/mod.rs",
        "##document-list-control",
    ),
    ("application/document-tabs/previews.rs", "##tab-preview"),
    (
        "application/home-recent-documents/home_layout.rs",
        "##home-workspace",
    ),
    (
        "application/home-recent-documents/mod.rs",
        "##home-side-panel",
    ),
    (
        "application/quick-access-toolbar/mod.rs",
        "##quick-access-below",
    ),
    (
        "application/quick-access-toolbar/plane_selection.rs",
        "##plane-selection",
    ),
    (
        "application/ribbon-display/panel_selector_help.rs",
        "modal:HELP",
    ),
    (
        "application/viewport-orientation/axis_triad.rs",
        "##viewport-axis-triad",
    ),
    ("application/viewport-orientation/mod.rs", "CONTROL_WINDOW"),
    (
        "application/viewport-orientation/navigation_capsule.rs",
        "NAVIGATION_WINDOW",
    ),
    (
        "application/viewport-orientation/navigation_wheel.rs",
        "WINDOW",
    ),
    (
        "application/workspace-docking/mod.rs",
        "##workspace-outer-host",
    ),
    (
        "application/workspace-layout/browser_feature.rs",
        "SELECTION_TOOLBAR",
    ),
    ("application/workspace-layout/mod.rs", "##panel-plus"),
    ("application/workspace-layout/status_bar.rs", "##status-bar"),
    ("chrome/side.rs", "title"),
    ("chrome.rs", "##application-ribbon"),
    ("window_frame.rs", "##application-window-controls"),
    ("detached_drawing.rs", "##detached-drawing"),
    ("document_tabs/strip_render.rs", "##open-document-tabs"),
    // The extrusion handle follows its projected distance tip in the viewport.
    ("extrude_handle.rs", "WINDOW"),
    ("repair_bodies_dialog/tools.rs", "title"),
    ("ribbon_panel_additional.rs", "<dynamic>"),
    ("ribbon_panel_additional/bend_notice.rs", "modal:TITLE"),
    (
        "ribbon_panel_additional/coordinate_restriction.rs",
        "modal:MESSAGE",
    ),
    ("ribbon_panels.rs", "##ribbon-temporary-panel"),
    ("sketch/chamfer.rs", "modal:WARNING_POPUP"),
    ("sketch/polygon.rs", "modal:RANGE_POPUP"),
    ("sketch/polygon.rs", "modal:FAILURE_POPUP"),
    ("sketch/command_alias.rs", "##command-alias"),
    ("sketch/constraint_dialog.rs", "modal:TITLE"),
    ("sketch/line/mod.rs", "##sketch-hud"),
    ("dockable_window.rs", "title"),
    ("dockable_window.rs", "title"),
    ("ribbon_reset.rs", "modal:RESET_TITLE"),
    (
        "application/document-creation/chooser_modal.rs",
        "modal:TITLE",
    ),
    (
        "application/document-creation/component_dialog.rs",
        "modal:TITLE",
    ),
    (
        "application/document-creation/component_dialog.rs",
        "modal:FILE_CHOOSER",
    ),
    (
        "application/document-creation/component_dialog.rs",
        "modal:WARNING",
    ),
    (
        "application/document-creation/insert_dialog.rs",
        "modal:INSERT",
    ),
    (
        "application/document-creation/drawing-sheets/edit_sheet_dialog.rs",
        "modal:TITLE",
    ),
    (
        "application/document-creation/drawing-sheets/create_format_dialog.rs",
        "modal:TITLE",
    ),
    (
        "application/project-dialog/project_picker.rs",
        "modal:TITLE",
    ),
    (
        "application/document-saving/close_prompt.rs",
        "modal:EXIT_ENVIRONMENT",
    ),
    (
        "application/document-saving/close_prompt.rs",
        "modal:SAVE_CHANGES",
    ),
    ("application/document-saving/save_as.rs", "modal:TITLE"),
    (
        "application/document-saving/save_as.rs",
        "modal:IMAGE_CHOOSER",
    ),
    (
        "application/document-saving/save_as.rs",
        "modal:CONFIRM_REPLACE",
    ),
    ("application/document-tabs/mod.rs", "modal:SELECT_WINDOW"),
    ("application/document-opening/mod.rs", "modal:TITLE"),
    ("application/document-opening/mod.rs", "modal:DEFER_TITLE"),
    (
        "application/home-recent-documents/mod.rs",
        "modal:NOTICE_TITLE",
    ),
    ("application/model-browser/color_dialog.rs", "modal:TITLE"),
    (
        "application/model-browser/find_prompts.rs",
        "modal:GROUP_TITLE",
    ),
    (
        "application/model-browser/find_prompts.rs",
        "modal:NO_MATCH_TITLE",
    ),
    (
        "application/model-browser/find_prompts.rs",
        "modal:SAVE_TITLE",
    ),
    (
        "application/model-browser/find_prompts.rs",
        "modal:OPEN_TITLE",
    ),
    (
        "application/project-dialog/new_project_wizard.rs",
        "modal:TITLE",
    ),
    (
        "application/project-dialog/new_project_wizard.rs",
        "modal:BROWSER_TITLE",
    ),
    (
        "application/ribbon-customization/mod.rs",
        "modal:Ribbon Settings Error",
    ),
    (
        "application/ribbon-customization/settings_dialog.rs",
        "modal:<unknown>",
    ),
    (
        "application/ribbon-customization/settings_dialog.rs",
        "modal:MISSING_FILE",
    ),
    ("sketch/dimension-edit/mod.rs", "modal:WARNING"),
    // The same dimension choice modal is also opened to close it when its draft ends.
    ("sketch/dimension-edit/mod.rs", "modal:title"),
    ("sketch/dimension-edit/mod.rs", "modal:title"),
    (
        "sketch/dimension-edit/linear_menus.rs",
        "modal:STYLE_ERROR_TITLE",
    ),
    (
        "sketch/dimension-edit/linear_menus.rs",
        "modal:STYLE_ERROR_TITLE",
    ),
    ("sketch/dimension-edit/linear_menus.rs", "modal:title"),
    ("sketch/dimension-edit/linear_menus.rs", "modal:title"),
    // Validation prompts are transient modals; their owning tools remain dockable.
    ("sketch/text_number.rs", "modal:spec.title"),
    ("browser_part_view_edit.rs", "modal:View Name Already Used"),
    ("model_state_table_names.rs", "modal:Model state names"),
    (
        "model_state_table_verification.rs",
        "modal:Table contains an error",
    ),
    // Transient confirmations; the Move tool itself remains dockable (#4054).
    ("sketch/move_tool.rs", "modal:REJECTION_POPUP"),
    ("sketch/move_tool.rs", "modal:CONSTRAINT_REMOVAL_POPUP"),
    // Transient confirmations; the Rotate tool itself remains dockable (#4207).
    ("sketch/rotate_tool.rs", "modal:REJECTION_POPUP"),
    ("sketch/rotate_tool.rs", "modal:CONSTRAINT_REMOVAL_POPUP"),
    // Transient confirmations; the Scale tool itself remains dockable (#4207).
    ("sketch/scale_tool.rs", "modal:DIM_RELAX_POPUP"),
    ("sketch/scale_tool.rs", "modal:GEOM_REMOVE_POPUP"),
    ("sketch/scale_tool.rs", "modal:REJECTION_POPUP"),
    // Transient confirmations; the Stretch tool itself remains dockable (#4207).
    ("sketch/stretch_tool.rs", "modal:DIM_RELAX_POPUP"),
    ("sketch/stretch_tool.rs", "modal:GEOM_REMOVE_POPUP"),
    ("sketch/stretch_tool.rs", "modal:REJECTION_POPUP"),
    // Cut rejection blocks acceptance while the owning Sweep tool remains dockable (#3917).
    ("sweep_output.rs", "modal:EDIT_WARNING"),
    // The failed edit and intermediate section prompts keep their draft in the dockable Loft.
    ("loft_edit_warning.rs", "modal:TITLE"),
    ("loft_section_dimensions.rs", "modal:TITLE"),
    // Emboss diagnostic, failed edit, and range warning prompts keep their draft in dockable Emboss.
    ("content_center_dialog/modals.rs", "modal:ADVANCED_TITLE"),
    ("content_center_dialog/modals.rs", "modal:CATEGORIES_TITLE"),
    ("derive_dialog/picker.rs", "modal:PICKER_TITLE"),
    ("emboss_dialog/modals.rs", "modal:SKETCH_DOCTOR_TITLE"),
    ("emboss_dialog/modals.rs", "modal:EDIT_FAILED_TITLE"),
    ("emboss_dialog/modals.rs", "modal:RANGE_WARNING_TITLE"),
    ("rib_dialog/modals.rs", "modal:SKETCH_TIP_TITLE"),
    ("rib_dialog/modals.rs", "modal:CREATE_FAILED_TITLE"),
    ("rib_dialog/modals.rs", "modal:RANGE_WARNING_TITLE"),
    ("decal_dialog/modals.rs", "modal:IMAGE_TIP_TITLE"),
    ("import_dialog/picker.rs", "modal:PICKER_TITLE"),
    ("import_dialog/stl_options.rs", "modal:STL_OPTIONS_TITLE"),
    // Transient failure, warning, notice, and tip dialogs whose owning tools remain dockable.
    ("chamfer_panel/controls.rs", "Create Chamfer"),
    (
        "circular_pattern_dialog/footer.rs",
        "modal:EDIT_FAILURE_TITLE",
    ),
    ("combine_dialog/controls.rs", "modal:EDIT_ERROR_TITLE"),
    ("delete_face_dialog/controls.rs", "FAILURE_WINDOW_TITLE"),
    ("draft_dialog/controls.rs", "title"),
    ("fillet_panel/controls.rs", "Create Fillet"),
    ("fit_mesh_face_dialog/mod.rs", "Fit Mesh Face"),
    ("mark_dialog/modals.rs", "modal:EDIT_FAILED_TITLE"),
    ("mark_dialog/modals.rs", "modal:NOTICE_TITLE"),
    ("mirror_dialog/controls.rs", "modal:EDIT_FAILURE_TITLE"),
    (
        "rectangular_pattern_dialog/modals.rs",
        "modal:EDIT_FAILED_TITLE",
    ),
    (
        "replace_face_dialog/controls.rs",
        "modal:FAILURE_WINDOW_TITLE",
    ),
    (
        "sketch_driven_pattern_dialog/controls.rs",
        "modal:EDIT_FAILURE_TITLE",
    ),
    (
        "thicken_offset_dialog/controls.rs",
        "modal:EDIT_ERROR_TITLE",
    ),
    ("thread_dialog/modals.rs", "modal:EDIT_FAILED_TITLE"),
    ("thread_dialog/modals.rs", "modal:NO_FACES_TITLE"),
    ("extract_ifeature_dialog/modals.rs", "modal:SAVE_AS_TITLE"),
    (
        "extract_ifeature_dialog/modals.rs",
        "modal:PUNCH_WARNING_TITLE",
    ),
    ("insert_ifeature_dialog/modals.rs", "modal:OPEN_TITLE"),
    ("insert_ifeature_dialog/modals.rs", "modal:ERROR_TITLE"),
    // Viewport-anchored direct-edit manipulator HUD and transient work-plane angle prompt.
    ("direct_edit_dialog/manipulator.rs", "MANIPULATOR_WINDOW"),
    ("ipart_dialog/options.rs", "modal:OPTIONS_TITLE"),
    ("freeform_symmetry_dialog/mod.rs", "modal:WARNING_TITLE"),
    ("work_plane_dialog/mod.rs", "ANGLE_WINDOW"),
    (
        "freeform_match_edge_dialog/controls.rs",
        "modal:FAILURE_MODAL_TITLE",
    ),
    // Shape Generator transient intro/notice modals and viewport mass HUD overlay.
    ("shape_generator/modals.rs", "modal:INTRO_TITLE"),
    ("shape_generator/modals.rs", "modal:NOTICE_TITLE"),
    ("shape_generator/modals.rs", "MASS_HUD_WINDOW"),
    // View > Visibility transient Center of Gravity confirmation and Inspect > Zebra Analysis modal.
    ("application/view-visibility/mod.rs", "modal:COG_TITLE"),
    ("application/view-visibility/mod.rs", "modal:ZEBRA_TITLE"),
    // Drawing View transient file chooser, warnings, and Format Text modals.
    (
        "application/document-creation/base_view_modals.rs",
        "modal:FILE_CHOOSER_TITLE",
    ),
    (
        "application/document-creation/base_view_modals.rs",
        "modal:UNSAVED_WARNING_TITLE",
    ),
    (
        "application/document-creation/base_view_modals.rs",
        "modal:DEPENDENT_WARNING_TITLE",
    ),
    (
        "application/document-creation/base_view_modals.rs",
        "modal:FORMAT_TEXT_TITLE",
    ),
    (
        "application/document-creation/crop_view_tool.rs",
        "modal:NOTICE_TITLE",
    ),
    // Section View transient existing-section prompt and compact viewport toolbar.
    (
        "application/section-view/mod.rs",
        "modal:EXISTING_PROMPT_TITLE",
    ),
    ("application/section-view/mod.rs", "TOOLBAR_WINDOW"),
    // Assembly Bill of Materials transient configuration, renumbering, sort, and export modals.
    (
        "assembly_bom_dialog/modals.rs",
        "modal:STRUCTURED_PROPS_TITLE",
    ),
    (
        "assembly_bom_dialog/modals.rs",
        "modal:PARTS_ONLY_PROPS_TITLE",
    ),
    ("assembly_bom_dialog/modals.rs", "modal:RENUMBER_TITLE"),
    (
        "assembly_bom_dialog/modals.rs",
        "modal:RENUMBER_WARNING_TITLE",
    ),
    ("assembly_bom_dialog/action_modals.rs", "modal:SORT_TITLE"),
    (
        "assembly_bom_dialog/action_modals.rs",
        "modal:CUSTOM_PROPS_TITLE",
    ),
    ("assembly_bom_dialog/action_modals.rs", "modal:title"),
    (
        "assembly_bom_dialog/export_modals.rs",
        "modal:EXPORT_BOM_TITLE",
    ),
    (
        "assembly_bom_dialog/export_modals.rs",
        "modal:BOM_EXPORT_SAVE_TITLE",
    ),
    (
        "assembly_bom_dialog/export_modals.rs",
        "modal:BOM_EXPORT_OPTIONS_TITLE",
    ),
    (
        "assembly_placement/occurrence_menu.rs",
        "SELECT_OTHER_WINDOW",
    ),
    ("browser_occurrence_suppression.rs", "modal:TITLE"),
    // 3D Sketch Line transient error modal and viewport overlays.
    ("helical_curve_dialog/bend_ui.rs", "BEND_PALETTE_WINDOW"),
    (
        "helical_curve_dialog/constraint_visibility_ui.rs",
        "modal:CONSTRAINT_VISIBILITY_TITLE",
    ),
    (
        "helical_curve_dialog/dimension_ui.rs",
        "DIMENSION_LABELS_WINDOW",
    ),
    ("helical_curve_dialog/dimension_ui.rs", "title"),
    ("helical_curve_dialog/mirror_ui.rs", "MIRROR_PALETTE_WINDOW"),
    (
        "helical_curve_dialog/line_ui.rs",
        "modal:COINCIDENT_ERROR_TITLE",
    ),
    ("helical_curve_dialog/line_ui.rs", "HUD_WINDOW"),
    ("helical_curve_dialog/line_ui.rs", "CANDIDATE_WINDOW"),
    ("helical_curve_dialog/line_ui.rs", "CUE_WINDOW"),
    // Interpolation spline transient tension dialog, completion mini-toolbar, and creation error modal.
    ("sketch/spline.rs", "TENSION_WINDOW"),
    ("sketch/spline.rs", "COMPLETION_WINDOW"),
    ("sketch/spline.rs", "modal:ERROR_MODAL"),
    // Dimension Properties failure modal and Parameters Export to XML modals.
    ("sketch/dimension-properties/mod.rs", "modal:FAILURE_MODAL"),
    ("parameter_panel/export_xml.rs", "modal:EXPORT_TITLE"),
    ("parameter_panel/export_xml.rs", "modal:OPTIONS_TITLE"),
    // Create In-Place Component transient empty-name alert, Open Template browser, and Save As.
    (
        "assembly_in_place_dialog/subdialogs.rs",
        "modal:EMPTY_NAME_MODAL_TITLE",
    ),
    (
        "assembly_in_place_dialog/subdialogs.rs",
        "modal:OPEN_TEMPLATE_MODAL_TITLE",
    ),
    (
        "assembly_in_place_dialog/subdialogs.rs",
        "modal:SAVE_AS_MODAL_TITLE",
    ),
];
