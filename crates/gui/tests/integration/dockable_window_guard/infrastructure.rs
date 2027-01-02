// SPDX-License-Identifier: GPL-2.0-only

// Fixed chrome and transient modal file pickers, wizards, confirmations, and help
// have a separate owner. Every entry is exact, so another window fails the guard.
pub(super) const INFRASTRUCTURE: &[(&str, &str)] = &[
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
        "application/home-recent-documents/home_search.rs",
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
        "application/workspace-layout/browser_feature_menus.rs",
        "SELECTION_TOOLBAR",
    ),
    ("application/workspace-layout/menus.rs", "##panel-plus"),
    ("application/workspace-layout/status_bar.rs", "##status-bar"),
    ("chrome/side.rs", "title"),
    ("chrome.rs", "##application-ribbon"),
    ("window_frame.rs", "##application-window-controls"),
    ("document_tabs/strip_render.rs", "##open-document-tabs"),
    // The extrusion handle follows its projected distance tip in the viewport.
    ("ribbon_panel_additional.rs", "<dynamic>"),
    ("ribbon_panel_additional/bend_notice.rs", "modal:TITLE"),
    (
        "ribbon_panel_additional/coordinate_restriction.rs",
        "modal:MESSAGE",
    ),
    ("ribbon_panels_expanded.rs", "##ribbon-temporary-panel"),
    ("accessible_controls.rs", "modal:title"),
    ("dockable_window.rs", "label"),
    ("dockable_window.rs", "title"),
    ("dockable_window.rs", "title"),
    ("declarative/command_illustration.rs", "modal:title"),
    ("ribbon_reset.rs", "modal:RESET_TITLE"),
    (
        "application/document-creation/chooser_modal.rs",
        "modal:TITLE",
    ),
    (
        "application/document-saving/close_prompt/prompts.rs",
        "modal:EXIT_ENVIRONMENT",
    ),
    (
        "application/document-saving/close_prompt/prompts.rs",
        "modal:SAVE_CHANGES",
    ),
    ("application/document-saving/save_as.rs", "modal:TITLE"),
    (
        "application/document-saving/save_as_preview.rs",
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
    ("application/model-browser/color_dialog.rs", "modal:title"),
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
    // Validation prompts are transient modals; their owning tools remain dockable.
    (
        "declarative/operation_dialogs/constraint_dialog.rs",
        "modal:title",
    ),
    // The filters of the constraint glyphs wait for OK or Cancel (#4431).
    (
        "declarative/operation_dialogs/constraint_visibility.rs",
        "modal:TITLE",
    ),
    // A question that waits for its answer; the panel of the view stays dockable (#4434).
    (
        "declarative/operation_dialogs/drawing_prompt.rs",
        "modal:title",
    ),
    // The editor of one text; the panel of its view stays dockable (#4434).
    (
        "declarative/operation_dialogs/format_text/mod.rs",
        "modal:TITLE",
    ),
    // The message about a fault stops the table of the model states (#4429).
    ("declarative/model_state_table/messages.rs", "modal:TITLE"),
    // The message about a refused size or width stops that editor (#4429).
    (
        "declarative/operation_dialogs/format_text/letter_tools.rs",
        "modal:NOTICE",
    ),
    // Transient confirmations; the Move tool itself remains dockable (#4054).
    (
        "declarative/operation_dialogs/sketch_move.rs",
        "modal:CONSTRAINT_REMOVAL_POPUP",
    ),
    (
        "declarative/operation_dialogs/sketch_move.rs",
        "modal:DIM_RELAX_POPUP",
    ),
    (
        "declarative/operation_dialogs/sketch_move.rs",
        "modal:REJECTION_POPUP",
    ),
    // Transient confirmations; the Rotate tool itself remains dockable (#4207).
    // Transient confirmations; the Scale tool itself remains dockable (#4207).
    // Transient confirmations; the Stretch tool itself remains dockable (#4207).
    // Cut rejection blocks acceptance while the owning Sweep tool remains dockable (#3917).
    // The failed edit and intermediate section prompts keep their draft in the dockable Loft.
    // Emboss diagnostic, failed edit, and range warning prompts keep their draft in dockable Emboss.
    // Transient failure, warning, notice, and tip dialogs whose owning tools remain dockable.
    // Viewport-anchored direct-edit manipulator HUD and transient work-plane angle prompt.
    // Shape Generator transient intro/notice modals and viewport mass HUD overlay.
    // View > Visibility transient Center of Gravity confirmation and Inspect > Zebra Analysis modal.
    // Drawing View transient file chooser, warnings, and Format Text modals.
    // Section View transient existing-section prompt and compact viewport toolbar.
    (
        "declarative/operation_dialogs/section_view/mod.rs",
        "TOOLBAR_WINDOW",
    ),
    (
        "declarative/operation_dialogs/section_view/mod.rs",
        "modal:EXISTING_PROMPT_TITLE",
    ),
    // Assembly Bill of Materials transient configuration, renumbering, sort, and export modals.
    // The cue follows the click that it belongs to.
    ("declarative/sketch_pick_cue.rs", "WINDOW"),
    // The toolbar, the fields, and the tip of 3D Transform stay at their places in the view.
    (
        "declarative/sketch3d_panels/transform_bar.rs",
        "##spatial-transform-bar",
    ),
    (
        "declarative/sketch3d_panels/transform_bar.rs",
        "##spatial-transform-fields",
    ),
    (
        "declarative/sketch3d_panels/transform_bar.rs",
        "##spatial-transform-tip",
    ),
    // 3D Sketch Line transient error modal and viewport overlays.
    // Interpolation spline transient tension dialog, completion mini-toolbar, and creation error modal.
    // Dimension Properties failure modal and Parameters Export to XML modals.
    ("parameter_panel/export_xml.rs", "modal:EXPORT_TITLE"),
    ("parameter_panel/import_xml.rs", "modal:TITLE"),
    ("parameter_panel/purge_unused.rs", "modal:TITLE"),
    // The question for the component of a drawing layout blocks the new document.
    (
        "declarative/operation_dialogs/layout_component.rs",
        "modal:TITLE",
    ),
    ("parameter_panel/export_xml.rs", "modal:OPTIONS_TITLE"),
    // Create In-Place Component transient empty-name alert, Open Template browser, and Save As.
];
